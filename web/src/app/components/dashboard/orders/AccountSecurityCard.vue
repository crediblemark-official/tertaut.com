<script setup lang="ts">
import { onMounted, ref } from "vue";
import { useI18n } from "../../../composables/useI18n";
import { apiJson, extractApiError } from "../../../lib/api";
import { authClient } from "../../../lib/auth";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";

const { t } = useI18n();
const currentPassword = ref("");
const newPassword = ref("");
const changingPw = ref(false);
const pwFeedback = ref<{ msg: string; err?: boolean } | null>(null);

const sessions = ref<any[]>([]);
const revokingId = ref<string | null>(null);

async function loadSessions() {
  try {
    const res = await apiJson<{ sessions: any[] }>("/v1/account/sessions");
    sessions.value = res.sessions || [];
  } catch {
    // ignore
  }
}

async function changePassword() {
  if (!currentPassword.value || newPassword.value.length < 8) {
    pwFeedback.value = { msg: t("account.pwMinErr"), err: true };
    return;
  }
  changingPw.value = true;
  pwFeedback.value = null;
  try {
    const res = await (authClient as any).changePassword({
      currentPassword: currentPassword.value,
      newPassword: newPassword.value,
      revokeOtherSessions: false,
    });
    if (res?.error) {
      pwFeedback.value = { msg: res.error.message || t("account.pwFail"), err: true };
      return;
    }
    currentPassword.value = "";
    newPassword.value = "";
    pwFeedback.value = { msg: t("account.pwSaved") };
  } catch (e: any) {
    pwFeedback.value = { msg: extractApiError(e?.message, t("account.pwFail")), err: true };
  } finally {
    changingPw.value = false;
  }
}

async function revokeSession(id: string) {
  revokingId.value = id;
  try {
    await apiJson(`/v1/account/sessions/${encodeURIComponent(id)}`, { method: "DELETE" });
    await loadSessions();
  } finally {
    revokingId.value = null;
  }
}

onMounted(loadSessions);
</script>

<template>
  <div class="space-y-5 border-2 border-slate-950 bg-surface p-4 text-xs wa-cta-offset lg:p-6">
    <div class="border-b-2 border-slate-950 pb-3">
      <h3 class="font-mono text-xs font-extrabold uppercase tracking-wider text-slate-950">
        {{ t("account.secTitle") }}
      </h3>
      <p class="mt-0.5 text-slate-600">
        {{ t("account.secSub") }}
      </p>
    </div>

    <form @submit.prevent="changePassword" class="grid grid-cols-1 items-end gap-3 sm:grid-cols-3">
      <AppInput
        id="sec-cur-pw"
        v-model="currentPassword"
        type="password"
        :label="t('account.curPw')"
        required
      />
      <AppInput
        id="sec-new-pw"
        v-model="newPassword"
        type="password"
        :label="t('account.newPw')"
        required
      />
      <AppButton type="submit" variant="secondary" :loading="changingPw">{{
        t("account.changePw")
      }}</AppButton>
    </form>
    <div
      v-if="pwFeedback"
      :class="pwFeedback.err ? 'text-rose-700' : 'text-emerald-700'"
      class="font-mono text-[11px] font-bold"
    >
      {{ pwFeedback.msg }}
    </div>

    <div class="divide-y divide-slate-200 border-2 border-slate-950">
      <div
        class="bg-slate-50 px-4 py-2 font-mono text-[11px] font-extrabold uppercase text-slate-700"
      >
        {{ t("account.activeSessions", { count: sessions.length }) }}
      </div>
      <div v-if="sessions.length === 0" class="px-4 py-3 text-slate-500">
        {{ t("account.noSessions") }}
      </div>
      <div
        v-for="s in sessions"
        :key="s.id"
        class="flex flex-wrap items-center justify-between gap-2 px-4 py-2.5"
      >
        <div class="min-w-0">
          <div class="truncate font-mono font-bold text-slate-950">
            {{ s.ipAddress || "127.0.0.1" }} · {{ s.userAgent || "Browser Session" }}
          </div>
          <div class="font-mono text-[11px] text-slate-500">
            {{ t("account.activeSince", { date: new Date(s.createdAt).toLocaleString() }) }}
          </div>
        </div>
        <div class="flex items-center gap-2">
          <AppBadge v-if="s.isCurrent" tone="success">{{ t("account.currentSession") }}</AppBadge>
          <button
            v-else
            type="button"
            :disabled="revokingId === s.id"
            @click="revokeSession(s.id)"
            class="border border-slate-950 bg-rose-50 px-2 py-1 text-[11px] font-bold text-rose-800 hover:bg-rose-100"
          >
            {{ t("account.revokeSession") }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
