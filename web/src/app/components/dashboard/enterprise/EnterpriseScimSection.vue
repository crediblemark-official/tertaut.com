<script setup lang="ts">
import { ref } from "vue";
import { apiJson, copyText, extractApiError } from "../../../lib/api";
import AppButton from "../../common/AppButton.vue";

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
    emit("toast", "SCIM Bearer token diterbitkan");
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal membuat SCIM token"), "error");
  } finally {
    scimBusy.value = false;
  }
}

async function deleteScimToken(id: string) {
  try {
    await apiJson(`/v1/enterprise/scim/tokens/${encodeURIComponent(id)}`, { method: "DELETE" });
    emit("toast", "SCIM token dicabut");
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal mencabut token"), "error");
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
    emit("toast", "SCIM user ditambahkan");
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menambah SCIM user"), "error");
  } finally {
    scimBusy.value = false;
  }
}

async function deleteScimUser(id: string) {
  try {
    await apiJson(`/v1/enterprise/scim/v2/Users/${encodeURIComponent(id)}`, { method: "DELETE" });
    emit("toast", "SCIM user dihapus");
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menghapus SCIM user"), "error");
  }
}

async function copyStr(val: string, label: string) {
  if (await copyText(val)) emit("toast", label);
}
</script>

<template>
  <div class="min-w-0 space-y-4 border-2 border-slate-950 bg-surface p-4 wa-cta-offset lg:p-6">
    <div class="flex items-center justify-between">
      <h3 class="text-sm font-bold text-slate-950">SCIM v2 Directory &amp; Tokens</h3>
    </div>
    <form @submit.prevent="createScimToken" class="flex gap-2">
      <input
        v-model="scimTokenLabel"
        required
        placeholder="Label token (mis. Okta Prod)"
        class="min-h-[44px] min-w-0 flex-1 rounded-none border-2 border-slate-950 bg-surface px-3 text-sm"
      />
      <AppButton type="submit" class="shrink-0" :loading="scimBusy">Buat</AppButton>
    </form>
    <div
      v-if="newScimTokenPlain"
      class="rounded-none border-2 border-slate-950 bg-amber-50 p-3 font-mono text-xs"
    >
      <div class="font-bold">SCIM Bearer Token (tampil sekali):</div>
      <div class="mt-1 flex items-center justify-between gap-2">
        <span class="min-w-0 truncate font-semibold">{{ newScimTokenPlain }}</span>
        <AppButton
          variant="secondary"
          size="sm"
          class="shrink-0"
          @click="copyStr(newScimTokenPlain, 'SCIM token disalin')"
        >
          Salin
        </AppButton>
      </div>
    </div>
    <ul
      v-if="scimTokens.length"
      class="divide-y divide-slate-200 border-y-2 border-slate-950 text-xs"
    >
      <li
        v-for="t in scimTokens"
        :key="t.id"
        class="flex items-center justify-between gap-2 py-2.5"
      >
        <span class="min-w-0 truncate font-semibold">{{ t.label }}</span>
        <AppButton variant="ghost" size="sm" class="shrink-0" @click="deleteScimToken(t.id)">
          <span class="text-rose-700">Cabut</span>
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
        placeholder="user@company.com"
        class="min-h-[44px] min-w-[160px] flex-1 rounded-none border-2 border-slate-950 bg-surface px-3 text-sm"
      />
      <input
        v-model="scimUserName"
        placeholder="Nama"
        class="min-h-[44px] min-w-0 flex-1 rounded-none border-2 border-slate-950 bg-surface px-3 text-sm sm:w-36 sm:flex-none"
      />
      <AppButton type="submit" variant="secondary" :loading="scimBusy">+ User</AppButton>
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
          <span class="text-rose-700">Hapus</span>
        </AppButton>
      </li>
    </ul>
  </div>
</template>
