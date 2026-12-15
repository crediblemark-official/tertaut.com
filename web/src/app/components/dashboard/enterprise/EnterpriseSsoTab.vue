<script setup lang="ts">
import { ref, watch } from "vue";
import { apiJson, extractApiError } from "../../../lib/api";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import EnterpriseScimSection from "./EnterpriseScimSection.vue";
import { useI18n } from "../../../composables/useI18n";

const { t } = useI18n();

const props = defineProps<{
  samlInfo: any;
  scimTokens: any[];
  scimUsers: any[];
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  reload: [];
}>();

const idpEntityId = ref(props.samlInfo?.config?.idpEntityId || "");
const idpSsoUrl = ref(props.samlInfo?.config?.idpSsoUrl || "");
const idpCert = ref(props.samlInfo?.config?.idpCertificatePem || "");
const allowedDomainsText = ref((props.samlInfo?.config?.allowedDomains || []).join(", "));
const samlEnabled = ref(Boolean(props.samlInfo?.config?.enabled));
const samlBusy = ref(false);

watch(
  () => props.samlInfo,
  (sm) => {
    if (sm?.config) {
      idpEntityId.value = sm.config.idpEntityId || "";
      idpSsoUrl.value = sm.config.idpSsoUrl || "";
      idpCert.value = sm.config.idpCertificatePem || "";
      allowedDomainsText.value = (sm.config.allowedDomains || []).join(", ");
      samlEnabled.value = Boolean(sm.config.enabled);
    }
  }
);

async function saveSamlConfig() {
  samlBusy.value = true;
  try {
    const allowedDomains = allowedDomainsText.value
      .split(",")
      .map((s: string) => s.trim().replace(/^@/, "").toLowerCase())
      .filter(Boolean);
    await apiJson("/v1/enterprise/saml/config", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        idpEntityId: idpEntityId.value.trim(),
        idpSsoUrl: idpSsoUrl.value.trim(),
        idpCertificatePem: idpCert.value.trim(),
        allowedDomains,
        enabled: samlEnabled.value,
      }),
    });
    emit("toast", t("enterpriseSub.sso.savedToast"));
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("enterpriseSub.sso.saveError")), "error");
  } finally {
    samlBusy.value = false;
  }
}
</script>

<template>
  <div class="grid grid-cols-1 gap-6 bg-slate-100/60 p-4 lg:grid-cols-2 lg:p-6">
    <form
      @submit.prevent="saveSamlConfig"
      class="min-w-0 space-y-3.5 border-2 border-slate-950 bg-surface p-4 wa-cta-offset lg:p-6"
    >
      <div class="flex flex-wrap items-center justify-between gap-2">
        <h3 class="text-sm font-bold text-slate-950">{{ t("enterpriseSub.sso.title") }}</h3>
        <AppBadge :tone="samlInfo?.status === 'ACTIVE' ? 'success' : 'neutral'">{{
          samlInfo?.status || "DRAFT"
        }}</AppBadge>
      </div>
      <div
        class="space-y-1 break-all rounded-none border-2 border-slate-950 bg-slate-50 p-3 font-mono text-[11px] text-slate-800"
      >
        <div>SP Entity ID: {{ samlInfo?.spEntityId }}</div>
        <div>ACS URL: {{ samlInfo?.acsUrl }}</div>
        <a
          href="/v1/enterprise/saml/metadata"
          target="_blank"
          class="inline-block font-bold underline"
          >{{ t("enterpriseSub.sso.downloadMeta") }}</a
        >
      </div>
      <input
        v-model="idpEntityId"
        :placeholder="t('enterpriseSub.sso.entityPlaceholder')"
        class="min-h-[44px] w-full rounded-none border border-[1.5px] border-slate-950 bg-surface px-3 font-mono text-xs"
      />
      <input
        v-model="idpSsoUrl"
        type="url"
        :placeholder="t('enterpriseSub.sso.ssoUrlPlaceholder')"
        class="min-h-[44px] w-full rounded-none border border-[1.5px] border-slate-950 bg-surface px-3 font-mono text-xs"
      />
      <input
        v-model="allowedDomainsText"
        :placeholder="t('enterpriseSub.sso.domainsPlaceholder')"
        class="min-h-[44px] w-full rounded-none border border-[1.5px] border-slate-950 bg-surface px-3 font-mono text-xs"
      />
      <textarea
        v-model="idpCert"
        rows="3"
        placeholder="-----BEGIN CERTIFICATE-----"
        class="w-full rounded-none border border-[1.5px] border-slate-950 bg-surface p-3 font-mono text-xs"
      ></textarea>
      <label class="flex min-h-[44px] items-center gap-2 text-xs text-slate-700">
        <input type="checkbox" v-model="samlEnabled" class="h-4 w-4 accent-amber-600" />
        <span>{{ t("enterpriseSub.sso.enableLabel") }}</span>
      </label>
      <AppButton type="submit" :loading="samlBusy">{{ t("enterpriseSub.sso.saveBtn") }}</AppButton>
    </form>

    <EnterpriseScimSection
      :scimTokens="scimTokens"
      :scimUsers="scimUsers"
      @toast="(m, v) => emit('toast', m, v)"
      @reload="emit('reload')"
    />
  </div>
</template>
