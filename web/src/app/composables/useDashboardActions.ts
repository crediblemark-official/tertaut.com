import { ref, type ComputedRef, type Ref } from "vue";
import type { RouteLocationNormalizedLoaded } from "vue-router";
import { apiJson, copyText, extractApiError } from "../lib/api";
import { authClient } from "../lib/auth";
import type { SettingsSubTab, WsTab } from "../lib/dashboardNav";

export function useDashboardActions(
  route: RouteLocationNormalizedLoaded,
  refs: {
    context: Ref<"global" | "product">;
    selectedProductId: Ref<string | null>;
    selectedProduct: ComputedRef<any>;
    settingsSubTab: Ref<SettingsSubTab>;
    loading: Ref<boolean>;
    loadError: Ref<string>;
    publicKey: Ref<string>;
    engineHealth: Ref<{ ok: boolean; version?: string; sandboxMode?: boolean } | null>;
    products: Ref<any[]>;
    licenses: Ref<any[]>;
    upstreams: Ref<any[]>;
    connectors: Ref<any[]>;
    resellers: Ref<any[]>;
    domains: Ref<any[]>;
    auditLogs: Ref<any[]>;
    meteringMetrics: Ref<any[]>;
    accountPlan: Ref<any>;
    ledgerEntries: Ref<any[]>;
    payoutSummary: Ref<any>;
    showNewProductModal: Ref<boolean>;
    creatingProd: Ref<boolean>;
    createdApiKeyReveal: Ref<{ appId: string; name: string; apiKey: string } | null>;
  },
  showToast: (m: string, v?: "success" | "error") => void,
  openWorkspace: (pid: string, tab?: WsTab) => Promise<void>
) {
  const switchingProductMode = ref(false);

  async function fetchProductContextData(pid: string) {
    refs.publicKey.value = "";
    try {
      const [pkRes, audRes, mtrRes] = await Promise.all([
        fetch(`/v1/products/${encodeURIComponent(pid)}/public-key`),
        fetch(`/v1/audit-logs?appId=${encodeURIComponent(pid)}&limit=50`),
        fetch(`/v1/metering/summary?appId=${encodeURIComponent(pid)}`),
      ]);
      if (pkRes.ok) refs.publicKey.value = (await pkRes.json()).publicKeyB64 || "";
      if (audRes.ok) refs.auditLogs.value = (await audRes.json()).logs || [];
      if (mtrRes.ok) refs.meteringMetrics.value = (await mtrRes.json()).metrics || [];
    } catch {
      // non-fatal
    }
  }

  async function loadOverview() {
    refs.loading.value = true;
    refs.loadError.value = "";
    try {
      const responses = await Promise.all([
        fetch("/v1/products"),
        fetch("/v1/licenses"),
        fetch("/v1/proxy-upstreams"),
        fetch("/v1/billing-connectors"),
        fetch("/v1/reseller/orgs"),
        fetch("/v1/domains"),
        fetch("/v1/audit-logs?limit=25"),
        fetch("/v1/metering/summary"),
        fetch("/v1/account/plan"),
        fetch("/v1/account/ledger"),
        fetch("/v1/account/payouts"),
        fetch("/health"),
      ]);
      if (responses.slice(0, 11).some((r) => r.status === 401)) {
        window.location.href = `/login/?redirect=${encodeURIComponent(route.fullPath)}`;
        return;
      }
      const [pR, lR, uR, cR, rR, dR, aR, mR, plR, leR, pyR, hR] = responses;
      if (pR.ok) refs.products.value = (await pR.json()).products || [];
      if (lR.ok) refs.licenses.value = (await lR.json()).licenses || [];
      if (uR.ok) refs.upstreams.value = (await uR.json()).upstreams || [];
      if (cR.ok) refs.connectors.value = (await cR.json()).connectors || [];
      if (rR.ok) refs.resellers.value = (await rR.json()).resellers || [];
      if (dR.ok) refs.domains.value = (await dR.json()).domains || [];
      if (aR.ok && refs.context.value === "global")
        refs.auditLogs.value = (await aR.json()).logs || [];
      if (mR.ok && refs.context.value === "global")
        refs.meteringMetrics.value = (await mR.json()).metrics || [];
      if (plR.ok) refs.accountPlan.value = await plR.json();
      if (leR.ok) refs.ledgerEntries.value = (await leR.json()).entries || [];
      if (pyR.ok) refs.payoutSummary.value = await pyR.json();
      if (hR.ok) refs.engineHealth.value = await hR.json();
      if (refs.selectedProductId.value && refs.context.value === "product") {
        await fetchProductContextData(refs.selectedProductId.value);
      }
    } catch (e: any) {
      refs.loadError.value = extractApiError(e?.message, "Gagal memuat data workspace");
    } finally {
      refs.loading.value = false;
    }
  }

  async function switchProductEnvMode(mode: "live" | "test") {
    const prod = refs.selectedProduct.value;
    if (!prod || prod.mode === mode || switchingProductMode.value) return;
    switchingProductMode.value = true;
    try {
      const updated = await apiJson<any>(`/v1/products/${encodeURIComponent(prod.id)}`, {
        method: "PATCH",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ mode }),
      });
      const nextMode = updated.mode === "test" || updated.mode === "live" ? updated.mode : mode;
      refs.products.value = refs.products.value.map((p) =>
        p.id === prod.id ? { ...p, mode: nextMode } : p
      );
      showToast(
        nextMode !== mode
          ? "Mode UI diubah (restart tertaut-server untuk simpan ke DB)"
          : `Mode produk diubah ke ${nextMode.toUpperCase()}`
      );
    } catch (e: any) {
      showToast(extractApiError(e?.message, "Gagal mengubah mode produk"), "error");
    } finally {
      switchingProductMode.value = false;
    }
  }

  async function createProduct(payload: any) {
    refs.creatingProd.value = true;
    try {
      const slug =
        payload.slug.trim() ||
        payload.name
          .trim()
          .toLowerCase()
          .replace(/[^a-z0-9]+/g, "-");
      const data = await apiJson<any>("/v1/products", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ ...payload, name: payload.name.trim(), slug }),
      });
      refs.showNewProductModal.value = false;
      if (data.apiKey)
        refs.createdApiKeyReveal.value = { appId: data.id, name: data.name, apiKey: data.apiKey };
      await loadOverview();
      showToast(`Produk ${data.name} dibuat`, "success");
      if (payload.startWith === "import") {
        refs.settingsSubTab.value = "import";
        await openWorkspace(data.id, "settings");
      } else {
        await openWorkspace(data.id, "overview");
      }
    } catch (e: any) {
      showToast(extractApiError(e?.message, "Gagal membuat produk"), "error");
    } finally {
      refs.creatingProd.value = false;
    }
  }

  return {
    switchingProductMode,
    fetchProductContextData,
    loadOverview,
    switchProductEnvMode,
    createProduct,
    copyEd25519Key: async () => {
      if (refs.publicKey.value && (await copyText(refs.publicKey.value))) {
        showToast(`Ed25519 Key (${refs.selectedProductId.value}) disalin`, "success");
      }
    },
    copyNewApiKey: async () => {
      if (
        refs.createdApiKeyReveal.value &&
        (await copyText(refs.createdApiKeyReveal.value.apiKey))
      ) {
        showToast("S2S API Key produk disalin", "success");
      }
    },
    signOut: async () => {
      await authClient.signOut();
      window.location.href = "/login/";
    },
  };
}
