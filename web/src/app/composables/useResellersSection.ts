import { computed, ref } from "vue";
import { apiJson, extractApiError } from "../lib/api";

export function useResellersSection(
  props: { appId: string; resellers: any[] },
  emit: {
    (e: "refresh"): void;
    (e: "toast", msg: string, variant?: "success" | "error"): void;
  }
) {
  const createdResellerKey = ref("");
  const showAddModal = ref(false);
  const deletingResellerId = ref<string | null>(null);
  const issueTargetId = ref("");
  const issueCustomerEmail = ref("");
  const issueResellerStatus = ref("");
  const issuingReseller = ref(false);
  const commissionTargetId = ref("");
  const commissionLedger = ref<any>(null);
  const loadingCommissions = ref(false);
  const payoutAmount = ref("");
  const payoutCurrency = ref("IDR");
  const payingCommission = ref(false);

  const totalAllocatedSeats = computed(() =>
    props.resellers.reduce((acc, r) => acc + Number(r.allocatedSeats || 0), 0)
  );
  const totalUsedSeats = computed(() =>
    props.resellers.reduce((acc, r) => acc + Number(r.usedSeats || 0), 0)
  );

  async function deleteReseller(id: string) {
    deletingResellerId.value = id;
    try {
      await apiJson(`/v1/reseller/orgs/${encodeURIComponent(id)}`, { method: "DELETE" });
      emit("toast", "Reseller dihapus");
      emit("refresh");
    } catch (e: any) {
      emit("toast", extractApiError(e?.message, "Gagal menghapus reseller"), "error");
    } finally {
      deletingResellerId.value = null;
    }
  }

  async function issueResellerLicense(resellerId: string) {
    issuingReseller.value = true;
    issueResellerStatus.value = "Menerbitkan...";
    try {
      const data = await apiJson<any>(`/v1/reseller/orgs/${encodeURIComponent(resellerId)}/issue`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          appId: props.appId,
          customerEmail: issueCustomerEmail.value.trim(),
          maxSeats: 1,
        }),
      });
      issueResellerStatus.value = `Terbit: ${data.license?.licenseKey}`;
      issueCustomerEmail.value = "";
      issueTargetId.value = "";
      emit("toast", issueResellerStatus.value);
      emit("refresh");
    } catch (e: any) {
      const msg = extractApiError(e?.message, "Gagal menerbitkan seat");
      issueResellerStatus.value = msg;
      emit("toast", msg, "error");
    } finally {
      issuingReseller.value = false;
    }
  }

  async function toggleCommissionLedger(resellerId: string) {
    if (commissionTargetId.value === resellerId) {
      commissionTargetId.value = "";
      commissionLedger.value = null;
      return;
    }
    commissionTargetId.value = resellerId;
    loadingCommissions.value = true;
    try {
      commissionLedger.value = await apiJson<any>(
        `/v1/reseller/orgs/${encodeURIComponent(resellerId)}/commissions`
      );
    } catch (e: any) {
      emit("toast", extractApiError(e?.message, "Gagal memuat komisi"), "error");
    } finally {
      loadingCommissions.value = false;
    }
  }

  async function submitCommissionPayout(resellerId: string) {
    const amt = Number(payoutAmount.value);
    if (!Number.isFinite(amt) || amt <= 0) {
      emit("toast", "Nominal payout harus > 0", "error");
      return;
    }
    payingCommission.value = true;
    try {
      await apiJson(`/v1/reseller/orgs/${encodeURIComponent(resellerId)}/payout`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ amountCents: Math.round(amt), currency: payoutCurrency.value }),
      });
      payoutAmount.value = "";
      emit("toast", "Payout komisi reseller dicatat");
      commissionLedger.value = await apiJson<any>(
        `/v1/reseller/orgs/${encodeURIComponent(resellerId)}/commissions`
      );
    } catch (e: any) {
      emit("toast", extractApiError(e?.message, "Gagal memproses payout komisi"), "error");
    } finally {
      payingCommission.value = false;
    }
  }

  return {
    createdResellerKey,
    showAddModal,
    deletingResellerId,
    issueTargetId,
    issueCustomerEmail,
    issueResellerStatus,
    issuingReseller,
    commissionTargetId,
    commissionLedger,
    loadingCommissions,
    payoutAmount,
    payoutCurrency,
    payingCommission,
    totalAllocatedSeats,
    totalUsedSeats,
    deleteReseller,
    issueResellerLicense,
    toggleCommissionLedger,
    submitCommissionPayout,
  };
}
