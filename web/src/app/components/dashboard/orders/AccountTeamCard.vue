<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useI18n } from "../../../composables/useI18n";
import { apiJson, copyText, extractApiError } from "../../../lib/api";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";
import AppSelect from "../../common/AppSelect.vue";

const { t } = useI18n();
const members = ref<any[]>([]);
const myRole = ref<string>("owner");
const canManageTeam = computed(() => myRole.value === "owner" || myRole.value === "admin");
const inviteEmail = ref("");
const inviteRole = ref("developer");
const inviting = ref(false);
const removingId = ref<string | null>(null);
const sandboxInviteUrl = ref("");
const feedback = ref<{ msg: string; err?: boolean } | null>(null);

async function loadTeam() {
  try {
    const res = await apiJson<{ myRole?: string; members: any[] }>("/v1/account/team");
    if (res.myRole) myRole.value = res.myRole;
    members.value = res.members || [];
  } catch {
    // ignore initial load error
  }
}

async function inviteMember() {
  if (!inviteEmail.value.trim()) return;
  inviting.value = true;
  feedback.value = null;
  sandboxInviteUrl.value = "";
  try {
    const res = await apiJson<{ emailSent?: boolean; inviteToken?: string }>("/v1/account/team", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ email: inviteEmail.value.trim(), role: inviteRole.value }),
    });
    inviteEmail.value = "";
    if (res.inviteToken) {
      sandboxInviteUrl.value = `${window.location.origin}/dashboard?team_invite=${encodeURIComponent(res.inviteToken)}`;
    }
    feedback.value = {
      msg: res.emailSent ? t("account.inviteSent") : t("account.inviteCreated"),
    };
    await loadTeam();
  } catch (e: any) {
    feedback.value = { msg: extractApiError(e?.message, t("account.inviteFail")), err: true };
  } finally {
    inviting.value = false;
  }
}

async function removeMember(id: string) {
  removingId.value = id;
  try {
    await apiJson(`/v1/account/team/${encodeURIComponent(id)}`, { method: "DELETE" });
    await loadTeam();
  } catch (e: any) {
    feedback.value = { msg: extractApiError(e?.message, t("account.removeFail")), err: true };
  } finally {
    removingId.value = null;
  }
}

onMounted(loadTeam);
</script>

<template>
  <div class="space-y-4 border-2 border-slate-950 bg-surface p-4 text-xs wa-cta-offset lg:p-6">
    <div class="flex flex-wrap items-center justify-between gap-2 border-b-2 border-slate-950 pb-3">
      <div>
        <h3 class="font-mono text-xs font-extrabold uppercase tracking-wider text-slate-950">
          {{ t("account.teamTitle") }}
        </h3>
        <p class="mt-0.5 text-slate-600">
          {{ t("account.teamSub") }}
        </p>
      </div>
      <AppBadge tone="info">{{ t("account.yourRole", { role: myRole.toUpperCase() }) }}</AppBadge>
    </div>

    <div
      v-if="!canManageTeam"
      class="border border-amber-400 bg-amber-50 px-3 py-2 text-[11px] font-medium text-amber-900"
    >
      {{ t("account.teamOwnerOnly") }}
    </div>

    <form
      v-else
      @submit.prevent="inviteMember"
      class="grid grid-cols-1 items-end gap-3 sm:grid-cols-4"
    >
      <div class="sm:col-span-2">
        <AppInput
          id="team-email"
          v-model="inviteEmail"
          type="email"
          :label="t('account.collabEmail')"
          placeholder="dev@studio.id"
          required
        />
      </div>
      <AppSelect id="team-role" v-model="inviteRole" :label="t('account.roleLabel')">
        <option value="developer">{{ t("account.roleDev") }}</option>
        <option value="finance">{{ t("account.roleFinance") }}</option>
        <option value="admin">{{ t("account.roleAdmin") }}</option>
      </AppSelect>
      <AppButton type="submit" variant="primary" :loading="inviting">{{
        t("account.inviteBtn")
      }}</AppButton>
    </form>

    <div
      v-if="feedback"
      :class="feedback.err ? 'text-rose-700' : 'text-emerald-700'"
      class="font-mono text-[11px] font-bold"
    >
      {{ feedback.msg }}
    </div>

    <div
      v-if="sandboxInviteUrl"
      class="flex flex-wrap items-center justify-between gap-2 border border-slate-950 bg-slate-50 px-3 py-2"
    >
      <span class="truncate font-mono text-[11px] text-slate-800">{{ sandboxInviteUrl }}</span>
      <button
        type="button"
        @click="copyText(sandboxInviteUrl)"
        class="border border-slate-950 bg-white px-2 py-1 font-mono text-[10px] font-bold uppercase"
      >
        {{ t("account.copyInviteLink") }}
      </button>
    </div>

    <div class="divide-y divide-slate-200 border-2 border-slate-950">
      <div v-if="members.length === 0" class="px-4 py-4 text-slate-500">
        {{ t("account.teamEmpty") }}
      </div>
      <div
        v-for="m in members"
        :key="m.id"
        class="flex flex-wrap items-center justify-between gap-2 px-4 py-3"
      >
        <div>
          <span class="font-mono font-bold text-slate-950">{{ m.email }}</span>
          <span class="ml-2 font-mono text-[11px] uppercase text-slate-500">{{ m.role }}</span>
        </div>
        <div class="flex items-center gap-2">
          <AppBadge tone="info">{{ m.status }}</AppBadge>
          <button
            v-if="canManageTeam"
            type="button"
            :disabled="removingId === m.id"
            @click="removeMember(m.id)"
            class="border border-slate-950 bg-rose-50 px-2 py-1 text-[11px] font-bold text-rose-800 hover:bg-rose-100"
          >
            {{ t("account.removeBtn") }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
