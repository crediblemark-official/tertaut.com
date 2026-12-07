<script setup lang="ts">
import { onMounted, ref } from "vue";
import AppIcon from "./AppIcon.vue";
import { apiJson, copyText, extractApiError } from "../lib/api";

interface ActivationItem {
  id: string;
  hwidHash: string;
  deviceName?: string | null;
  lastValidatedAt: string;
}

interface LicenseItem {
  id: string;
  licenseKey: string;
  status: string;
  maxSeats: number;
  expiresAt?: string | null;
  appId: string;
  activations: ActivationItem[];
}

const PORTAL_TOKEN_KEY = "tertaut_portal_session_token";
const PORTAL_EMAIL_KEY = "tertaut_portal_session_email";

const email = ref("");
const token = ref("");
const sessionToken = ref("");
const step = ref<"request" | "verify" | "portal">("request");
const loading = ref(false);
const message = ref("");
const error = ref("");
const licenses = ref<LicenseItem[]>([]);
const brandName = ref<string | null>(null);
const confirmUnlinkId = ref<string | null>(null);
const copiedKeyId = ref<string | null>(null);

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

async function restoreSession(tok: string) {
  loading.value = true;
  try {
    const data = await apiJson<any>("/v1/portal/licenses", {
      headers: { Authorization: `Bearer ${tok}` },
    });
    email.value = data.email || email.value;
    licenses.value = data.licenses || [];
    step.value = "portal";
  } catch {
    sessionStorage.removeItem(PORTAL_TOKEN_KEY);
    sessionStorage.removeItem(PORTAL_EMAIL_KEY);
    sessionToken.value = "";
    step.value = "request";
  } finally {
    loading.value = false;
  }
}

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
      ? `Token sandbox: ${data.devToken}`
      : "Tautan masuk telah dikirim ke email Anda.";
    if (data.devToken) token.value = data.devToken;
  } catch (e: any) {
    error.value = extractApiError(e?.message, "Gagal mengirim tautan masuk");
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
  token.value = "";
  message.value = "";
  error.value = "";
  step.value = "request";
}

function statusBadgeClass(status: string): string {
  switch ((status || "").toUpperCase()) {
    case "ACTIVE":
      return "border-zinc-950 bg-emerald-200 text-zinc-950";
    case "REVOKED":
      return "border-zinc-950 bg-rose-200 text-rose-950";
    default:
      return "border-zinc-950 bg-amber-200 text-zinc-950";
  }
}
</script>

