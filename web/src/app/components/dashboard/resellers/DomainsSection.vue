<script setup lang="ts">
import { ref } from "vue";
import { apiJson, copyText, extractApiError } from "../../../lib/api";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import { useI18n } from "../../../composables/useI18n";

const { t } = useI18n();

const props = defineProps<{
  appId: string;
  domains: any[];
}>();

const emit = defineEmits<{
  refresh: [];
  toast: [msg: string, variant?: "success" | "error"];
}>();

const domName = ref("");
const domStatus = ref("");
const registeringDomain = ref(false);
const verifyingDomainId = ref<string | null>(null);
const deletingDomainId = ref<string | null>(null);

async function registerDomain() {
  registeringDomain.value = true;
  domStatus.value = t("resellerSub.domains.registering");
  try {
    const data = await apiJson<any>("/v1/domains", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ appId: props.appId, domain: domName.value.trim() }),
    });
    domStatus.value = `CNAME -> ${data.cnameTarget} | TXT: ${data.txtRecord}`;
    domName.value = "";
    emit("toast", t("resellerSub.domains.registeredToast"));
    emit("refresh");
  } catch (e: any) {
    const msg = extractApiError(e?.message, t("resellerSub.domains.registerError"));
    domStatus.value = msg;
    emit("toast", msg, "error");
  } finally {
    registeringDomain.value = false;
  }
}

async function verifyDomain(domainId: string) {
  verifyingDomainId.value = domainId;
  domStatus.value = t("resellerSub.domains.verifying");
  try {
    const data = await apiJson<any>(`/v1/domains/${encodeURIComponent(domainId)}/verify`, {
      method: "POST",
    });
    const cname =
      data.cnameOk === false
        ? t("resellerSub.domains.cnameHint", { target: data.cnameTarget })
        : "";
    domStatus.value = data.verified
      ? `${t("resellerSub.domains.verifiedMsg", { domain: data.domain })}${cname}`
      : t("resellerSub.domains.txtMissing", { target: data.cnameTarget });
    emit("toast", domStatus.value, data.verified ? "success" : "error");
    emit("refresh");
  } catch (e: any) {
    const msg = extractApiError(e?.message, t("resellerSub.domains.verifyError"));
    domStatus.value = msg;
    emit("toast", msg, "error");
  } finally {
    verifyingDomainId.value = null;
  }
}

async function deleteDomain(domainId: string) {
  deletingDomainId.value = domainId;
  try {
    await apiJson(`/v1/domains/${encodeURIComponent(domainId)}`, { method: "DELETE" });
    emit("toast", t("resellerSub.domains.deletedToast"));
    emit("refresh");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("resellerSub.domains.deleteError")), "error");
  } finally {
    deletingDomainId.value = null;
  }
}

async function copyTxt(txt: string) {
  if (await copyText(txt)) emit("toast", t("resellerSub.domains.txtCopied"));
}
</script>

<template>
  <section class="space-y-4 bg-surface px-4 py-6 lg:px-6">
    <div>
      <h2 class="text-sm font-bold text-slate-950">
        {{ t("resellerSub.domains.title", { n: domains.length }) }}
      </h2>
      <p class="mt-0.5 text-xs text-slate-600">
        {{ t("resellerSub.domains.subtitle") }}
      </p>
    </div>

    <form @submit.prevent="registerDomain" class="max-w-2xl space-y-2.5">
      <div class="flex flex-wrap gap-2">
        <input
          v-model="domName"
          required
          :aria-label="t('resellerSub.domains.inputLabel')"
          :placeholder="t('resellerSub.domains.inputPlaceholder')"
          class="min-h-[44px] flex-1 rounded-none border border-[1.5px] border-slate-950 bg-surface px-3.5 font-mono text-sm text-slate-950 focus:border-amber-600 focus:outline-none"
        />
        <AppButton type="submit" :loading="registeringDomain">{{
          t("resellerSub.domains.registerBtn")
        }}</AppButton>
      </div>
      <p
        v-if="domStatus"
        role="status"
        class="break-all rounded-none border border-amber-200 bg-amber-50 px-3 py-2 font-mono text-xs text-amber-900"
      >
        {{ domStatus }}
      </p>
    </form>

    <div
      v-if="domains.length === 0"
      class="max-w-2xl rounded-none border border-[1.5px] border-dashed border-slate-950 bg-slate-50 p-6 text-center text-xs text-slate-600"
    >
      {{ t("resellerSub.domains.empty") }}
    </div>

    <ul v-else class="max-w-3xl divide-y divide-slate-200 border-y-2 border-slate-950">
      <li v-for="d in domains" :key="d.id" class="space-y-2 py-3.5 text-xs">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <span class="font-mono font-semibold text-slate-950">{{ d.domain }}</span>
          <div class="flex items-center gap-2">
            <AppBadge :tone="d.verified ? 'success' : 'warning'">
              {{
                d.verified
                  ? t("resellerSub.domains.verifiedBadge")
                  : t("resellerSub.domains.pendingBadge")
              }}
            </AppBadge>
            <AppButton
              v-if="!d.verified"
              variant="secondary"
              size="sm"
              :loading="verifyingDomainId === d.id"
              @click="verifyDomain(d.id)"
            >
              {{ t("resellerSub.domains.checkDns") }}
            </AppButton>
            <AppButton
              variant="ghost"
              size="sm"
              :disabled="deletingDomainId === d.id"
              @click="deleteDomain(d.id)"
            >
              <span class="text-rose-700">{{ t("resellerSub.domains.delete") }}</span>
            </AppButton>
          </div>
        </div>
        <div
          v-if="!d.verified && d.verificationToken"
          class="space-y-1.5 rounded-none bg-slate-50 px-3 py-2 font-mono text-[11px] text-slate-700"
        >
          <div v-if="d.cnameTarget" class="flex items-center justify-between gap-2">
            <span class="truncate">CNAME {{ d.domain }} &rarr; {{ d.cnameTarget }}</span>
            <AppButton variant="secondary" size="sm" @click="copyTxt(d.cnameTarget)">
              {{ t("resellerSub.domains.copy") }}
            </AppButton>
          </div>
          <div class="flex items-center justify-between gap-2">
            <span class="truncate">TXT (_tertaut / @): {{ d.verificationToken }}</span>
            <AppButton variant="secondary" size="sm" @click="copyTxt(d.verificationToken)">
              {{ t("resellerSub.domains.copy") }}
            </AppButton>
          </div>
        </div>
      </li>
    </ul>
  </section>
</template>
