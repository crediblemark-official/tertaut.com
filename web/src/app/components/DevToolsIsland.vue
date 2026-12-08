<script setup lang="ts">
import { useDevTools } from "../composables/useDevTools";
import AppButton from "./common/AppButton.vue";
import AppInput from "./common/AppInput.vue";

const {
  activeTab,
  payloadB64,
  signatureB64,
  publicKeyB64,
  verifyResult,
  verifyMessage,
  decodedLease,
  verifyEd25519Lease,
  companyName,
  productName,
  maxSeats,
  eulaCopied,
  generatedEula,
  copyEula,
  challengeToken,
  airgapResponse,
  airgapError,
  airgapBusy,
  airgapCopied,
  testAirgapExchange,
  copyAirgap,
} = useDevTools();
</script>

<template>
  <section class="w-full px-0 sm:px-6 lg:px-8">
    <div class="wa-rail border-b border-slate-200 bg-surface">
      <div class="border-b border-slate-200 px-4 py-8 sm:px-6 sm:py-10">
        <p class="font-mono text-xs font-bold uppercase tracking-widest text-amber-700">
          Free Developer Utilities
        </p>
        <h1 class="mt-1.5 text-2xl font-extrabold tracking-tight text-slate-950 sm:text-3xl">
          Perkakas Lisensi Gratis untuk Developer
        </h1>
        <p class="mt-2 text-sm text-slate-600">
          Inspeksi &amp; verifikasi tanda tangan Ed25519 lease, buat draft EULA komersial, dan uji
          pertukaran token aktivasi air-gapped.
        </p>
      </div>

      <!-- Horizontal snap tabs on mobile -->
      <div
        class="flex snap-x snap-mandatory gap-2 overflow-x-auto border-b border-slate-200 bg-slate-50 px-4 py-3 sm:px-6"
      >
        <AppButton
          :variant="activeTab === 'lease' ? 'accent' : 'secondary'"
          size="sm"
          class="shrink-0 snap-start"
          @click="activeTab = 'lease'"
        >
          Ed25519 Lease Inspector
        </AppButton>
        <AppButton
          :variant="activeTab === 'eula' ? 'accent' : 'secondary'"
          size="sm"
          class="shrink-0 snap-start"
          @click="activeTab = 'eula'"
        >
          EULA Generator
        </AppButton>
        <AppButton
          :variant="activeTab === 'airgap' ? 'accent' : 'secondary'"
          size="sm"
          class="shrink-0 snap-start"
          @click="activeTab = 'airgap'"
        >
          Air-Gapped Challenge Tester
        </AppButton>
      </div>

      <div v-if="activeTab === 'lease'" class="space-y-4 px-4 py-6 sm:px-6">
        <div class="space-y-1.5">
          <label for="tool-payload" class="block text-xs font-semibold text-slate-700">
            payload_b64 (SignedLicenseLease)
          </label>
          <textarea
            id="tool-payload"
            v-model="payloadB64"
            rows="3"
            placeholder="Tempel payload_b64 dari SignedLicenseLease (format JSON)..."
            class="w-full rounded-lg border border-slate-300 bg-surface p-3 font-mono text-xs text-slate-950 placeholder:text-slate-400 focus:border-amber-600 focus:outline-none focus-visible:outline-2 focus-visible:outline-amber-600"
          ></textarea>
        </div>
        <div class="grid gap-3 sm:grid-cols-2">
          <AppInput
            id="tool-sig"
            v-model="signatureB64"
            label="signature_b64 (Opsional)"
            placeholder="Tempel signature_b64..."
            mono
          />
          <AppInput
            id="tool-pub"
            v-model="publicKeyB64"
            label="publicKeyB64 (Ed25519 32-byte)"
            placeholder="Tempel publicKeyB64..."
            mono
          />
        </div>
        <AppButton @click="verifyEd25519Lease"> Verifikasi </AppButton>
        <div
          v-if="verifyMessage"
          role="status"
          class="rounded-lg border p-3 text-xs font-semibold"
          :class="
            verifyResult === 'valid'
              ? 'border-emerald-200 bg-emerald-50 text-emerald-800'
              : 'border-rose-200 bg-rose-50 text-rose-700'
          "
        >
          {{ verifyMessage }}
        </div>
        <pre
          v-if="decodedLease"
          class="overflow-x-auto rounded-lg border border-slate-800 bg-slate-950 p-4 font-mono text-xs text-emerald-300"
          >{{ decodedLease }}</pre>
      </div>

      <div v-else-if="activeTab === 'eula'" class="space-y-4 px-4 py-6 sm:px-6">
        <div class="grid gap-4 sm:grid-cols-3">
          <AppInput id="eula-company" v-model="companyName" label="Nama Perusahaan" />
          <AppInput id="eula-product" v-model="productName" label="Nama Produk" />
          <AppInput id="eula-seats" v-model="maxSeats" type="number" label="Maks Perangkat" />
        </div>
        <textarea
          :value="generatedEula"
          readonly
          rows="7"
          class="w-full rounded-lg border border-slate-200 bg-slate-50 p-3 font-mono text-xs text-slate-900"
        ></textarea>
        <AppButton variant="secondary" @click="copyEula">
          {{ eulaCopied ? "Disalin!" : "Salin" }}
        </AppButton>
      </div>

      <div v-else class="space-y-4 px-4 py-6 sm:px-6">
        <div class="space-y-1.5">
          <label for="airgap-req" class="block text-xs font-semibold text-slate-700">
            Token Challenge (TAUT-REQ-...)
          </label>
          <textarea
            id="airgap-req"
            v-model="challengeToken"
            rows="3"
            placeholder="Tempel token TAUT-REQ-... dari mesin air-gapped"
            class="w-full rounded-lg border border-slate-300 bg-surface p-3 font-mono text-xs text-slate-950 placeholder:text-slate-400 focus:border-amber-600 focus:outline-none focus-visible:outline-2 focus-visible:outline-amber-600"
          ></textarea>
        </div>
        <AppButton :loading="airgapBusy" @click="testAirgapExchange"> Tukar Token </AppButton>
        <p
          v-if="airgapError"
          role="alert"
          class="rounded-lg border border-rose-200 bg-rose-50 p-3 text-xs text-rose-700"
        >
          {{ airgapError }}
        </p>
        <div v-if="airgapResponse" class="space-y-2">
          <textarea
            :value="airgapResponse"
            readonly
            rows="4"
            class="w-full rounded-lg border border-slate-800 bg-slate-950 p-3 font-mono text-xs text-amber-300"
          ></textarea>
          <AppButton variant="secondary" @click="copyAirgap">
            {{ airgapCopied ? "Disalin!" : "Salin" }}
          </AppButton>
        </div>
      </div>
    </div>
  </section>
</template>
