<script setup lang="ts">
import { ref, watch } from "vue";
import { apiJson, copyText, extractApiError } from "../../../lib/api";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";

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

const scimTokenLabel = ref("");
const newScimTokenPlain = ref("");
const scimUserEmail = ref("");
const scimUserName = ref("");
const scimBusy = ref(false);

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
    emit("toast", "Konfigurasi SAML IdP tersimpan");
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menyimpan SAML"), "error");
  } finally {
    samlBusy.value = false;
  }
}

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
  <div class="grid grid-cols-1 gap-6 bg-slate-100/60 p-4 lg:grid-cols-2 lg:p-6">
    <form
      @submit.prevent="saveSamlConfig"
      class="min-w-0 space-y-3.5 border-2 border-slate-950 bg-surface p-4 wa-cta-offset lg:p-6"
    >
      <div class="flex flex-wrap items-center justify-between gap-2">
        <h3 class="text-sm font-bold text-slate-950">SAML 2.0 Identity Provider</h3>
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
          >Unduh SP Metadata XML</a
        >
      </div>
      <input
        v-model="idpEntityId"
        placeholder="IdP Entity ID"
        class="min-h-[44px] w-full rounded-none border border-[1.5px] border-slate-950 bg-surface px-3 font-mono text-xs"
      />
      <input
        v-model="idpSsoUrl"
        type="url"
        placeholder="IdP SSO URL (https://...)"
        class="min-h-[44px] w-full rounded-none border border-[1.5px] border-slate-950 bg-surface px-3 font-mono text-xs"
      />
      <input
        v-model="allowedDomainsText"
        placeholder="Domain email kantor (mis. perusahaan.com, studio.id)"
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
        <span>Aktifkan konfigurasi SAML IdP</span>
      </label>
      <AppButton type="submit" :loading="samlBusy">Simpan SAML</AppButton>
    </form>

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
            >Salin</AppButton
          >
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
          <AppButton variant="ghost" size="sm" class="shrink-0" @click="deleteScimToken(t.id)"
            ><span class="text-rose-700">Cabut</span></AppButton
          >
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
        <li
          v-for="u in scimUsers"
          :key="u.id"
          class="flex items-center justify-between gap-2 py-2.5"
        >
          <div class="min-w-0 truncate">
            <span class="font-semibold">{{ u.displayName }}</span>
            <span class="ml-2 font-mono text-slate-600">{{ u.userName }}</span>
          </div>
          <AppButton variant="ghost" size="sm" class="shrink-0" @click="deleteScimUser(u.id)"
            ><span class="text-rose-700">Hapus</span></AppButton
          >
        </li>
      </ul>
    </div>
  </div>
</template>
