import { Elysia, t } from "elysia";
import { authenticate } from "../../middleware/auth";
import { handleCreateSession, handleSelectCheckoutMethod } from "./session";
import {
  handleGetPaymentStatus,
  handleConsultPay,
  handlePreviewCoupon,
  handleListTransactions,
  handleDisburseTx,
  handleGetInvoiceData,
  handleGetPaymentChannels,
} from "./handlers";

/** Endpoint checkout yang memang harus publik (buat sesi, preview kupon, polling status, invoice, channels). */
function isPublicCheckoutPath(path: string): boolean {
  const normalized = path.replace(/^\/api\/v1/, "").replace(/^\/checkout/, "");
  return (
    normalized === "/session" ||
    (normalized.startsWith("/session/") && normalized.endsWith("/select-method")) ||
    normalized === "/preview-coupon" ||
    normalized === "/consult-pay" ||
    normalized === "/channels" ||
    normalized.startsWith("/status/") ||
    normalized.startsWith("/invoice/")
  );
}

export const checkoutRoutes = new Elysia({ prefix: "/checkout" })
  // Dashboard-only: /transactions, /disburse/:txId
  .onBeforeHandle(async ({ request: { headers }, status, path }) => {
    if (isPublicCheckoutPath(path)) return;
    const res = await authenticate(headers);
    if ("status" in res) return status(res.status, { error: res.error });
  })
  /**
   * Pemicu Dynamic & Headless Checkout Link (Gapura Custom & Hosted)
   */
  .post("/session", handleCreateSession, {
    body: t.Object({
      appId: t.Optional(t.String()),
      appSlug: t.Optional(t.String()),
      slug: t.Optional(t.String()),
      paymentGateway: t.Optional(t.String()),
      demoMode: t.Optional(t.Boolean()),
      scenario: t.Optional(t.Union([t.Literal("API"), t.Literal("REDIRECT")])),
      paymentRail: t.Optional(
        t.Union([
          t.Literal("qris"),
          t.Literal("va"),
          t.Literal("ewallet"),
          t.Literal("card"),
          t.Literal("retail"),
        ])
      ),
      preferredPaymentChannel: t.Optional(t.String()),
      vaBank: t.Optional(t.String()),
      bank: t.Optional(t.String()),
      ewalletChannel: t.Optional(t.String()),
      ewalletPhone: t.Optional(t.String()),
      retailOutlet: t.Optional(t.String()),
      amount: t.Optional(t.Number({ minimum: 0 })),
      customAmount: t.Optional(t.Number({ minimum: 0 })),
      customerEmail: t.Optional(t.String()),
      buyerEmail: t.Optional(t.String()),
      grantDays: t.Optional(t.Number({ default: 365 })),
      redirectUrl: t.Optional(t.String()),
      couponCode: t.Optional(t.String({ maxLength: 64 })),
      startTrial: t.Optional(t.Boolean()),
      isTrial: t.Optional(t.Boolean()),
      hwid: t.Optional(t.String({ description: "Hardware fingerprint ID perangkat untuk trial" })),
      hardwareId: t.Optional(t.String()),
      deviceFingerprint: t.Optional(t.String()),
      deviceId: t.Optional(t.String()),
      deviceName: t.Optional(t.String()),
      customerName: t.Optional(t.String()),
      paymentChannel: t.Optional(t.String()),
      metadata: t.Optional(t.Any()),
    }),
    detail: {
      tags: ["MoR Checkout"],
      summary: "Create Dynamic Checkout Session",
      description:
        "Membuat sesi pembayaran dinamis (QRIS / Virtual Account) melalui infrastruktur Managed Payment Tertaut. Memotong 5% flat platform fee dan mengembalikan checkout URL beserta data transaksi.",
      responses: {
        200: {
          description: "Sesi checkout berhasil dibuat",
        },
        400: {
          description: "Parameter request tidak valid atau kupon tidak berlaku",
        },
        403: {
          description:
            "Aplikasi atau builder dalam status ditangguhkan (APP_SUSPENDED / BUILDER_SUSPENDED)",
        },
      },
    },
  })
  /**
   * Mengikat metode pembayaran & opsi kupon pada sesi Hosted Checkout Tertaut (/pay/:slug)
   */
  .post("/session/:txId/select-method", handleSelectCheckoutMethod, {
    params: t.Object({ txId: t.String({ description: "ID transaksi atau externalId sesi" }) }),
    body: t.Object({
      ticket: t.String({ description: "HMAC ticket keamanan milik sesi transaksi" }),
      paymentRail: t.Optional(
        t.Union([
          t.Literal("qris"),
          t.Literal("va"),
          t.Literal("ewallet"),
          t.Literal("card"),
          t.Literal("retail"),
        ])
      ),
      preferredPaymentChannel: t.Optional(t.String()),
      paymentChannel: t.Optional(t.String()),
      vaBank: t.Optional(t.String()),
      bank: t.Optional(t.String()),
      ewalletChannel: t.Optional(t.String()),
      ewalletPhone: t.Optional(t.String()),
      retailOutlet: t.Optional(t.String()),
      couponCode: t.Optional(t.String({ maxLength: 64 })),
      removeCoupon: t.Optional(t.Boolean()),
      customerName: t.Optional(t.String()),
    }),
    detail: {
      tags: ["MoR Checkout"],
      summary: "Bind Payment Method to Hosted Session",
      description:
        "Memilih metode pembayaran (QRIS / VA / E-Wallet / Retail) pada sesi Hosted Checkout Tertaut tanpa membuat transaksi duplikat.",
    },
  })
  /**
   * Cek status pembayaran real-time (Polling untuk Gapura Custom Checkout)
   */
  .get("/status/:txId", handleGetPaymentStatus, {
    params: t.Object({ txId: t.String({ description: "ID transaksi checkout (mis. tx_...)" }) }),
    query: t.Object({
      ticket: t.Optional(t.String({ description: "HMAC ticket keamanan hasil pembuatan sesi" })),
    }),
    detail: {
      tags: ["MoR Checkout"],
      summary: "Get Payment Status",
      description:
        "Polling status pembayaran transaksi. Mengembalikan status pembayaran ('PAID', 'PENDING', 'EXPIRED'), kunci lisensi yang diterbitkan (jika sudah lunas), dan invoice URL.",
      responses: {
        200: {
          description: "Status transaksi terkini",
        },
        404: {
          description: "Transaksi tidak ditemukan",
        },
      },
    },
  })
  /**
   * Konsultasi opsi pembayaran Xendit aktif
   */
  .get("/consult-pay", handleConsultPay, {
    query: t.Object({
      amount: t.Optional(t.Numeric({ description: "Nominal transaksi dalam Rupiah" })),
    }),
    detail: {
      tags: ["MoR Checkout"],
      summary: "Consult Payment Options",
      description:
        "Mengecek ketersediaan channel pembayaran aktif (QRIS, VA Bank) dan limit nominal dari gateway pembayaran.",
      responses: {
        200: {
          description: "Daftar opsi pembayaran yang tersedia",
        },
      },
    },
  })
  /**
   * Mengambil daftar channel pembayaran yang aktif secara dinamis dari gateway
   */
  .get("/channels", handleGetPaymentChannels, {
    detail: {
      tags: ["MoR Checkout"],
      summary: "Get Active Payment Channels",
      description:
        "Mengembalikan daftar channel dan rails pembayaran (VA, QRIS, E-Wallet, Retail) yang aktif dari gateway.",
      responses: {
        200: {
          description: "Daftar channel pembayaran aktif",
        },
      },
    },
  })
  /**
   * Preview kupon tanpa membuat transaksi
   */
  .post("/preview-coupon", handlePreviewCoupon, {
    body: t.Object({
      appId: t.String(),
      couponCode: t.String({ minLength: 1, maxLength: 64 }),
      amount: t.Optional(t.Number({ minimum: 0 })),
    }),
    detail: {
      tags: ["MoR Checkout"],
      summary: "Preview Coupon Discount",
      description:
        "Validasi kupon diskon dan estimasi potongan harga sebelum pembeli melakukan checkout.",
      responses: {
        200: {
          description: "Detail kalkulasi diskon kupon",
        },
      },
    },
  })
  /**
   * Daftar riwayat transaksi MoR
   */
  .get("/transactions", handleListTransactions, {
    query: t.Object({
      appId: t.Optional(t.String()),
      customerEmail: t.Optional(t.String()),
      limit: t.Optional(t.Numeric({ default: 50 })),
      page: t.Optional(t.Numeric({ default: 1 })),
      mode: t.Optional(t.Union([t.Literal("sandbox"), t.Literal("live")])),
    }),
    detail: {
      tags: ["MoR Checkout"],
      summary: "List MoR Transactions",
      description: "Daftar transaksi penjualan MoR untuk aplikasi milik builder.",
    },
  })
  /**
   * Trigger pencairan saldo manual / instant payout
   */
  .post("/disburse/:txId", handleDisburseTx, {
    params: t.Object({ txId: t.String() }),
    detail: {
      tags: ["MoR Checkout"],
      summary: "Trigger Disbursement",
      description: "Memicu pencairan saldo instan untuk transaksi tertentu.",
    },
  })
  /**
   * Detail Invoice & E-Receipt Resmi
   */
  .get("/invoice/:txId", handleGetInvoiceData, {
    params: t.Object({ txId: t.String({ description: "ID transaksi checkout (mis. tx_...)" }) }),
    query: t.Object({
      ticket: t.Optional(t.String({ description: "HMAC ticket keamanan dari checkout" })),
    }),
    detail: {
      tags: ["MoR Checkout"],
      summary: "Get Official Invoice / E-Receipt",
      description:
        "Mengambil data E-Receipt / invoice resmi transaksi dengan rincian nominal pembayaran, item software, dan nomor lisensi yang siap dicetak. Memerlukan HMAC ticket pembeli atau sesi admin.",
      responses: {
        200: {
          description: "Data invoice resmi lengkap",
        },
        403: {
          description: "Akses ditolak (ticket HMAC tidak valid)",
        },
        404: {
          description: "Transaksi tidak ditemukan",
        },
      },
    },
  });
