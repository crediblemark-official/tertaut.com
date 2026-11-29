import { submitPayout, PayoutConflictError } from "../../services/payments/payouts";
import {
  getBuilderLedgerDebt,
  isTransactionMatured,
  resolveMinPayoutThreshold,
  resolvePayoutHoldDays,
} from "../../services/payments/mor";
import { Elysia, t } from "elysia";
import { db } from "../../db";
import { transactions, builders, projects } from "../../db/schema";
import { eq, and, inArray, ne } from "drizzle-orm";
import {
  resolveDisbursementAccount,
  validateDisbursementAccountInput,
} from "../../services/payments/payoutAccount";
import { getActiveGateway } from "../../services/payments/gateways";
import { authenticate, isAdminUser } from "../../middleware/auth";

const formatIdr = (value: number) =>
  new Intl.NumberFormat("id-ID", { style: "currency", currency: "IDR" }).format(value);

export const payoutsRoutes = new Elysia({ prefix: "/payouts" })
  .onBeforeHandle(async ({ request: { headers }, status }) => {
    const res = await authenticate(headers);
    if ("status" in res) return status(res.status, { error: res.error });
  })
  /**
   * PRD 7.1 C: Trigger Builder Payout (Disbursement)
   */
  .post(
    "/trigger",
    async ({ body, set, request }) => {
      const { amount, builderId, mode } = body || {};

      // Environment Sandbox tidak boleh mencairkan dana nyata.
      if (mode === "sandbox") {
        set.status = 400;
        return {
          success: false,
          error:
            "Pencairan tidak tersedia di environment Sandbox. Transaksi sandbox bersifat simulasi.",
        };
      }

      // Jangan pernah menebak builder: saldo harus selalu milik pemanggil.
      // Admin boleh menyebut builder mana pun; non-admin hanya builder miliknya.
      const authResult = await authenticate(request.headers);
      if ("status" in authResult) {
        set.status = authResult.status;
        return { success: false, error: authResult.error };
      }
      const isAdmin = isAdminUser(authResult.user);

      let builder = builderId
        ? await db.query.builders.findFirst({ where: eq(builders.id, builderId) })
        : await db.query.builders.findFirst({ where: eq(builders.userId, authResult.user.id) });

      if (builder && !isAdmin && builder.userId !== authResult.user.id) {
        set.status = 403;
        return {
          success: false,
          error: "Anda hanya dapat mencairkan saldo builder milik sendiri.",
        };
      }

      if (!builder) {
        set.status = builderId ? 404 : 400;
        return {
          success: false,
          error: builderId
            ? "Builder account not found"
            : "builderId wajib diisi: tidak ada profil builder yang tertaut ke akun ini.",
        };
      }

      // Hanya transaksi dari aplikasi mode LIVE yang boleh dicairkan.
      // Transaksi sandbox adalah simulasi dan tidak pernah dikirim ke Xendit.
      const liveAppRows = await db
        .select({ id: projects.id })
        .from(projects)
        .where(eq(projects.mode, "live"));
      const liveAppIds = liveAppRows.map((a) => a.id);

      // Ambil HANYA transaksi milik builder ini yang sudah lunas (PAID)
      // dan belum dicairkan (PENDING), dibatasi ke aplikasi live & sudah matang (settlement hold).
      const allEligibleTxs = liveAppIds.length
        ? await db.query.transactions.findMany({
            where: and(
              eq(transactions.builderId, builder.id),
              eq(transactions.paymentStatus, "PAID"),
              inArray(transactions.refundStatus, ["NONE", "FAILED"]),
              eq(transactions.mode, "live"),
              ne(transactions.paymentProvider, "sandbox"),
              inArray(transactions.disbursementStatus, ["PENDING", "FAILED"]),
              inArray(transactions.appId, liveAppIds)
            ),
            orderBy: (tx, { asc }) => [asc(tx.createdAt)],
          })
        : [];

      const [minThreshold, holdDays, debtBalance] = await Promise.all([
        resolveMinPayoutThreshold(),
        resolvePayoutHoldDays(),
        getBuilderLedgerDebt(builder.id, "live"),
      ]);

      const eligibleTxs = allEligibleTxs.filter((tx) => isTransactionMatured(tx, holdDays));
      const maturedGrossNet = eligibleTxs.reduce((sum, tx) => sum + tx.netAmount, 0);
      const totalPendingNet = Math.max(0, maturedGrossNet - debtBalance);

      if (totalPendingNet <= 0) {
        set.status = 400;
        const heldCount = allEligibleTxs.length - eligibleTxs.length;
        return {
          success: false,
          error:
            debtBalance > 0 && maturedGrossNet > 0
              ? `Saldo matang (${formatIdr(maturedGrossNet)}) masih tertutup kewajiban clawback refund/dispute (${formatIdr(debtBalance)}).`
              : heldCount > 0
                ? `Saldo masih dalam masa tahan settlement (${holdDays} hari) sebelum dapat dicairkan.`
                : "Tidak ada saldo bersih yang siap dicairkan.",
          currentPendingNet: 0,
        };
      }

      // Validasi ambang minimum terhadap nilai yang benar-benar akan dicairkan.
      const requestedAmount = amount ?? totalPendingNet;
      if (requestedAmount < minThreshold) {
        set.status = 400;
        return {
          success: false,
          error: `Saldo belum mencapai batas minimum pencairan (${formatIdr(minThreshold)}). Jumlah yang diminta: ${formatIdr(requestedAmount)}`,
          currentPendingNet: totalPendingNet,
        };
      }

      // Pilih transaksi secara FIFO. Jika ada kewajiban debtBalance, jumlah transaksi terpilih
      // harus menutup (debtBalance + target net pencairan).
      const cap = Math.min(requestedAmount, totalPendingNet);
      const selectedTxs: typeof eligibleTxs = [];
      let selectedGrossNet = 0;
      for (const tx of eligibleTxs) {
        const nextGrossNet = selectedGrossNet + tx.netAmount;
        if (selectedTxs.length > 0 && Math.max(0, nextGrossNet - debtBalance) > cap) break;
        selectedTxs.push(tx);
        selectedGrossNet = nextGrossNet;
      }

      const payoutTotal = Math.max(0, selectedGrossNet - debtBalance);
      if (selectedTxs.length === 0 || payoutTotal < minThreshold) {
        set.status = 400;
        return {
          success: false,
          error: `Jumlah ${formatIdr(cap)} lebih kecil dari transaksi tertua yang belum dicairkan (${formatIdr(eligibleTxs[0]?.netAmount ?? 0)}).`,
          currentPendingNet: totalPendingNet,
        };
      }

      const recipient = resolveDisbursementAccount(builder);
      // Production TANPA rekening valid & cocok profil → tolak pencairan
      if (!recipient) {
        set.status = 400;
        return {
          success: false,
          error: builder.disbursementAccount?.accountNumber
            ? `Nama pemilik rekening pencairan harus diisi dan sama dengan nama profil builder ("${builder.name}"). Perbarui rekening di Profil Builder terlebih dahulu.`
            : "Builder belum menyimpan rekening penerima disbursement. Lengkapi profil bank/e-wallet terlebih dahulu.",
        };
      }

      const gateway = await getActiveGateway();
      if (gateway.id === "sandbox") {
        set.status = 400;
        return { success: false, error: "Gateway sandbox tidak dapat mencairkan saldo live" };
      }
      try {
        const result = await submitPayout({
          transactionIds: selectedTxs.map((t) => t.id),
          builderId: builder.id,
          gateway,
          recipient,
          description: `Pencairan Saldo Bersih Builder tertaut.com (${gateway.displayName})`,
        });
        set.status = result.status === "FAILED" ? 502 : result.status === "COMPLETED" ? 200 : 202;
        return {
          success: result.status !== "FAILED",
          message:
            result.status === "COMPLETED"
              ? "Disbursement completed successfully"
              : "Pencairan menunggu konfirmasi provider; saldo tetap ditahan untuk rekonsiliasi",
          data: {
            builderId: builder.id,
            amount: result.amount,
            bankCode: recipient.bankCode,
            recipientName: recipient.accountHolderName,
            processedTransactions: selectedTxs.map((t) => t.id),
            currentPendingNet: totalPendingNet,
            disbursementId: result.id,
            disbursementExternalId: result.externalId,
            status: result.status,
          },
        };
      } catch (error) {
        set.status = error instanceof PayoutConflictError ? 409 : 502;
        return { success: false, error: error instanceof Error ? error.message : String(error) };
      }
    },
    {
      body: t.Optional(
        t.Object({
          amount: t.Optional(t.Number({ minimum: 10000 })),
          builderId: t.Optional(t.String({ format: "uuid" })),
          mode: t.Optional(t.Union([t.Literal("sandbox"), t.Literal("live")])),
        })
      ),
      detail: {
        tags: ["MoR Checkout"],
        summary: "Trigger Builder Payout",
        description:
          "Disburses one builder's accumulated net earnings directly to their bank or e-wallet account via Xendit Payout API",
      },
    }
  )
  /**
   * Ambil data rekening pencairan builder yang login
   */
  .get(
    "/account",
    async ({ request, set }) => {
      const authResult = await authenticate(request.headers);
      if ("status" in authResult) {
        set.status = authResult.status;
        return { success: false, error: authResult.error };
      }

      const builder =
        (await db.query.builders.findFirst({
          where: eq(builders.userId, authResult.user.id),
        })) ||
        (await db.query.builders.findFirst({
          where: eq(builders.email, authResult.user.email),
        }));

      if (!builder) {
        set.status = 404;
        return { success: false, error: "Profil builder belum terdaftar." };
      }

      return {
        success: true,
        disbursementAccount: builder.disbursementAccount || null,
        builderName: builder.name,
      };
    },
    {
      detail: {
        tags: ["MoR Checkout"],
        summary: "Get Builder Disbursement Account",
      },
    }
  )
  /**
   * Ringkasan saldo & riwayat batch pencairan builder (seluruh transaksi tanpa batas pagination 200)
   */
  .get(
    "/summary",
    async ({ query, request, set }) => {
      const authResult = await authenticate(request.headers);
      if ("status" in authResult) {
        set.status = authResult.status;
        return { success: false, error: authResult.error };
      }

      const mode = query?.mode === "sandbox" ? "sandbox" : "live";
      const [minThreshold, holdDays] = await Promise.all([
        resolveMinPayoutThreshold(),
        resolvePayoutHoldDays(),
      ]);

      const builder =
        (await db.query.builders.findFirst({
          where: eq(builders.userId, authResult.user.id),
        })) ||
        (await db.query.builders.findFirst({
          where: eq(builders.email, authResult.user.email),
        }));

      if (!builder) {
        return {
          success: true,
          minThreshold,
          holdDays,
          kpis: {
            availableBalance: 0,
            availableCount: 0,
            heldBalance: 0,
            heldCount: 0,
            debtBalance: 0,
            processingBalance: 0,
            totalPaidOut: 0,
            totalFeeMoR: 0,
          },
          disbursementGroups: [],
        };
      }

      const [paidTxs, liveApps, debtBalance] = await Promise.all([
        db
          .select({
            id: transactions.id,
            appId: transactions.appId,
            netAmount: transactions.netAmount,
            platformFee: transactions.platformFee,
            paymentProvider: transactions.paymentProvider,
            refundStatus: transactions.refundStatus,
            disbursementStatus: transactions.disbursementStatus,
            disbursementId: transactions.disbursementId,
            disbursementExternalId: transactions.disbursementExternalId,
            paidAt: transactions.paidAt,
            createdAt: transactions.createdAt,
          })
          .from(transactions)
          .where(
            and(
              eq(transactions.builderId, builder.id),
              eq(transactions.paymentStatus, "PAID"),
              eq(transactions.mode, mode)
            )
          ),
        mode === "live"
          ? db.select({ id: projects.id }).from(projects).where(eq(projects.mode, "live"))
          : Promise.resolve([]),
        getBuilderLedgerDebt(builder.id, mode),
      ]);

      const liveAppIdSet = new Set(liveApps.map((a) => a.id));

      let maturedBalance = 0;
      let availableCount = 0;
      let heldBalance = 0;
      let heldCount = 0;
      let processingBalance = 0;
      let totalPaidOut = 0;
      let totalFeeMoR = 0;

      const groupMap = new Map<
        string,
        {
          disbursementId: string;
          status: "COMPLETED" | "PROCESSING" | "FAILED";
          totalNet: number;
          latestDate: string | null;
        }
      >();

      for (const tx of paidTxs) {
        totalFeeMoR += tx.platformFee || 0;
        const refundClear = tx.refundStatus === "NONE" || tx.refundStatus === "FAILED";
        const isLiveEligible =
          mode === "sandbox" || (tx.paymentProvider !== "sandbox" && liveAppIdSet.has(tx.appId));

        if (
          (tx.disbursementStatus === "PENDING" || tx.disbursementStatus === "FAILED") &&
          refundClear &&
          isLiveEligible
        ) {
          if (mode === "sandbox" || isTransactionMatured(tx, holdDays)) {
            maturedBalance += tx.netAmount || 0;
            availableCount += 1;
          } else {
            heldBalance += tx.netAmount || 0;
            heldCount += 1;
          }
        } else if (tx.disbursementStatus === "PROCESSING") {
          processingBalance += tx.netAmount || 0;
        } else if (tx.disbursementStatus === "COMPLETED") {
          totalPaidOut += tx.netAmount || 0;
        }

        const batchRef = tx.disbursementId || tx.disbursementExternalId;
        if (
          (tx.disbursementStatus === "COMPLETED" ||
            tx.disbursementStatus === "PROCESSING" ||
            tx.disbursementStatus === "FAILED") &&
          batchRef
        ) {
          if (!groupMap.has(batchRef)) {
            groupMap.set(batchRef, {
              disbursementId: batchRef,
              status: tx.disbursementStatus,
              totalNet: 0,
              latestDate: null,
            });
          }
          const grp = groupMap.get(batchRef)!;
          grp.totalNet += tx.netAmount || 0;
          const d = (tx.paidAt || tx.createdAt)?.toISOString() || null;
          if (d && (!grp.latestDate || d > grp.latestDate)) {
            grp.latestDate = d;
          }
        }
      }

      const disbursementGroups = [...groupMap.values()].sort((a, b) => {
        if (!a.latestDate) return 1;
        if (!b.latestDate) return -1;
        return b.latestDate.localeCompare(a.latestDate);
      });

      const availableBalance = Math.max(0, maturedBalance - debtBalance);

      return {
        success: true,
        minThreshold,
        holdDays,
        kpis: {
          availableBalance,
          availableCount,
          heldBalance,
          heldCount,
          debtBalance,
          processingBalance,
          totalPaidOut,
          totalFeeMoR,
        },
        disbursementGroups,
      };
    },
    {
      query: t.Object({
        mode: t.Optional(t.Union([t.Literal("sandbox"), t.Literal("live")])),
      }),
      detail: {
        tags: ["MoR Checkout"],
        summary: "Get Builder Balance & Disbursement Summary",
      },
    }
  )
  /**
   * Simpan / Perbarui data rekening pencairan builder
   */
  .post(
    "/account",
    async ({ body, request, set }) => {
      const authResult = await authenticate(request.headers);
      if ("status" in authResult) {
        set.status = authResult.status;
        return { success: false, error: authResult.error };
      }

      let builder =
        (await db.query.builders.findFirst({
          where: eq(builders.userId, authResult.user.id),
        })) ||
        (await db.query.builders.findFirst({
          where: eq(builders.email, authResult.user.email),
        }));

      if (!builder) {
        set.status = 404;
        return { success: false, error: "Profil builder belum terdaftar." };
      }

      const validation = validateDisbursementAccountInput({
        ...body,
        builderName: builder.name,
      });
      if (!validation.ok) {
        set.status = 400;
        return { success: false, error: validation.error };
      }

      let isVerified = false;
      let verifiedAccountName: string | undefined;
      let verifiedAt: string | undefined;

      if (process.env.XENDIT_NAME_VALIDATOR_ENABLED === "true") {
        const gateway = await getActiveGateway();
        if (gateway.verifyPayoutRecipient) {
          const check = await gateway.verifyPayoutRecipient({
            bankCode: validation.account.bankCode,
            accountNumber: validation.account.accountNumber,
            accountHolderName: validation.account.accountHolderName,
          });
          if (
            check.reason === "ACCOUNT_HOLDER_NAME_MISMATCH" ||
            check.reason === "BANK_ACCOUNT_NOT_FOUND"
          ) {
            set.status = 400;
            return {
              success: false,
              error: check.registeredName
                ? `Nama pemilik rekening di bank (${check.registeredName}) tidak cocok dengan nama yang dimasukkan (${validation.account.accountHolderName}).`
                : "Nomor rekening bank tidak ditemukan atau tidak valid.",
            };
          }
          if (check.verified) {
            isVerified = true;
            verifiedAccountName = check.registeredName || validation.account.accountHolderName;
            verifiedAt = new Date().toISOString();
          }
        }
      }

      const updatedAccount = {
        ...validation.account,
        ...(isVerified ? { isVerified, verifiedAccountName, verifiedAt } : {}),
      };

      await db
        .update(builders)
        .set({
          disbursementAccount: updatedAccount,
          updatedAt: new Date(),
        })
        .where(eq(builders.id, builder.id));

      return {
        success: true,
        message: "Rekening pencairan berhasil disimpan.",
        disbursementAccount: updatedAccount,
      };
    },
    {
      body: t.Object({
        bankCode: t.Optional(t.String()),
        accountNumber: t.Optional(t.String()),
        accountHolderName: t.Optional(t.String()),
        eWalletType: t.Optional(t.String()),
        phoneNumber: t.Optional(t.String()),
      }),
      detail: {
        tags: ["MoR Checkout"],
        summary: "Update Builder Disbursement Account",
      },
    }
  );
