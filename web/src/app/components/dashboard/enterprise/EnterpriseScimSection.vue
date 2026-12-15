<script setup lang="ts">
import { ref } from "vue";
import { apiJson, copyText, extractApiError } from "../../../lib/api";
import AppButton from "../../common/AppButton.vue";
import { useI18n } from "../../../composables/useI18n";

const { t } = useI18n();

defineProps<{
  scimTokens: any[];
  scimUsers: any[];
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  reload: [];
}>();

const scimTokenLabel = ref("");
const newScimTokenPlain = ref("");
const scimUserEmail = ref("");
const scimUserName = ref("");
const scimBusy = ref(false);

async function createScimToken() {
  if (!scimTokenLabel.value.trim()) return;
  scimBusy.value = true;
  newScimTokenPlain.value = "";
  try {
    const res = await apiJson<any>("/v1/enterprise/scim/tokens", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ label: scimTokenLabel.value.trim() }),
    });
    newScimTokenPlain.value = res.token || "";
    scimTokenLabel.value = "";
    emit("toast", t("enterpriseSub.scim.tokenCreatedToast"));
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("enterpriseSub.scim.tokenCreateError")), "error");
  } finally {
    scimBusy.value = false;
  }
}

async function deleteScimToken(id: string) {
  try {
    await apiJson(`/v1/enterprise/scim/tokens/${encodeURIComponent(id)}`, { method: "DELETE" });
    emit("toast", t("enterpriseSub.scim.tokenRevokedToast"));
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("enterpriseSub.scim.tokenRevokeError")), "error");
  }
}

async function createScimUser() {
  if (!scimUserEmail.value.trim()) return;
  scimBusy.value = true;
  try {
    await apiJson("/v1/enterprise/scim/v2/Users", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        userName: scimUserEmail.value.trim(),
        displayName: scimUserName.value.trim() || undefined,
      }),
    });
    scimUserEmail.value = "";
    scimUserName.value = "";
    emit("toast", t("enterpriseSub.scim.userAddedToast"));
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("enterpriseSub.scim.userAddError")), "error");
  } finally {
    scimBusy.value = false;
  }
}

async function deleteScimUser(id: string) {
  try {
    await apiJson(`/v1/enterprise/scim/v2/Users/${encodeURIComponent(id)}`, { method: "DELETE" });
    emit("toast", t("enterpriseSub.scim.userDeletedToast"));
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("enterpriseSub.scim.userDeleteError")), "error");
  }
}

async function copyStr(val: string, label: string) {
  if (await copyText(val)) emit("toast", label);
}
</script>

<template>
  <div class="min-w-0 space-y-4 border-2 border-slate-950 bg-surface p-4 wa-cta-offset lg:p-6">
    <div class="flex items-center justify-between">
      <h3 class="text-sm font-bold text-slate-950">{{ t("enterpriseSub.scim.title") }}</h3>
    </div>
    <form @submit.prevent="createScimToken" class="flex gap-2">
      <input
        v-model="scimTokenLabel"
        required
        :placeholder="t('enterpriseSub.scim.tokenPlaceholder')"
        class="min-h-[44px] min-w-0 flex-1 rounded-none border-2 border-slate-950 bg-surface px-3 text-sm"
      />
      <AppButton type="submit" class="shrink-0" :loading="scimBusy">{{
        t("enterpriseSub.scim.createBtn")
      }}</AppButton>
    </form>
    <div
      v-if="newScimTokenPlain"
      class="rounded-none border-2 border-slate-950 bg-amber-50 p-3 font-mono text-xs"
    >
      <div class="font-bold">{{ t("enterpriseSub.scim.tokenOnce") }}</div>
      <div class="mt-1 flex items-center justify-between gap-2">
        <span class="min-w-0 truncate font-semibold">{{ newScimTokenPlain }}</span>
        <AppButton
          variant="secondary"
          size="sm"
          class="shrink-0"
          @click="copyStr(newScimTokenPlain, t('enterpriseSub.scim.tokenCopied'))"
        >
          {{ t("enterpriseSub.scim.copy") }}
        </AppButton>
      </div>
    </div>
    <ul
      v-if="scimTokens.length"
      class="divide-y divide-slate-200 border-y-2 border-slate-950 text-xs"
    >
      <li
        v-for="tok in scimTokens"
        :key="tok.id"
        class="flex items-center justify-between gap-2 py-2.5"
      >
        <span class="min-w-0 truncate font-semibold">{{ tok.label }}</span>
        <AppButton variant="ghost" size="sm" class="shrink-0" @click="deleteScimToken(tok.id)">
          <span class="text-rose-700">{{ t("enterpriseSub.scim.revoke") }}</span>
        </AppButton>
      </li>
    </ul>
    <form
      @submit.prevent="createScimUser"
      class="flex flex-wrap gap-2 border-t border-slate-200 pt-3"
    >
      <input
        v-model="scimUserEmail"
        type="email"
        required
        :placeholder="t('enterpriseSub.scim.userEmailPlaceholder')"
        class="min-h-[44px] min-w-[160px] flex-1 rounded-none border-2 border-slate-950 bg-surface px-3 text-sm"
      />
      <input
        v-model="scimUserName"
        :placeholder="t('enterpriseSub.scim.userNamePlaceholder')"
        class="min-h-[44px] min-w-0 flex-1 rounded-none border-2 border-slate-950 bg-surface px-3 text-sm sm:w-36 sm:flex-none"
      />
      <AppButton type="submit" variant="secondary" :loading="scimBusy">{{
        t("enterpriseSub.scim.addUserBtn")
      }}</AppButton>
    </form>
    <ul
      v-if="scimUsers.length"
      class="divide-y divide-slate-200 border-y-2 border-slate-950 text-xs"
    >
      <li v-for="u in scimUsers" :key="u.id" class="flex items-center justify-between gap-2 py-2.5">
        <div class="min-w-0 truncate">
          <span class="font-semibold">{{ u.displayName }}</span>
          <span class="ml-2 font-mono text-slate-600">{{ u.userName }}</span>
        </div>
        <AppButton variant="ghost" size="sm" class="shrink-0" @click="deleteScimUser(u.id)">
          <span class="text-rose-700">{{ t("enterpriseSub.scim.delete") }}</span>
        </AppButton>
      </li>
    </ul>
  </div>
</template>
