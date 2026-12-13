import { computed, ref, watch, type Ref } from "vue";
import { apiJson, copyText as copyStr, extractApiError } from "../lib/api";

export type LicenseSortKey =
  "licenseKey" | "customerEmail" | "licenseType" | "createdAt" | "status";

export function useLicensingPanel(
  appId: () => string,
  licenses: () => any[],
  proxyOnly: () => boolean,
  onRefresh: () => void,
  onToast: (msg: string, variant?: "success" | "error") => void,
  envMode: () => "live" | "test" = () => "live"
) {
  const search = ref("");
  const sortKey = ref<LicenseSortKey | null>(null);
  const sortDir = ref<"asc" | "desc">("asc");
  const selectedId = ref<string | null>(null);
  const revoking = ref(false);
  const inlineEmail = ref("");
  const inlineType = ref("node_locked");
  const inlineSeats = ref(3);
  const inlineExpiryDays = ref<number | undefined>(undefined);
  const inlineDomain = ref("");
  const showAdvanced = ref(false);
  const issuing = ref(false);
  const activations = ref<any[]>([]);
  const loadingActivations = ref(false);
  const unlinkingActId = ref<string | null>(null);

  watch(licenses, (list) => {
    if (selectedId.value && !list.some((l) => l.id === selectedId.value)) {
      selectedId.value = null;
    }
  });

  function toggleSort(key: LicenseSortKey) {
    if (sortKey.value !== key) {
      sortKey.value = key;
      sortDir.value = "asc";
    } else if (sortDir.value === "asc") {
      sortDir.value = "desc";
    } else {
      sortKey.value = null;
    }
  }

  const filteredLicenses = computed(() => {
    const q = search.value.toLowerCase();
    const list = licenses().filter(
      (l) => l.licenseKey.toLowerCase().includes(q) || l.customerEmail.toLowerCase().includes(q)
    );
    if (!sortKey.value) return list;
    const key = sortKey.value;
    const dir = sortDir.value === "asc" ? 1 : -1;
    return [...list].sort((a, b) => String(a[key] ?? "").localeCompare(String(b[key] ?? "")) * dir);
  });

  function toggleLicense(id: string) {
    selectedId.value = selectedId.value === id ? null : id;
  }

  function closeInspector() {
    selectedId.value = null;
  }

  const selectedLicense = computed(() =>
    selectedId.value ? filteredLicenses.value.find((l) => l.id === selectedId.value) || null : null
  );

  watch(
    () => selectedLicense.value?.id,
    async (licId) => {
      if (!licId || proxyOnly()) {
        activations.value = [];
        return;
      }
      loadingActivations.value = true;
      try {
        const data = await apiJson<any>(`/v1/licenses/${encodeURIComponent(licId)}/activations`);
        activations.value = data.activations || [];
      } catch {
        activations.value = [];
      } finally {
        loadingActivations.value = false;
      }
    },
    { immediate: true }
  );

  async function copyText(text: string, msg: string) {
    if (await copyStr(text)) onToast(msg);
  }

  async function issueInline() {
    issuing.value = true;
    try {
      const data = await apiJson<any>("/v1/licenses", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          appId: appId(),
          customerEmail: inlineEmail.value.trim(),
          licenseType: inlineType.value,
          maxSeats: inlineSeats.value || 3,
          expiresInDays:
            inlineExpiryDays.value && inlineExpiryDays.value > 0
              ? inlineExpiryDays.value
              : undefined,
          domainBinding: inlineDomain.value.trim() || undefined,
          mode: envMode(),
        }),
      });
      inlineEmail.value = "";
      inlineDomain.value = "";
      selectedId.value = data.id;
      onToast(`Lisensi ${data.licenseKey} diterbitkan`);
      onRefresh();
    } catch (e: any) {
      onToast(extractApiError(e?.message, "Gagal menerbitkan"), "error");
    } finally {
      issuing.value = false;
    }
  }

  async function revokeSelected(id: string) {
    revoking.value = true;
    try {
      await apiJson(`/v1/licenses/${encodeURIComponent(id)}/revoke`, { method: "POST" });
      onToast("Lisensi dicabut (REVOKED)");
      onRefresh();
    } catch (e: any) {
      onToast(extractApiError(e?.message, "Gagal mencabut lisensi"), "error");
    } finally {
      revoking.value = false;
    }
  }

  async function reactivateSelected(id: string) {
    revoking.value = true;
    try {
      await apiJson(`/v1/licenses/${encodeURIComponent(id)}`, {
        method: "PATCH",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ status: "ACTIVE" }),
      });
      onToast("Lisensi diaktifkan kembali");
      onRefresh();
    } catch (e: any) {
      onToast(extractApiError(e?.message, "Gagal mengaktifkan kembali"), "error");
    } finally {
      revoking.value = false;
    }
  }

  async function unlinkActivation(licenseId: string, activationId: string) {
    unlinkingActId.value = activationId;
    try {
      await apiJson(
        `/v1/licenses/${encodeURIComponent(licenseId)}/activations/${encodeURIComponent(activationId)}`,
        { method: "DELETE" }
      );
      activations.value = activations.value.filter((a) => a.id !== activationId);
      onToast("Perangkat dilepas dari lisensi");
      onRefresh();
    } catch (e: any) {
      onToast(extractApiError(e?.message, "Gagal melepas perangkat"), "error");
    } finally {
      unlinkingActId.value = null;
    }
  }

  return {
    search,
    sortKey,
    sortDir,
    toggleSort,
    selectedId,
    toggleLicense,
    closeInspector,
    revoking,
    inlineEmail,
    inlineType,
    inlineSeats,
    inlineExpiryDays,
    inlineDomain,
    showAdvanced,
    issuing,
    activations,
    loadingActivations,
    unlinkingActId,
    filteredLicenses,
    selectedLicense,
    copyText,
    issueInline,
    revokeSelected,
    reactivateSelected,
    unlinkActivation,
  };
}