<template>
  <section class="mx-auto max-w-3xl px-4 py-10 sm:px-6 sm:py-14">
    <div class="flex flex-wrap items-start justify-between gap-4 border-b border-zinc-900/15 pb-6">
      <div>
        <p class="font-mono text-xs font-bold uppercase tracking-widest text-amber-700">
          {{ brandName ? `${brandName} — Customer Portal` : "Self-Serve Customer Portal" }}
        </p>
        <h1 class="mt-1.5 text-2xl font-bold tracking-tight text-zinc-950 sm:text-3xl">
          Kelola Lisensi &amp; Perangkat Anda
        </h1>
        <p class="mt-1.5 text-sm text-zinc-600">
          Masuk via Magic-Link untuk melihat perangkat aktif, memindahkan lisensi, atau melepas
          ikatan HWID secara mandiri.
        </p>
      </div>
      <button
        v-if="step === 'portal'"
        type="button"
        @click="logoutPortal"
        class="brutal-btn-secondary min-h-[44px]"
      >
        Keluar Portal
      </button>
    </div>

    <div role="status" aria-live="polite" class="mt-6 space-y-2">
      <div
        v-if="error"
        class="flex items-center gap-2 border-2 border-rose-600 bg-rose-50 p-3 text-sm text-rose-800"
      >
        <AppIcon name="alert" :size="16" />
        <span>{{ error }}</span>
      </div>
      <div
        v-if="message"
        class="border-2 border-zinc-950 bg-amber-100 p-3 text-sm font-medium text-zinc-950"
      >
        {{ message }}
      </div>
    </div>

    <form
      v-if="step === 'request'"
      @submit.prevent="requestMagicLink"
      class="brutal-card mt-6 space-y-4 p-6"
    >
      <div>
        <label for="portal-email" class="mb-1.5 block text-sm font-semibold text-zinc-800">
          Email Pembelian Lisensi
        </label>
        <input
          id="portal-email"
          v-model="email"
          type="email"
          required
          placeholder="nama@perusahaan.com"
          class="brutal-input min-h-[44px] text-sm"
        />
      </div>
      <button type="submit" :disabled="loading" class="brutal-btn min-h-[44px] px-5 text-sm">
        {{ loading ? "Mengirim..." : "Kirim Magic-Link" }}
      </button>
    </form>

    <form
      v-else-if="step === 'verify'"
      @submit.prevent="verifyToken"
      class="brutal-card mt-6 space-y-4 p-6"
    >
      <div>
        <label for="portal-token" class="mb-1.5 block text-sm font-semibold text-zinc-800">
          Token Verifikasi Magic-Link
        </label>
        <input
          id="portal-token"
          v-model="token"
          type="text"
          required
          class="brutal-input min-h-[44px] font-mono text-sm"
        />
      </div>
      <div class="flex flex-wrap items-center gap-3">
        <button type="submit" :disabled="loading" class="brutal-btn min-h-[44px] px-5 text-sm">
          {{ loading ? "Memverifikasi..." : "Verifikasi & Masuk" }}
        </button>
        <button type="button" @click="step = 'request'" class="brutal-btn-secondary min-h-[44px]">
          Ganti Email
        </button>
      </div>
    </form>

    <div v-else class="mt-6 space-y-4">
      <div
        class="flex items-center justify-between border border-zinc-900/15 bg-white px-4 py-2.5 text-xs text-zinc-600"
      >
        <span
          >Masuk sebagai <strong class="text-zinc-950">{{ email }}</strong></span
        >
        <span class="font-mono">{{ licenses.length }} lisensi</span>
      </div>

      <div v-if="licenses.length === 0" class="brutal-card p-6 text-sm text-zinc-600">
        Belum ada lisensi terdaftar untuk <strong>{{ email }}</strong
        >.
      </div>

      <div v-for="lic in licenses" :key="lic.id" class="brutal-card p-5 sm:p-6">
        <div
          class="flex flex-wrap items-center justify-between gap-3 border-b border-zinc-900/15 pb-4"
        >
          <div>
            <div class="flex flex-wrap items-center gap-2">
              <p class="font-mono text-base font-bold text-zinc-950">{{ lic.licenseKey }}</p>
              <button
                type="button"
                @click="copyKey(lic.id, lic.licenseKey)"
                class="brutal-btn-secondary min-h-[36px] px-2.5 py-1"
              >
                <AppIcon :name="copiedKeyId === lic.id ? 'check' : 'copy'" :size="13" />
                <span>{{ copiedKeyId === lic.id ? "Disalin" : "Salin" }}</span>
              </button>
            </div>
            <p class="mt-1 font-mono text-xs text-zinc-500">
              App: {{ lic.appId }} • Maks {{ lic.maxSeats }} perangkat
            </p>
          </div>
          <span
            class="border px-2.5 py-1 font-mono text-xs font-bold uppercase"
            :class="statusBadgeClass(lic.status)"
          >
            {{ lic.status }}
          </span>
        </div>

        <div class="mt-4 space-y-2">
          <p class="font-mono text-xs font-semibold uppercase tracking-wider text-zinc-500">
            Perangkat Terikat ({{ lic.activations.length }}/{{ lic.maxSeats }})
          </p>
          <p v-if="lic.activations.length === 0" class="text-xs text-zinc-500">
            Belum ada perangkat yang diaktivasi.
          </p>
          <div
            v-for="act in lic.activations"
            :key="act.id"
            class="flex flex-wrap items-center justify-between gap-2 border border-zinc-900/20 bg-zinc-50 px-3 py-2.5 text-xs"
          >
            <div>
              <p class="font-semibold text-zinc-900">
                {{ act.deviceName || "Perangkat Terdaftar" }}
              </p>
              <p class="font-mono text-[11px] text-zinc-500">{{ act.hwidHash }}</p>
            </div>
            <div v-if="confirmUnlinkId === act.id" class="flex items-center gap-2">
              <button
                @click="unlinkDevice(act.id)"
                :disabled="loading"
                class="min-h-[44px] border-2 border-zinc-950 bg-rose-600 px-3 text-xs font-bold text-white shadow-[2px_2px_0_#09090b] hover:bg-rose-700"
              >
                Konfirmasi Lepas
              </button>
              <button @click="confirmUnlinkId = null" class="brutal-btn-secondary min-h-[44px]">
                Batal
              </button>
            </div>
            <button
              v-else
              @click="confirmUnlinkId = act.id"
              :disabled="loading"
              class="min-h-[44px] border border-rose-600 bg-white px-3 font-semibold text-rose-700 hover:bg-rose-50"
            >
              Lepas HWID
            </button>
          </div>
        </div>
      </div>
    </div>
  </section>
</template>
