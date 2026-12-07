<script setup lang="ts">
import { onMounted, ref } from "vue";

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

const email = ref("");
const token = ref("");
const step = ref<"request" | "verify" | "portal">("request");
const loading = ref(false);
const message = ref("");
const error = ref("");
const licenses = ref<LicenseItem[]>([]);
const brandName = ref<string | null>(null);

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
});

async function requestMagicLink() {
  loading.value = true;
  error.value = "";
  message.value = "";
  try {
    const res = await fetch("/v1/portal/magic-link", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ email: email.value }),
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data?.error?.message || "Gagal mengirim magic link");
    step.value = "verify";
    message.value = data.devToken
      ? `Dev token: ${data.devToken}`
      : "Magic link telah dikirim ke email Anda.";
    if (data.devToken) token.value = data.devToken;
  } catch (e: any) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
}

async function verifyToken() {
  loading.value = true;
  error.value = "";
  try {
    const res = await fetch("/v1/portal/verify", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ token: token.value }),
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data?.error?.message || "Token tidak valid");
    licenses.value = data.licenses || [];
    step.value = "portal";
  } catch (e: any) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
}

async function unlinkDevice(activationId: string) {
  loading.value = true;
  error.value = "";
  try {
    const res = await fetch(`/v1/portal/activations/${encodeURIComponent(activationId)}`, {
      method: "DELETE",
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data?.error?.message || "Gagal melepas perangkat");
    licenses.value = licenses.value.map((lic) => ({
      ...lic,
      activations: lic.activations.filter((a) => a.id !== activationId),
    }));
  } catch (e: any) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <section class="mx-auto max-w-3xl px-4 py-16 sm:px-6">
    <p class="font-mono text-xs font-semibold uppercase tracking-widest text-amber-700">
      {{ brandName ? `${brandName} — Customer Portal` : "Self-Serve Customer Portal" }}
    </p>
    <h1 class="mt-2 text-3xl font-bold tracking-tight text-slate-900">
      Kelola Lisensi &amp; Perangkat Anda
    </h1>
    <p class="mt-2 text-sm text-slate-600">
      Masuk via Magic-Link untuk melihat perangkat aktif, memindahkan lisensi, atau melepas ikatan
      HWID secara mandiri.
    </p>

    <div
      v-if="error"
      class="mt-6 rounded-lg border border-red-200 bg-red-50 p-3 text-sm text-red-700"
    >
      {{ error }}
    </div>
    <div
      v-if="message"
      class="mt-6 rounded-lg border border-amber-200 bg-amber-50 p-3 text-sm text-amber-800"
    >
      {{ message }}
    </div>

    <form
      v-if="step === 'request'"
      @submit.prevent="requestMagicLink"
      class="mt-6 space-y-4 rounded-xl border border-slate-200 bg-white p-6"
    >
      <label class="block text-sm font-medium text-slate-700">
        Email Pembelian Lisensi
        <input
          v-model="email"
          type="email"
          required
          placeholder="nama@perusahaan.com"
          class="mt-1.5 w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-amber-500 focus:outline-none"
        />
      </label>
      <button
        type="submit"
        :disabled="loading"
        class="rounded-lg bg-slate-900 px-4 py-2 text-sm font-semibold text-white hover:bg-slate-800 disabled:opacity-50"
      >
        {{ loading ? "Mengirim..." : "Kirim Magic-Link" }}
      </button>
    </form>

    <form
      v-else-if="step === 'verify'"
      @submit.prevent="verifyToken"
      class="mt-6 space-y-4 rounded-xl border border-slate-200 bg-white p-6"
    >
      <label class="block text-sm font-medium text-slate-700">
        Token Verifikasi Magic-Link
        <input
          v-model="token"
          type="text"
          required
          class="mt-1.5 w-full rounded-lg border border-slate-300 px-3 py-2 font-mono text-sm focus:border-amber-500 focus:outline-none"
        />
      </label>
      <div class="flex items-center gap-4">
        <button
          type="submit"
          :disabled="loading"
          class="rounded-lg bg-slate-900 px-4 py-2 text-sm font-semibold text-white hover:bg-slate-800 disabled:opacity-50"
        >
          Verifikasi &amp; Masuk
        </button>
        <button type="button" @click="step = 'request'" class="text-sm text-slate-600 underline">
          Ganti Email
        </button>
      </div>
    </form>

    <div v-else class="mt-6 space-y-4">
      <div
        v-if="licenses.length === 0"
        class="rounded-xl border border-slate-200 bg-white p-6 text-sm text-slate-600"
      >
        Belum ada lisensi aktif untuk <strong>{{ email }}</strong
        >.
      </div>
      <div
        v-for="lic in licenses"
        :key="lic.id"
        class="rounded-xl border border-slate-200 bg-white p-6"
      >
        <div
          class="flex flex-wrap items-center justify-between gap-2 border-b border-slate-100 pb-4"
        >
          <div>
            <p class="font-mono text-base font-bold text-slate-900">{{ lic.licenseKey }}</p>
            <p class="text-xs text-slate-500">
              App: {{ lic.appId }} • Maks {{ lic.maxSeats }} perangkat
            </p>
          </div>
          <span
            class="rounded-full bg-emerald-100 px-2.5 py-1 text-xs font-semibold text-emerald-800"
          >
            {{ lic.status }}
          </span>
        </div>

        <div class="mt-4 space-y-2">
          <p class="text-xs font-semibold uppercase tracking-wider text-slate-500">
            Perangkat Terikat ({{ lic.activations.length }}/{{ lic.maxSeats }})
          </p>
          <p v-if="lic.activations.length === 0" class="text-xs text-slate-500">
            Belum ada perangkat yang diaktivasi.
          </p>
          <div
            v-for="act in lic.activations"
            :key="act.id"
            class="flex items-center justify-between rounded-lg border border-slate-100 bg-slate-50 px-3 py-2 text-xs"
          >
            <div>
              <p class="font-medium text-slate-800">
                {{ act.deviceName || "Perangkat Terdaftar" }}
              </p>
              <p class="font-mono text-[11px] text-slate-500">{{ act.hwidHash }}</p>
            </div>
            <button
              @click="unlinkDevice(act.id)"
              :disabled="loading"
              class="rounded border border-red-200 bg-white px-2.5 py-1 font-medium text-red-600 hover:bg-red-50"
            >
              Lepas HWID
            </button>
          </div>
        </div>
      </div>
    </div>
  </section>
</template>
