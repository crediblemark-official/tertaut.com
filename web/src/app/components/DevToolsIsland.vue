<script setup lang="ts">
import { computed, ref } from "vue";

const activeTab = ref<"lease" | "eula" | "airgap">("lease");

const payloadB64 = ref("");
const decodedLease = computed(() => {
  if (!payloadB64.value.trim()) return "";
  try {
    const norm = payloadB64.value.trim().replace(/-/g, "+").replace(/_/g, "/");
    return JSON.stringify(JSON.parse(atob(norm)), null, 2);
  } catch {
    return "Payload bukan JSON base64url yang valid (atau berformat MessagePack biner).";
  }
});

const companyName = ref("PT Contoh Software");
const productName = ref("Aplikasi Pro");
const maxSeats = ref(3);
const generatedEula = computed(
  () =>
    `END-USER LICENSE AGREEMENT (EULA)\n\nProduk: ${productName.value}\nPenerbit: ${companyName.value}\n\n1. Pemberian Lisensi: Penerbit memberikan hak non-eksklusif untuk menginstal dan menjalankan ${productName.value} hingga ${maxSeats.value} perangkat aktif.\n2. Proteksi & Telemetri: Aplikasi memverifikasi tanda tangan kriptografis Ed25519 dan pengikatan HWID secara offline.\n3. Penghentian: Refund, chargeback, atau pelanggaran ketentuan otomatis mencabut hak akses lisensi.`
);

const challengeToken = ref("");
const airgapResponse = ref("");
const airgapError = ref("");

async function testAirgapExchange() {
  airgapError.value = "";
  airgapResponse.value = "";
  try {
    const res = await fetch("/v1/licenses/airgap/exchange", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ challengeToken: challengeToken.value }),
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data?.error?.message || "Gagal memproses challenge");
    airgapResponse.value = data.responseToken;
  } catch (e: any) {
    airgapError.value = e.message;
  }
}
</script>

<template>
  <section class="mx-auto max-w-4xl px-4 py-16 sm:px-6">
    <p class="font-mono text-xs font-semibold uppercase tracking-widest text-amber-700">
      Free Developer Utilities
    </p>
    <h1 class="mt-2 text-3xl font-bold tracking-tight text-slate-900">
      Perkakas Lisensi Gratis untuk Developer
    </h1>
    <p class="mt-2 text-sm text-slate-600">
      Inspeksi payload Ed25519 lease, buat draft EULA komersial, dan uji pertukaran token aktivasi
      air-gapped.
    </p>

    <div class="mt-6 flex flex-wrap gap-2 border-b border-slate-200 pb-3">
      <button
        @click="activeTab = 'lease'"
        :class="activeTab === 'lease' ? 'bg-slate-900 text-white' : 'bg-slate-100 text-slate-700'"
        class="rounded-lg px-3 py-1.5 text-sm font-medium"
      >
        Ed25519 Lease Inspector
      </button>
      <button
        @click="activeTab = 'eula'"
        :class="activeTab === 'eula' ? 'bg-slate-900 text-white' : 'bg-slate-100 text-slate-700'"
        class="rounded-lg px-3 py-1.5 text-sm font-medium"
      >
        EULA Generator
      </button>
      <button
        @click="activeTab = 'airgap'"
        :class="activeTab === 'airgap' ? 'bg-slate-900 text-white' : 'bg-slate-100 text-slate-700'"
        class="rounded-lg px-3 py-1.5 text-sm font-medium"
      >
        Air-Gapped Challenge Tester
      </button>
    </div>

    <div
      v-if="activeTab === 'lease'"
      class="mt-6 space-y-4 rounded-xl border border-slate-200 bg-white p-6"
    >
      <textarea
        v-model="payloadB64"
        rows="4"
        placeholder="Tempel payload_b64 dari SignedLicenseLease (format JSON)..."
        class="w-full rounded-lg border border-slate-300 p-3 font-mono text-xs"
      ></textarea>
      <pre
        v-if="decodedLease"
        class="overflow-x-auto rounded-lg bg-slate-900 p-4 text-xs text-emerald-300"
        >{{ decodedLease }}</pre>
    </div>

    <div
      v-else-if="activeTab === 'eula'"
      class="mt-6 space-y-4 rounded-xl border border-slate-200 bg-white p-6"
    >
      <div class="grid gap-4 sm:grid-cols-3">
        <input
          v-model="companyName"
          class="rounded-lg border border-slate-300 px-3 py-2 text-sm"
          placeholder="Nama Perusahaan"
        />
        <input
          v-model="productName"
          class="rounded-lg border border-slate-300 px-3 py-2 text-sm"
          placeholder="Nama Produk"
        />
        <input
          v-model.number="maxSeats"
          type="number"
          min="1"
          class="rounded-lg border border-slate-300 px-3 py-2 text-sm"
          placeholder="Maks Perangkat"
        />
      </div>
      <textarea
        :value="generatedEula"
        readonly
        rows="7"
        class="w-full rounded-lg border border-slate-200 bg-slate-50 p-3 font-mono text-xs"
      ></textarea>
    </div>

    <div v-else class="mt-6 space-y-4 rounded-xl border border-slate-200 bg-white p-6">
      <textarea
        v-model="challengeToken"
        rows="3"
        placeholder="Tempel token TAUT-REQ-... dari mesin air-gapped"
        class="w-full rounded-lg border border-slate-300 p-3 font-mono text-xs"
      ></textarea>
      <button
        @click="testAirgapExchange"
        class="rounded-lg bg-slate-900 px-4 py-2 text-sm font-semibold text-white"
      >
        Tukar Menjadi Response Token
      </button>
      <p v-if="airgapError" class="text-sm text-red-600">{{ airgapError }}</p>
      <textarea
        v-if="airgapResponse"
        :value="airgapResponse"
        readonly
        rows="4"
        class="w-full rounded-lg bg-slate-900 p-3 font-mono text-xs text-amber-300"
      ></textarea>
    </div>
  </section>
</template>
