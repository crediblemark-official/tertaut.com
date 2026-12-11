<script setup lang="ts">
import { computed, ref } from "vue";
import { apiJson, copyText, extractApiError } from "../../../lib/api";
import AppIcon from "../../AppIcon.vue";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";
import BottomSheet from "../../common/BottomSheet.vue";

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
    emit("toast", "Rilis baru dipublikasikan");
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal membuat rilis"), "error");
  } finally {
    relBusy.value = false;
  }
}

async function deleteRelease(id: string) {
  try {
    await apiJson(`/v1/releases/${encodeURIComponent(id)}`, { method: "DELETE" });
    emit("toast", "Rilis dihapus");
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menghapus rilis"), "error");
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
          Daftar Rilis ({{ releases.length }})
        </h3>
      </div>
      <div class="flex shrink-0 items-center gap-2">
        <AppButton
          variant="secondary"
          size="sm"
          @click="copyStr(releaseCheckUrl, 'Endpoint updater disalin')"
          >Salin URL</AppButton
        >
        <AppButton size="sm" variant="accent" @click="showModal = true"
          >+ Publikasi Rilis</AppButton
        >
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
        Belum ada rilis diterbitkan.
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
                r.requiresActiveMaintenance ? "LICENSE GATED" : "PUBLIK"
              }}</AppBadge>
            </div>
            <div class="truncate font-mono text-[11px] text-slate-600">{{ r.artifactUrl }}</div>
          </div>
          <AppButton variant="ghost" size="sm" @click="deleteRelease(r.id)"
            ><span class="text-rose-700">Hapus</span></AppButton
          >
        </li>
      </ul>
    </div>

    <BottomSheet
      :open="showModal"
      title="Publikasi Rilis Baru"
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
            label="Versi (SemVer)"
            placeholder="1.2.0"
            mono
            required
          />
          <div class="space-y-1.5">
            <label
              for="rel-platform"
              class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
              >Platform</label
            >
            <select
              id="rel-platform"
              v-model="relPlatform"
              class="h-[44px] w-full rounded-none border-2 border-slate-950 bg-surface px-3 text-xs font-medium text-slate-950"
            >
              <option value="windows">windows</option>
              <option value="macos">macos</option>
              <option value="linux">linux</option>
            </select>
          </div>
        </div>
        <AppInput
          id="rel-url"
          v-model="relUrl"
          type="url"
          label="URL Installer / Artifact"
          placeholder="https://cdn.example.com/app-1.2.0.zip"
          mono
          required
        />
        <AppInput
          id="rel-sha"
          v-model="relSha"
          label="SHA-256 Checksum (Opsional)"
          placeholder="sha256 hex digest"
          mono
        />
        <label
          class="flex min-h-[44px] cursor-pointer items-center gap-2.5 rounded-none border-2 border-slate-950 bg-slate-50 px-3 text-xs font-bold text-slate-950"
        >
          <input type="checkbox" v-model="relMaint" class="h-4 w-4 accent-amber-600" />
          <span>Wajib lisensi / masa maintenance aktif</span>
        </label>
        <div class="flex justify-end gap-2 pt-2">
          <AppButton variant="secondary" @click="showModal = false">Batal</AppButton>
          <AppButton type="submit" :loading="relBusy">Terbitkan</AppButton>
        </div>
      </form>
    </BottomSheet>
  </div>
</template>
