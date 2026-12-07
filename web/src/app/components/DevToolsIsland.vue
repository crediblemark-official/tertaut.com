<script setup lang="ts">
import { computed, ref } from "vue";
import { apiJson, copyText, extractApiError } from "../lib/api";

const activeTab = ref<"lease" | "eula" | "airgap">("lease");

const payloadB64 = ref("");
const signatureB64 = ref("");
const publicKeyB64 = ref("");
const verifyResult = ref<"idle" | "valid" | "invalid" | "unsupported">("idle");
const verifyMessage = ref("");

const decodedLease = computed(() => {
  if (!payloadB64.value.trim()) return "";
  try {
    const norm = payloadB64.value.trim().replace(/-/g, "+").replace(/_/g, "/");
    const pad = norm.length % 4 === 0 ? norm : norm + "=".repeat(4 - (norm.length % 4));
    return JSON.stringify(JSON.parse(atob(pad)), null, 2);
  } catch {
    return "Payload bukan JSON base64url yang valid (atau berformat MessagePack biner).";
  }
});

function b64UrlToBytes(b64: string): Uint8Array {
  const norm = b64.trim().replace(/-/g, "+").replace(/_/g, "/");
  const pad = norm.length % 4 === 0 ? norm : norm + "=".repeat(4 - (norm.length % 4));
  const bin = atob(pad);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
  return out;
}

async function verifyEd25519Lease() {
  verifyResult.value = "idle";
  verifyMessage.value = "";
  if (!payloadB64.value.trim() || !signatureB64.value.trim() || !publicKeyB64.value.trim()) {
    verifyResult.value = "invalid";
    verifyMessage.value = "Isi payload_b64, signature_b64, dan publicKeyB64 untuk memverifikasi.";
    return;
  }
  try {
    const subtle = window.crypto?.subtle;
    if (!subtle) {
      verifyResult.value = "unsupported";
      verifyMessage.value = "Web Crypto API tidak tersedia di konteks browser ini.";
      return;
    }
    const rawPub = b64UrlToBytes(publicKeyB64.value);
    const sigBytes = b64UrlToBytes(signatureB64.value);
    const msgBytes = b64UrlToBytes(payloadB64.value);
    const key = await subtle.importKey(
      "raw",
      rawPub.buffer as ArrayBuffer,
      { name: "Ed25519" },
      false,
      ["verify"]
    );
    const ok = await subtle.verify(
      "Ed25519",
      key,
      sigBytes.buffer as ArrayBuffer,
      msgBytes.buffer as ArrayBuffer
    );
    verifyResult.value = ok ? "valid" : "invalid";
    verifyMessage.value = ok
      ? "Signature Ed25519 VALID — payload autentik & belum dimodifikasi."
      : "Signature Ed25519 TIDAK VALID — payload atau kunci publik tidak cocok.";
  } catch (e: any) {
    verifyResult.value = "invalid";
    verifyMessage.value =
      e?.message || "Browser belum mendukung Ed25519 WebCrypto atau format base64 salah.";
  }
}

const companyName = ref("PT Contoh Software");
const productName = ref("Aplikasi Pro");
const maxSeats = ref(3);
const eulaCopied = ref(false);
const generatedEula = computed(
  () =>
    `END-USER LICENSE AGREEMENT (EULA)\n\nProduk: ${productName.value}\nPenerbit: ${companyName.value}\n\n1. Pemberian Lisensi: Penerbit memberikan hak non-eksklusif untuk menginstal dan menjalankan ${productName.value} hingga ${maxSeats.value} perangkat aktif.\n2. Proteksi & Telemetri: Aplikasi memverifikasi tanda tangan kriptografis Ed25519 dan pengikatan HWID secara offline.\n3. Penghentian: Refund, chargeback, atau pelanggaran ketentuan otomatis mencabut hak akses lisensi.`
);

async function copyEula() {
  if (await copyText(generatedEula.value)) {
    eulaCopied.value = true;
    setTimeout(() => (eulaCopied.value = false), 1500);
  }
}

const challengeToken = ref("");
const airgapResponse = ref("");
const airgapError = ref("");
const airgapBusy = ref(false);
const airgapCopied = ref(false);

async function testAirgapExchange() {
  if (!challengeToken.value.trim()) {
    airgapError.value = "Masukkan token TAUT-REQ-... terlebih dahulu.";
    return;
  }
  airgapBusy.value = true;
  airgapError.value = "";
  airgapResponse.value = "";
  try {
    const data = await apiJson<any>("/v1/licenses/airgap/exchange", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ challengeToken: challengeToken.value.trim() }),
    });
    airgapResponse.value = data.responseToken || "";
  } catch (e: any) {
    airgapError.value = extractApiError(e?.message, "Gagal memproses challenge");
  } finally {
    airgapBusy.value = false;
  }
}

async function copyAirgap() {
  if (airgapResponse.value && (await copyText(airgapResponse.value))) {
    airgapCopied.value = true;
    setTimeout(() => (airgapCopied.value = false), 1500);
  }
}
</script>

