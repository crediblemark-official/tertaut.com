import { computed, onMounted, ref, watch } from "vue";
import {
  apiJson,
  copyText,
  extractApiError,
  formatCurrency,
  getApiBaseOrigin,
  getDocsOrigin,
  getWebOrigin,
} from "../lib/api";

export function useProductOverview(
  props: {
    appId: string;
    publicKey: string;
    apiKeyPreview?: string;
    testApiKeyPreview?: string;
    revealedApiKey?: string;
    viewMode?: "live" | "test";
  },
  emit: {
    (e: "toast", msg: string, variant?: "success" | "error"): void;
    (e: "error", msg: string): void;
    (e: "apiKeyRotated", payload: { mode?: string; apiKey: string; apiKeyPreview: string }): void;
  }
) {
  const rotatingApiKey = ref(false);
  const confirmRotateApiKey = ref(false);
  const rotatingTestApiKey = ref(false);
  const confirmRotateTestApiKey = ref(false);
  const revealedTestApiKey = ref("");
  const showManualCode = ref(false);
  const verifying = ref(false);
  const liveSnapshot = ref<any>(null);

  const viewMode = computed<"live" | "test">(() => (props.viewMode === "test" ? "test" : "live"));
  const baseOrigin = computed(() => getApiBaseOrigin());
  const webOrigin = computed(() => getWebOrigin());
  const docsOrigin = computed(() => getDocsOrigin());
  const safePublicKey = computed(() => props.publicKey || "<TERTAUT_PUBLIC_KEY_ED25519>");
  const activeRevealedKey = computed(() =>
    viewMode.value === "test" ? revealedTestApiKey.value : props.revealedApiKey || ""
  );
  const displayApiKey = computed(() =>
    viewMode.value === "test"
      ? revealedTestApiKey.value || props.testApiKeyPreview || "tt_test_••••"
      : props.revealedApiKey || props.apiKeyPreview || "tt_live_••••"
  );
  const envTemplate = computed(
    () =>
      `TERTAUT_BASE_URL=${baseOrigin.value}\nTERTAUT_APP_ID=${props.appId}\nTERTAUT_PUBLIC_KEY=${safePublicKey.value}\nTERTAUT_API_KEY=${activeRevealedKey.value || "<ganti_dengan_api_key_anda>"}`
  );

  async function copyField(value: string, label: string) {
    if (!value) return emit("toast", `${label} belum tersedia`, "error");
    const ok = await copyText(value);
    emit("toast", ok ? `${label} disalin` : `Gagal menyalin ${label}`, ok ? "success" : "error");
  }

  async function rotateApiKey(mode: "live" | "test") {
    const isTest = mode === "test";
    const confirmRef = isTest ? confirmRotateTestApiKey : confirmRotateApiKey;
    if (!confirmRef.value) {
      confirmRef.value = true;
      return;
    }
    const busyRef = isTest ? rotatingTestApiKey : rotatingApiKey;
    busyRef.value = true;
    try {
      const url = `/v1/products/${encodeURIComponent(props.appId)}/rotate-api-key${isTest ? "?mode=test" : ""}`;
      const data = await apiJson<{ appId: string; apiKey: string; apiKeyPreview: string }>(url, {
        method: "POST",
      });
      confirmRef.value = false;
      if (isTest) revealedTestApiKey.value = data.apiKey;
      emit("apiKeyRotated", {
        mode: isTest ? "test" : undefined,
        apiKey: data.apiKey,
        apiKeyPreview: data.apiKeyPreview,
      });
      emit("toast", `${isTest ? "Test" : "Live"} API Key baru diterbitkan.`);
    } catch (e: any) {
      emit("toast", extractApiError(e?.message, "Gagal merotasi API Key"), "error");
    } finally {
      busyRef.value = false;
    }
  }

  async function loadVerifySnapshot(notify = false) {
    verifying.value = true;
    try {
      liveSnapshot.value = await apiJson<any>(
        `/v1/products/${encodeURIComponent(props.appId)}/verify`
      );
      if (notify) emit("toast", "Verifikasi konfigurasi produk berhasil.");
    } catch (e: any) {
      if (notify) emit("error", extractApiError(e?.message, "Gagal memverifikasi setup produk"));
    } finally {
      verifying.value = false;
    }
  }

  watch(
    () => props.appId,
    () => void loadVerifySnapshot(false)
  );
  onMounted(() => void loadVerifySnapshot(false));

  const verifyResult = computed(() => {
    const s = liveSnapshot.value;
    if (!s) return null;
    return {
      ready: Boolean(s?.checks?.readyForCheckout),
      pricesCount: Array.isArray(s?.prices) ? s.prices.length : 0,
      entitlementsCount: Array.isArray(s?.entitlements) ? s.entitlements.length : 0,
      mappingsCount: Array.isArray(s?.mappings) ? s.mappings.length : 0,
      hasPublicKey: Boolean(s?.checks?.hasPublicKey),
    };
  });

  const aiPrompt = computed(() => {
    const key = activeRevealedKey.value || "<TERTAUT_API_KEY>";
    const modeTag = viewMode.value === "test" ? "MODE TEST" : "MODE LIVE";
    const prices = Array.isArray(liveSnapshot.value?.prices) ? liveSnapshot.value.prices : [];
    const ents = Array.isArray(liveSnapshot.value?.entitlements)
      ? liveSnapshot.value.entitlements
      : [];
    const priceLine = prices.length
      ? prices
          .map((p: any) => `${p.id} (${p.name}: ${formatCurrency(p.amountIdr ?? 0, "IDR")})`)
          .join(", ")
      : "belum ada paket aktif (sync lewat /sync)";
    const entLine = ents.length ? ents.map((e: any) => e.key).join(", ") : "pro_access";

    return [
      `Integrasikan aplikasi ini dengan Tertaut (${baseOrigin.value}) [${modeTag}]:`,
      `1. Env: TERTAUT_BASE_URL=${baseOrigin.value}, TERTAUT_APP_ID=${props.appId}, TERTAUT_PUBLIC_KEY=${safePublicKey.value}, TERTAUT_API_KEY=${key}`,
      `2. Konfigurasi Aktif Saat Ini:`,
      `   - Paket Harga: ${priceLine}`,
      `   - Entitlements: ${entLine}`,
      `3. Auto-Konfigurasi & Verifikasi via API (header x-tertaut-api-key: $TERTAUT_API_KEY):`,
      `   - Verifikasi status: GET ${baseOrigin.value}/v1/products/${props.appId}/verify`,
      `   - Sync paket/entitlement (idempoten): POST ${baseOrigin.value}/v1/products/${props.appId}/sync`,
      `4. Checkout /pay/: ${webOrigin.value}/pay/?app=${props.appId}${viewMode.value === "test" ? "&test=1" : ""}`,
      `5. Cek hak akses SaaS (backend): GET ${baseOrigin.value}/v1/customers/<email>/entitlements (header x-tertaut-api-key) -> cek key aktif (${entLine}).`,
      `6. Lisensi & Offline Ed25519: pelajari tipe lisensi (node_locked, floating, perpetual_fallback, domain_bound, server_bound, hardware_feature) & SDK di ${docsOrigin.value}.`,
    ].join("\n");
  });

  return {
    rotatingApiKey,
    confirmRotateApiKey,
    rotatingTestApiKey,
    confirmRotateTestApiKey,
    showManualCode,
    verifying,
    viewMode,
    baseOrigin,
    safePublicKey,
    activeRevealedKey,
    displayApiKey,
    envTemplate,
    copyField,
    rotateApiKey,
    loadVerifySnapshot,
    verifyResult,
    aiPrompt,
  };
}
