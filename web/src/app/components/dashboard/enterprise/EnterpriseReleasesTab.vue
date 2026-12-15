<script setup lang="ts">
import { computed, ref } from "vue";
import { apiJson, copyText, extractApiError } from "../../../lib/api";
import AppIcon from "../../AppIcon.vue";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";
import AppSelect from "../../common/AppSelect.vue";
import BottomSheet from "../../common/BottomSheet.vue";
import { useI18n } from "../../../composables/useI18n";

const { t } = useI18n();

const showModal = ref(false);

const props = defineProps<{
  appId: string;
  releases: any[];
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  reload: [];
}>();

const relVersion = ref("");
const relPlatform = ref("windows");
const relUrl = ref("");
const relSha = ref("");
const relMaint = ref(true);
const relBusy = ref(false);

const releaseCheckUrl = computed(() => {
  const origin = typeof window !== "undefined" ? window.location.origin : "";
  return `${origin}/v1/releases/${encodeURIComponent(props.appId)}/check?platform=${encodeURIComponent(relPlatform.value)}&currentVersion=1.0.0&licenseKey=<LICENSE_KEY>`;
});

async function copyStr(val: string, msg: string) {
  if (await copyText(val)) emit("toast", msg);
}

async function createRelease() {
  relBusy.value = true;
  try {
    await apiJson("/v1/releases", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: props.appId,
        version: relVersion.value.trim(),
        platform: relPlatform.value,
        artifactUrl: relUrl.value.trim(),
        sha256: relSha.value.trim() || undefined,
        requiresActiveMaintenance: relMaint.value,
      }),
    });
    relVersion.value = "";
    relUrl.value = "";
    relSha.value = "";
    emit("toast", t("enterpriseSub.releases.publishedToast"));
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("enterpriseSub.releases.createError")), "error");
  } finally {
    relBusy.value = false;
  }
}

async function deleteRelease(id: string) {
  try {
    await apiJson(`/v1/releases/${encodeURIComponent(id)}`, { method: "DELETE" });
    emit("toast", t("enterpriseSub.releases.deletedToast"));
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("enterpriseSub.releases.deleteError")), "error");
  }
}
</script>

<template>
  <div class="bg-surface">
    <div
      class="flex flex-nowrap items-center justify-between gap-2 overflow-x-auto whitespace-nowrap border-b border-slate-950 bg-slate-50 px-4 py-2 lg:px-5"
    >
      <div class="flex shrink-0 items-center gap-2.5">
        <h3 class="font-mono text-xs font-extrabold uppercase text-slate-950">
          {{ t("enterpriseSub.releases.listTitle", { n: releases.length }) }}
        </h3>
      </div>
      <div class="flex shrink-0 items-center gap-2">
        <AppButton
          variant="secondary"
          size="sm"
          @click="copyStr(releaseCheckUrl, t('enterpriseSub.releases.urlCopied'))"
        >
          {{ t("enterpriseSub.releases.copyUrl") }}
        </AppButton>
        <AppButton size="sm" variant="accent" @click="showModal = true">
          {{ t("enterpriseSub.releases.publishBtn") }}
        </AppButton>
      </div>
    </div>

    <div class="space-y-4 p-4 lg:p-6">
      <div
        class="rounded-none border-2 border-slate-950 bg-slate-50 px-3 py-2 font-mono text-[11px] text-slate-800"
      >
        <span class="font-bold text-slate-950">GET</span>
        <span class="ml-1.5 break-all">{{ releaseCheckUrl }}</span>
      </div>

      <div
        v-if="releases.length === 0"
        class="rounded-none border border-[1.5px] border-dashed border-slate-950 bg-slate-50 p-6 text-center text-xs text-slate-600"
      >
        {{ t("enterpriseSub.releases.empty") }}
      </div>

      <ul v-else class="divide-y divide-slate-200 border-2 border-slate-950 text-xs wa-cta-offset">
        <li
          v-for="r in releases"
          :key="r.id"
          class="flex flex-wrap items-center justify-between gap-3 px-4 py-3"
        >
          <div class="min-w-0 space-y-1">
            <div class="flex flex-wrap items-center gap-2">
              <span class="font-mono font-bold text-slate-950">v{{ r.version }}</span>
              <AppBadge>{{ r.platform }}</AppBadge>
              <AppBadge :tone="r.requiresActiveMaintenance ? 'warning' : 'neutral'">{{
                r.requiresActiveMaintenance
                  ? t("enterpriseSub.releases.gatedBadge")
                  : t("enterpriseSub.releases.publicBadge")
              }}</AppBadge>
            </div>
            <div class="truncate font-mono text-[11px] text-slate-600">{{ r.artifactUrl }}</div>
          </div>
          <AppButton variant="ghost" size="sm" @click="deleteRelease(r.id)">
            <span class="text-rose-700">{{ t("enterpriseSub.releases.delete") }}</span>
          </AppButton>
        </li>
      </ul>
    </div>

    <BottomSheet
      :open="showModal"
      :title="t('enterpriseSub.releases.modalTitle')"
      maxWidth="lg"
      @close="showModal = false"
    >
      <form
        @submit.prevent="createRelease().then(() => (showModal = false))"
        class="space-y-4 p-5 text-sm"
      >
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <AppInput
            id="rel-version"
            v-model="relVersion"
            :label="t('enterpriseSub.releases.versionLabel')"
            placeholder="1.2.0"
            mono
            required
          />
          <AppSelect
            id="rel-platform"
            v-model="relPlatform"
            :label="t('enterpriseSub.releases.platformLabel')"
          >
            <option value="windows">windows</option>
            <option value="macos">macos</option>
            <option value="linux">linux</option>
          </AppSelect>
        </div>
        <AppInput
          id="rel-url"
          v-model="relUrl"
          type="url"
          :label="t('enterpriseSub.releases.urlLabel')"
          placeholder="https://cdn.example.com/app-1.2.0.zip"
          mono
          required
        />
        <AppInput
          id="rel-sha"
          v-model="relSha"
          :label="t('enterpriseSub.releases.shaLabel')"
          :placeholder="t('enterpriseSub.releases.shaPlaceholder')"
          mono
        />
        <label
          class="flex min-h-[44px] cursor-pointer items-center gap-2.5 rounded-none border-2 border-slate-950 bg-slate-50 px-3 text-xs font-bold text-slate-950"
        >
          <input type="checkbox" v-model="relMaint" class="h-4 w-4 accent-amber-600" />
          <span>{{ t("enterpriseSub.releases.maintLabel") }}</span>
        </label>
        <div class="flex justify-end gap-2 pt-2">
          <AppButton variant="secondary" @click="showModal = false">{{
            t("enterpriseSub.releases.cancel")
          }}</AppButton>
          <AppButton type="submit" :loading="relBusy">{{
            t("enterpriseSub.releases.submit")
          }}</AppButton>
        </div>
      </form>
    </BottomSheet>
  </div>
</template>