<template>
  <section class="mx-auto max-w-4xl px-4 py-14 sm:px-6">
    <div class="border-b border-zinc-900/15 pb-6">
      <p class="font-mono text-xs font-bold uppercase tracking-widest text-amber-700">
        Free Developer Utilities
      </p>
      <h1 class="mt-1.5 text-3xl font-bold tracking-tight text-zinc-950">
        Perkakas Lisensi Gratis untuk Developer
      </h1>
      <p class="mt-2 text-sm text-zinc-600">
        Inspeksi &amp; verifikasi tanda tangan Ed25519 lease, buat draft EULA komersial, dan uji
        pertukaran token aktivasi air-gapped.
      </p>
    </div>

    <div class="mt-6 flex flex-wrap gap-2 border-b border-zinc-900/15 pb-4">
      <button
        @click="activeTab = 'lease'"
        :class="activeTab === 'lease' ? 'brutal-btn-amber' : 'brutal-btn-secondary'"
      >
        Ed25519 Lease Inspector
      </button>
      <button
        @click="activeTab = 'eula'"
        :class="activeTab === 'eula' ? 'brutal-btn-amber' : 'brutal-btn-secondary'"
      >
        EULA Generator
      </button>
      <button
        @click="activeTab = 'airgap'"
        :class="activeTab === 'airgap' ? 'brutal-btn-amber' : 'brutal-btn-secondary'"
      >
        Air-Gapped Challenge Tester
      </button>
    </div>

    <div v-if="activeTab === 'lease'" class="brutal-card mt-6 space-y-4 p-6">
      <div>
        <label for="tool-payload" class="mb-1 block text-xs font-semibold text-zinc-800">
          payload_b64 (SignedLicenseLease)
        </label>
        <textarea
          id="tool-payload"
          v-model="payloadB64"
          rows="3"
          placeholder="Tempel payload_b64 dari SignedLicenseLease (format JSON)..."
          class="brutal-input font-mono text-xs"
        ></textarea>
      </div>
      <div class="grid gap-3 sm:grid-cols-2">
        <div>
          <label for="tool-sig" class="mb-1 block text-xs font-semibold text-zinc-800">
            signature_b64 (Opsional untuk verifikasi)
          </label>
          <input
            id="tool-sig"
            v-model="signatureB64"
            placeholder="Tempel signature_b64..."
            class="brutal-input font-mono text-xs"
          />
        </div>
        <div>
          <label for="tool-pub" class="mb-1 block text-xs font-semibold text-zinc-800">
            publicKeyB64 (Ed25519 32-byte)
          </label>
          <input
            id="tool-pub"
            v-model="publicKeyB64"
            placeholder="Tempel publicKeyB64..."
            class="brutal-input font-mono text-xs"
          />
        </div>
      </div>
      <button type="button" @click="verifyEd25519Lease" class="brutal-btn">
        Verifikasi Signature Ed25519
      </button>
      <div
        v-if="verifyMessage"
        class="border-2 p-3 text-xs font-semibold"
        :class="
          verifyResult === 'valid'
            ? 'border-zinc-950 bg-emerald-100 text-emerald-950'
            : 'border-rose-600 bg-rose-50 text-rose-800'
        "
      >
        {{ verifyMessage }}
      </div>
      <pre
        v-if="decodedLease"
        class="overflow-x-auto border-2 border-zinc-950 bg-zinc-950 p-4 font-mono text-xs text-emerald-300"
        >{{ decodedLease }}</pre>
    </div>

    <div v-else-if="activeTab === 'eula'" class="brutal-card mt-6 space-y-4 p-6">
      <div class="grid gap-4 sm:grid-cols-3">
        <div>
          <label for="eula-company" class="mb-1 block text-xs font-semibold text-zinc-800">
            Nama Perusahaan
          </label>
          <input id="eula-company" v-model="companyName" class="brutal-input text-sm" />
        </div>
        <div>
          <label for="eula-product" class="mb-1 block text-xs font-semibold text-zinc-800">
            Nama Produk
          </label>
          <input id="eula-product" v-model="productName" class="brutal-input text-sm" />
        </div>
        <div>
          <label for="eula-seats" class="mb-1 block text-xs font-semibold text-zinc-800">
            Maks Perangkat
          </label>
          <input
            id="eula-seats"
            v-model.number="maxSeats"
            type="number"
            min="1"
            class="brutal-input text-sm"
          />
        </div>
      </div>
      <textarea
        :value="generatedEula"
        readonly
        rows="7"
        class="brutal-input bg-zinc-50 font-mono text-xs"
      ></textarea>
      <button type="button" @click="copyEula" class="brutal-btn-secondary">
        {{ eulaCopied ? "Draft EULA Disalin!" : "Salin Draft EULA" }}
      </button>
    </div>

    <div v-else class="brutal-card mt-6 space-y-4 p-6">
      <div>
        <label for="airgap-req" class="mb-1 block text-xs font-semibold text-zinc-800">
          Token Challenge (TAUT-REQ-...)
        </label>
        <textarea
          id="airgap-req"
          v-model="challengeToken"
          rows="3"
          placeholder="Tempel token TAUT-REQ-... dari mesin air-gapped"
          class="brutal-input font-mono text-xs"
        ></textarea>
      </div>
      <button type="button" @click="testAirgapExchange" :disabled="airgapBusy" class="brutal-btn">
        {{ airgapBusy ? "Memproses..." : "Tukar Menjadi Response Token" }}
      </button>
      <p v-if="airgapError" class="border border-rose-600 bg-rose-50 p-2.5 text-xs text-rose-700">
        {{ airgapError }}
      </p>
      <div v-if="airgapResponse" class="space-y-2">
        <textarea
          :value="airgapResponse"
          readonly
          rows="4"
          class="w-full border-2 border-zinc-950 bg-zinc-950 p-3 font-mono text-xs text-amber-300"
        ></textarea>
        <button type="button" @click="copyAirgap" class="brutal-btn-secondary">
          {{ airgapCopied ? "Token Disalin!" : "Salin Response Token" }}
        </button>
      </div>
    </div>
  </section>
</template>
