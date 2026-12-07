<script setup lang="ts">
import { ref } from "vue";
import { apiJson, copyText, extractApiError } from "../../lib/api";

const props = defineProps<{
  appId: string;
  publicKey: string;
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  keyRotated: [newPublicKey: string];
}>();

const confirmRotate = ref(false);
const rotating = ref(false);

const challengeToken = ref("");
const exchanging = ref(false);
const responseToken = ref("");
const exchangeError = ref("");

async function copyPubKey() {
  if (!props.publicKey) return;
  if (await copyText(props.publicKey)) {
    emit("toast", "Ed25519 Public Key disalin");
  }
}

async function rotateKey() {
  rotating.value = true;
  try {
    const res = await apiJson<any>(`/v1/products/${encodeURIComponent(props.appId)}/rotate-key`, {
      method: "POST",
    });
    confirmRotate.value = false;
    emit("keyRotated", res.publicKeyB64);
    emit("toast", `Signing key dirotasi ke v${res.keyVersion}`);
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal merotasi signing key"), "error");
  } finally {
    rotating.value = false;
  }
}

async function runAirgapExchange() {
  if (!challengeToken.value.trim()) {
    exchangeError.value = "Tempel token TAUT-REQ-... dari mesin pelanggan terlebih dahulu.";
    return;
  }
  exchanging.value = true;
  exchangeError.value = "";
  responseToken.value = "";
  try {
    const data = await apiJson<any>("/v1/licenses/airgap/exchange", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ challengeToken: challengeToken.value.trim() }),
    });
    responseToken.value = data.responseToken || "";
    emit("toast", "Response token air-gap diterbitkan");
  } catch (e: any) {
    exchangeError.value = extractApiError(e?.message, "Gagal memproses challenge air-gap");
    emit("toast", exchangeError.value, "error");
  } finally {
    exchanging.value = false;
  }
}

async function copyResponseToken() {
  if (responseToken.value && (await copyText(responseToken.value))) {
    emit("toast", "Token TAUT-RES-... disalin");
  }
}
</script>

<template>
  <div class="grid gap-8 lg:grid-cols-2">
    <!-- Ed25519 Public Key & Rotation -->
    <section class="brutal-card space-y-4 p-5">
      <div class="border-b border-zinc-900/15 pb-3">
        <h2 class="text-sm font-bold text-zinc-950">Ed25519 Product Signing Key</h2>
        <p class="mt-0.5 text-xs text-zinc-600">
          Kunci publik ini ditanamkan ke aplikasi/SDK Anda untuk memverifikasi lisensi secara
          offline tanpa internet.
        </p>
      </div>

      <div class="space-y-1.5">
        <span class="font-mono text-[11px] font-bold uppercase tracking-wider text-zinc-500">
          Public Key (Base64)
        </span>
        <div
          class="flex items-center justify-between gap-2 border-2 border-zinc-950 bg-zinc-50 p-3"
        >
          <code class="truncate font-mono text-xs font-semibold text-zinc-950">
            {{ publicKey || "Memuat kunci..." }}
          </code>
          <button
            type="button"
            @click="copyPubKey"
            class="brutal-btn-secondary min-h-[34px] shrink-0 px-2.5 py-1"
          >
            Salin
          </button>
        </div>
      </div>

      <div class="border-t border-zinc-900/15 pt-4 text-xs">
        <p class="font-semibold text-zinc-900">Rotasi Kunci Ed25519</p>
        <p class="mt-0.5 text-zinc-600">
          Membuat versi kunci baru. Lisensi lama perlu aktivasi ulang agar mendapat lease dengan
          kunci baru.
        </p>
        <div v-if="confirmRotate" class="mt-3 flex items-center gap-2">
          <button
            type="button"
            :disabled="rotating"
            @click="rotateKey"
            class="min-h-[38px] border-2 border-zinc-950 bg-amber-300 px-3 font-bold text-zinc-950 shadow-[2px_2px_0_#09090b]"
          >
            {{ rotating ? "Merotasi..." : "Konfirmasi Rotasi Key" }}
          </button>
          <button
            type="button"
            @click="confirmRotate = false"
            class="brutal-btn-secondary min-h-[38px]"
          >
            Batal
          </button>
        </div>
        <button
          v-else
          type="button"
          @click="confirmRotate = true"
          class="brutal-btn-secondary mt-3"
        >
          Rotasi Signing Key
        </button>
      </div>
    </section>

    <!-- Air-Gapped Challenge-Response Exchange -->
    <section class="brutal-card space-y-4 p-5">
      <div class="border-b border-zinc-900/15 pb-3">
        <h2 class="text-sm font-bold text-zinc-950">Air-Gapped Activation Exchange</h2>
        <p class="mt-0.5 text-xs text-zinc-600">
          Tukarkan token challenge <code class="font-mono">TAUT-REQ-...</code> dari perangkat
          offline pelanggan menjadi <code class="font-mono">TAUT-RES-...</code>.
        </p>
      </div>

      <form @submit.prevent="runAirgapExchange" class="space-y-3">
        <textarea
          v-model="challengeToken"
          rows="3"
          placeholder="Tempel token TAUT-REQ-... dari mesin air-gapped"
          class="brutal-input font-mono text-xs"
        ></textarea>
        <button type="submit" :disabled="exchanging" class="brutal-btn">
          {{ exchanging ? "Memproses..." : "Terbitkan Response Token" }}
        </button>
      </form>

      <div
        v-if="exchangeError"
        class="border-2 border-rose-600 bg-rose-50 p-3 text-xs font-medium text-rose-800"
      >
        {{ exchangeError }}
      </div>

      <div v-if="responseToken" class="space-y-2">
        <textarea
          :value="responseToken"
          readonly
          rows="4"
          class="w-full border-2 border-zinc-950 bg-zinc-950 p-3 font-mono text-xs text-amber-300"
        ></textarea>
        <button type="button" @click="copyResponseToken" class="brutal-btn-secondary">
          Salin Response Token
        </button>
      </div>
    </section>
  </div>
</template>
