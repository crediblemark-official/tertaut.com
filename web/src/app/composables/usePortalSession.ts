import { onMounted, ref } from "vue";
import { apiJson, copyText, extractApiError } from "../lib/api";
import type { ActivationItem, LicenseItem } from "../lib/portalTypes";
export type { ActivationItem, LicenseItem };

const PORTAL_TOKEN_KEY = "tertaut_portal_session_token";
const PORTAL_EMAIL_KEY = "tertaut_portal_session_email";

export function usePortalSession() {
  const email = ref("");
  const token = ref("");
  const sessionToken = ref("");
  const step = ref<"request" | "verify" | "portal">("request");
  const loading = ref(false);
  const message = ref("");
  const error = ref("");
  const licenses = ref<LicenseItem[]>([]);
  const invoices = ref<any[]>([]);
  const releases = ref<any[]>([]);
  const brandName = ref<string | null>(null);

  async function loadExtras(tok: string) {
    try {
      const [invRes, relRes] = await Promise.all([
        apiJson<any>("/v1/portal/invoices", { headers: { Authorization: `Bearer ${tok}` } }),
        apiJson<any>("/v1/portal/releases", { headers: { Authorization: `Bearer ${tok}` } }),
      ]);
      invoices.value = invRes.invoices || [];
      releases.value = relRes.releases || [];
    } catch {
      // non-fatal for portal extras
    }
  }
  const confirmUnlinkId = ref<string | null>(null);
  const copiedKeyId = ref<string | null>(null);

  async function restoreSession(tok: string) {
    loading.value = true;
    try {
      const data = await apiJson<any>("/v1/portal/licenses", {
        headers: { Authorization: `Bearer ${tok}` },
      });
      email.value = data.email || email.value;
      licenses.value = data.licenses || [];
      step.value = "portal";
      void loadExtras(tok);
    } catch {
      sessionStorage.removeItem(PORTAL_TOKEN_KEY);
      sessionStorage.removeItem(PORTAL_EMAIL_KEY);
      sessionToken.value = "";
      step.value = "request";
    } finally {
      loading.value = false;
    }
  }

  async function verifyToken() {
    loading.value = true;
    error.value = "";
    message.value = "";
    try {
      const data = await apiJson<any>("/v1/portal/verify", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ token: token.value.trim() }),
      });
      email.value = data.email || email.value;
      sessionToken.value = data.portalSessionToken || "";
      licenses.value = data.licenses || [];
      if (sessionToken.value) {
        sessionStorage.setItem(PORTAL_TOKEN_KEY, sessionToken.value);
        sessionStorage.setItem(PORTAL_EMAIL_KEY, email.value);
        void loadExtras(sessionToken.value);
      }
      if (window.location.search.includes("token=")) {
        window.history.replaceState({}, "", "/portal/");
      }
      step.value = "portal";
    } catch (e: any) {
      error.value = extractApiError(e?.message, "Token tidak valid atau kedaluwarsa");
    } finally {
      loading.value = false;
    }
  }

  onMounted(async () => {
    try {
      const res = await fetch("/v1/portal/branding");
      if (res.ok) {
        const data = await res.json();
        if (data.customDomain && data.productName) {
          brandName.value = data.productName;
        }
      }
    } catch {
      // ignore branding fallback
    }

    const params = new URLSearchParams(window.location.search);
    const urlTok = params.get("token")?.trim();
    if (urlTok) {
      token.value = urlTok;
      step.value = "verify";
      await verifyToken();
      return;
    }

    const savedTok = sessionStorage.getItem(PORTAL_TOKEN_KEY) || "";
    const savedEmail = sessionStorage.getItem(PORTAL_EMAIL_KEY) || "";
    if (savedTok) {
      sessionToken.value = savedTok;
      email.value = savedEmail;
      await restoreSession(savedTok);
    }
  });

  async function copyKey(id: string, key: string) {
    if (await copyText(key)) {
      copiedKeyId.value = id;
      setTimeout(() => {
        if (copiedKeyId.value === id) copiedKeyId.value = null;
      }, 1500);
    }
  }

  async function requestMagicLink() {
    loading.value = true;
    error.value = "";
    message.value = "";
    try {
      const data = await apiJson<any>("/v1/portal/magic-link", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ email: email.value.trim() }),
      });
      step.value = "verify";
      message.value = data.devToken
        ? `Token mode test: ${data.devToken}`
        : "Tautan masuk telah dikirim ke email Anda.";
      if (data.devToken) token.value = data.devToken;
    } catch (e: any) {
      error.value = extractApiError(e?.message, "Gagal mengirim tautan masuk");
    } finally {
      loading.value = false;
    }
  }

  async function unlinkDevice(activationId: string) {
    loading.value = true;
    error.value = "";
    try {
      await apiJson(`/v1/portal/activations/${encodeURIComponent(activationId)}`, {
        method: "DELETE",
        headers: { Authorization: `Bearer ${sessionToken.value}` },
      });
      licenses.value = licenses.value.map((lic) => ({
        ...lic,
        activations: lic.activations.filter((a) => a.id !== activationId),
      }));
      confirmUnlinkId.value = null;
      message.value = "Ikatan perangkat berhasil dilepas.";
    } catch (e: any) {
      error.value = extractApiError(e?.message, "Gagal melepas perangkat");
    } finally {
      loading.value = false;
    }
  }

  async function logoutPortal() {
    if (sessionToken.value) {
      try {
        await fetch("/v1/portal/logout", {
          method: "POST",
          headers: { Authorization: `Bearer ${sessionToken.value}` },
        });
      } catch {
        // ignore
      }
    }
    sessionStorage.removeItem(PORTAL_TOKEN_KEY);
    sessionStorage.removeItem(PORTAL_EMAIL_KEY);
    sessionToken.value = "";
    licenses.value = [];
    invoices.value = [];
    releases.value = [];
    token.value = "";
    message.value = "";
    error.value = "";
    step.value = "request";
  }

  return {
    email,
    token,
    step,
    loading,
    message,
    error,
    licenses,
    invoices,
    releases,
    brandName,
    confirmUnlinkId,
    copiedKeyId,
    copyKey,
    requestMagicLink,
    verifyToken,
    unlinkDevice,
    logoutPortal,
  };
}
