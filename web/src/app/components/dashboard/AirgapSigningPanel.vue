<script setup lang="ts">
import { ref } from "vue";
import { useI18n } from "../../composables/useI18n";
import { apiJson, copyText, extractApiError } from "../../lib/api";
import AppIcon from "../AppIcon.vue";
import AppBadge from "../common/AppBadge.vue";
import AppButton from "../common/AppButton.vue";

const props = defineProps<{
  appId: string;
  publicKey: string;
}>();

const { t } = useI18n();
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
  if (props.publicKey && (await copyText(props.publicKey))) {
    emit("toast", t("airgap.pubKeyCopied"));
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
    emit("toast", t("airgap.rotated", { version: res.keyVersion }));
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("airgap.rotateFail")), "error");
  } finally {
    rotating.value = false;
  }
}

async function runAirgapExchange() {
  if (!challengeToken.value.trim()) {
    exchangeError.value = t("airgap.challengeRequired");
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
    emit("toast", t("airgap.exchanged"));
  } catch (e: any) {
    exchangeError.value = extractApiError(e?.message, t("airgap.exchangeFail"));
    emit("toast", exchangeError.value, "error");
  } finally {
    exchanging.value = false;
  }
}

async function copyResponseToken() {
  if (responseToken.value && (await copyText(responseToken.value))) {
    emit("toast", t("airgap.resCopied"));
  }
}
</script>

<template>
  <div class="grid grid-cols-1 gap-6 bg-slate-100/60 p-4 lg:grid-cols-12 lg:p-6">
    <!-- Left: Ed25519 Key & Rotation -->
    <section class="space-y-5 border-2 border-slate-950 bg-surface p-5 wa-cta-offset lg:col-span-5">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <h2 class="flex items-center gap-2 text-sm font-bold text-slate-950">
          <AppIcon name="key" :size="15" />
          <span>{{ t("airgap.keyTitle") }}</span>
        </h2>
        <AppBadge tone="success">ED25519 · OFFLINE</AppBadge>
      </div>

      <div class="space-y-2">
        <div class="flex items-center justify-between">
          <span class="font-mono text-[11px] font-bold uppercase tracking-wider text-slate-600">
            Public Key (Base64)
          </span>
          <AppButton variant="ghost" size="sm" @click="copyPubKey">
            <AppIcon name="copy" :size="13" />
            <span>{{ t("airgap.copy") }}</span>
          </AppButton>
        </div>
        <div class="rounded-none border-2 border-slate-950 bg-slate-50 p-3">
          <code
            class="block break-all font-mono text-xs font-semibold leading-relaxed text-slate-900"
          >
            {{ publicKey || t("airgap.loadingPubKey") }}
          </code>
        </div>
      </div>

      <div class="space-y-3 border-t-2 border-slate-950 pt-4 text-xs">
        <div>
          <p class="font-bold text-slate-950">{{ t("airgap.rotateTitle") }}</p>
          <p class="mt-0.5 text-slate-600">
            {{ t("airgap.rotateDesc") }}
          </p>
        </div>

        <div
          v-if="confirmRotate"
          class="space-y-2.5 rounded-none border border-amber-200 bg-amber-50 p-3"
        >
          <p class="font-semibold text-slate-950">
            {{ t("airgap.rotateConfirmPrefix") }} <code class="font-mono">{{ appId }}</code
            >?
          </p>
          <div class="flex flex-wrap items-center gap-2">
            <AppButton variant="accent" size="sm" :loading="rotating" @click="rotateKey">
              {{ t("airgap.confirmBtn") }}
            </AppButton>
            <AppButton variant="secondary" size="sm" @click="confirmRotate = false">
              {{ t("airgap.cancelBtn") }}
            </AppButton>
          </div>
        </div>
        <AppButton v-else variant="secondary" block @click="confirmRotate = true">
          {{ t("airgap.rotateBtn") }}
        </AppButton>
      </div>
    </section>

    <!-- Right: Air-Gapped Challenge-Response -->
    <section class="space-y-4 border-2 border-slate-950 bg-surface p-5 wa-cta-offset lg:col-span-7">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <h2 class="flex items-center gap-2 text-sm font-bold text-slate-950">
          <AppIcon name="shield" :size="15" />
          <span>{{ t("airgap.exchangeTitle") }}</span>
        </h2>
        <AppBadge tone="warning">TAUT-REQ &rarr; TAUT-RES</AppBadge>
      </div>

      <form @submit.prevent="runAirgapExchange" class="space-y-3">
        <div class="space-y-1.5">
          <label for="airgap-challenge" class="block text-xs font-semibold text-slate-700">
            {{ t("airgap.challengeLabel") }}
          </label>
          <textarea
            id="airgap-challenge"
            v-model="challengeToken"
            rows="4"
            placeholder="TAUT-REQ-eyJhcHBJZCI6..."
            class="w-full rounded-none border border-[1.5px] border-slate-950 bg-surface p-3 font-mono text-xs leading-relaxed text-slate-950 focus:border-amber-600 focus:outline-none"
          ></textarea>
        </div>
        <div class="flex flex-wrap items-center justify-between gap-2">
          <span class="text-xs text-slate-600">
            Endpoint: <code class="font-mono">/v1/licenses/airgap/exchange</code>
          </span>
          <AppButton type="submit" :loading="exchanging">{{ t("airgap.issueBtn") }}</AppButton>
        </div>
      </form>

      <div
        v-if="exchangeError"
        role="alert"
        class="rounded-none border border-rose-200 bg-rose-50 p-3 text-xs font-medium text-rose-700"
      >
        {{ exchangeError }}
      </div>

      <div
        v-if="responseToken"
        class="overflow-hidden rounded-none border border-2 border-slate-950 bg-slate-950"
      >
        <div class="flex items-center justify-between border-b border-slate-800 px-3.5 py-2">
          <span class="font-mono text-[11px] font-bold text-emerald-300">
            {{ t("airgap.resTokenTitle") }}
          </span>
          <AppButton variant="accent" size="sm" @click="copyResponseToken">{{
            t("airgap.copy")
          }}</AppButton>
        </div>
        <textarea
          :value="responseToken"
          readonly
          rows="4"
          class="w-full resize-none bg-slate-950 p-3.5 font-mono text-xs leading-relaxed text-amber-300 focus:outline-none focus-visible:outline-2 focus-visible:outline-amber-400"
        ></textarea>
      </div>

      <div
        v-else
        class="rounded-none border border-[1.5px] border-dashed border-slate-950 bg-slate-50 p-4 text-xs text-slate-600"
      >
        <p class="font-semibold text-slate-900">{{ t("airgap.howTitle") }}</p>
        <ol class="mt-1.5 list-inside list-decimal space-y-1">
          <li>{{ t("airgap.step1") }}</li>
          <li>{{ t("airgap.step2") }}</li>
          <li>{{ t("airgap.step3") }}</li>
        </ol>
      </div>
    </section>
  </div>
</template>
