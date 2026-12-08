<script setup lang="ts">
import { computed, ref } from "vue";
import { apiJson, copyText, extractApiError } from "../../../lib/api";
import AppIcon from "../../AppIcon.vue";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";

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
  <div class="grid grid-cols-1 gap-6 bg-slate-100/60 p-4 lg:grid-cols-12 lg:p-6">
    <form
      @submit.prevent="createRelease"
      class="space-y-4 border-2 border-slate-950 bg-surface p-5 wa-cta-offset lg:col-span-5"
    >
      <div class="flex items-center justify-between gap-2">
        <div>
          <h3 class="flex items-center gap-2 text-sm font-bold text-slate-950">
            <AppIcon name="zap" :size="15" />
            <span>Publikasi Rilis Baru</span>
          </h3>
          <p class="mt-0.5 text-xs text-slate-600">
            Distribusi installer &amp; auto-updater terlindungi lisensi.
          </p>
        </div>
        <AppBadge tone="warning">BETA</AppBadge>
      </div>

      <div class="grid grid-cols-2 gap-3">
        <AppInput
          id="rel-version"
          v-model="relVersion"
          label="Versi (SemVer)"
          placeholder="1.2.0"
          mono
          required
        />
        <div class="space-y-1.5">
          <label for="rel-platform" class="block text-xs font-semibold text-slate-700"
            >Platform</label
          >
          <select
            id="rel-platform"
            v-model="relPlatform"
            class="min-h-[44px] w-full rounded-none border border-[1.5px] border-slate-950 bg-surface px-3 text-sm text-slate-950 focus:border-amber-600 focus:outline-none"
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

      <AppButton type="submit" block :loading="relBusy">Terbitkan</AppButton>
    </form>

    <div class="space-y-4 border-2 border-slate-950 bg-surface p-5 wa-cta-offset lg:col-span-7">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h3 class="text-sm font-bold text-slate-950">Daftar Rilis ({{ releases.length }})</h3>
          <p class="text-xs text-slate-600">
            Cek update otomatis dari aplikasi melalui endpoint updater.
          </p>
        </div>
        <AppButton
          variant="secondary"
          size="sm"
          @click="copyStr(releaseCheckUrl, 'Endpoint updater disalin')"
        >
          Salin URL
        </AppButton>
      </div>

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

      <ul v-else class="divide-y divide-slate-200 border-y-2 border-slate-950 text-xs">
        <li
          v-for="r in releases"
          :key="r.id"
          class="flex flex-wrap items-center justify-between gap-3 py-3"
        >
          <div class="min-w-0 space-y-1">
            <div class="flex flex-wrap items-center gap-2">
              <span class="font-mono font-bold text-slate-950">v{{ r.version }}</span>
              <AppBadge>{{ r.platform }}</AppBadge>
              <AppBadge :tone="r.requiresActiveMaintenance ? 'warning' : 'neutral'">
                {{ r.requiresActiveMaintenance ? "LICENSE GATED" : "PUBLIK" }}
              </AppBadge>
            </div>
            <div class="truncate font-mono text-[11px] text-slate-600">{{ r.artifactUrl }}</div>
          </div>
          <AppButton variant="ghost" size="sm" @click="deleteRelease(r.id)">
            <span class="text-rose-700">Hapus</span>
          </AppButton>
        </li>
      </ul>
    </div>
  </div>
</template>
