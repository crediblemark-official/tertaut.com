<script setup lang="ts">
import { computed, ref } from "vue";
import { apiJson, copyText, extractApiError, getApiBaseOrigin } from "../../../lib/api";
import AppIcon from "../../AppIcon.vue";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";
import BottomSheet from "../../common/BottomSheet.vue";

const showModal = ref(false);

const props = defineProps<{
  appId: string;
  upstreams: any[];
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  refresh: [];
}>();

const proxyEco = ref("npm");
const proxyUrl = ref("");
const proxyToken = ref("");
const proxyFeature = ref("");
const savingProxy = ref(false);
const deletingProxyId = ref<string | null>(null);

const appUpstreams = computed(() => (props.upstreams || []).filter((u) => u.appId === props.appId));

const proxyCommandPreview = computed(() => {
  const origin = getApiBaseOrigin();
  const base = `${origin}/proxy/${proxyEco.value}/${props.appId}`;
  switch (proxyEco.value) {
    case "cargo":
      return `[registries.tertaut]\nindex = "sparse+${base}/"\n# Header: Authorization: Bearer TT-XXXX-YYYY-ZZZZ`;
    case "composer":
      return `composer config repositories.tertaut composer ${base}\ncomposer config bearer.tertaut TT-XXXX-YYYY-ZZZZ`;
    case "docker":
      return `docker login ${origin.replace(/^https?:\/\//, "")} -u license -p TT-XXXX-YYYY-ZZZZ\ndocker pull ${origin.replace(/^https?:\/\//, "")}/proxy/docker/${props.appId}/app:latest`;
    case "github":
      return `curl -H "Authorization: Bearer TT-XXXX-YYYY-ZZZZ" ${base}/releases/latest`;
    default:
      return `npm install @${props.appId}/pkg --registry=${base} --//${origin.replace(/^https?:\/\//, "")}/proxy/npm/${props.appId}/:_authToken=TT-XXXX-YYYY-ZZZZ`;
  }
});

async function copyCmd() {
  if (await copyText(proxyCommandPreview.value)) emit("toast", "Command proxy disalin");
}

async function saveProxyUpstream() {
  savingProxy.value = true;
  try {
    const data = await apiJson<any>("/v1/proxy-upstreams", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: props.appId,
        ecosystem: proxyEco.value,
        upstreamUrl: proxyUrl.value,
        upstreamToken: proxyToken.value || undefined,
        requiredFeature: proxyFeature.value || undefined,
      }),
    });
    proxyUrl.value = "";
    proxyToken.value = "";
    emit("toast", `Proxy ${data.ecosystem} tersimpan`);
    emit("refresh");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menyimpan proxy"), "error");
  } finally {
    savingProxy.value = false;
  }
}

async function deleteUpstream(id: string) {
  deletingProxyId.value = id;
  try {
    await apiJson(`/v1/proxy-upstreams/${encodeURIComponent(id)}`, { method: "DELETE" });
    emit("toast", "Upstream proxy dihapus");
    emit("refresh");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menghapus upstream"), "error");
  } finally {
    deletingProxyId.value = null;
  }
}
</script>

<template>
  <div class="bg-surface">
    <div
      class="flex flex-nowrap items-center justify-between gap-2 overflow-x-auto whitespace-nowrap border-b border-slate-950 bg-slate-50 px-4 py-2 lg:px-5"
    >
      <div class="flex min-w-0 items-center gap-2.5">
        <h2 class="truncate font-mono text-xs font-extrabold uppercase text-slate-950">
          Package Registry Proxy ({{ appUpstreams.length }})
        </h2>
        <AppBadge tone="success" class="hidden shrink-0 sm:inline-flex">LICENSE-GATED</AppBadge>
      </div>
      <AppButton size="sm" variant="accent" class="shrink-0" @click="showModal = true"
        >+ Tambah Upstream</AppButton
      >
    </div>

    <div class="divide-y-2 divide-slate-950">
      <section class="space-y-3 p-4 lg:p-6">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h3 class="text-sm font-bold text-slate-950">Panduan Konfigurasi Klien</h3>
            <p class="text-xs text-slate-600">
              Pembeli memakai kunci lisensi pada header
              <code class="font-mono">Authorization: Bearer</code>.
            </p>
          </div>
          <AppButton variant="secondary" size="sm" @click="copyCmd">Salin</AppButton>
        </div>
        <div class="overflow-hidden rounded-none border-2 border-slate-950 bg-slate-950">
          <div class="border-b border-slate-800 px-4 py-1.5 font-mono text-[11px] text-slate-400">
            {{ proxyEco }} · /proxy/{{ proxyEco }}/{{ appId }}
          </div>
          <pre class="overflow-x-auto p-4 font-mono text-xs leading-relaxed text-emerald-400">{{
            proxyCommandPreview
          }}</pre>
        </div>
      </section>

      <section class="space-y-3 p-4 lg:p-6">
        <h3 class="text-sm font-bold text-slate-950">
          Upstream Terdaftar ({{ appUpstreams.length }})
        </h3>
        <div
          v-if="appUpstreams.length === 0"
          class="rounded-none border border-[1.5px] border-dashed border-slate-950 bg-slate-50 p-6 text-center text-xs text-slate-600"
        >
          Belum ada upstream proxy terdaftar.
        </div>
        <ul
          v-else
          class="divide-y divide-slate-200 border-2 border-slate-950 text-xs wa-cta-offset"
        >
          <li
            v-for="u in appUpstreams"
            :key="u.id"
            class="flex flex-wrap items-center justify-between gap-3 px-4 py-3"
          >
            <div class="min-w-0 space-y-1">
              <div class="flex items-center gap-2">
                <AppBadge tone="warning">{{ u.ecosystem }}</AppBadge>
                <AppBadge v-if="u.requiredFeature">{{ u.requiredFeature }}</AppBadge>
              </div>
              <p class="truncate font-mono text-xs text-slate-600">{{ u.upstreamUrl }}</p>
            </div>
            <AppButton
              variant="ghost"
              size="sm"
              :disabled="deletingProxyId === u.id"
              @click="deleteUpstream(u.id)"
              ><span class="text-rose-700">Hapus</span></AppButton
            >
          </li>
        </ul>
      </section>
    </div>

    <BottomSheet
      :open="showModal"
      title="Tambah Package Registry Proxy"
      maxWidth="lg"
      @close="showModal = false"
    >
      <form
        @submit.prevent="saveProxyUpstream().then(() => (showModal = false))"
        class="space-y-4 p-5 text-sm"
      >
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <div class="space-y-1.5">
            <label
              for="proxy-eco"
              class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
              >Ekosistem</label
            >
            <select
              id="proxy-eco"
              v-model="proxyEco"
              class="h-[44px] w-full rounded-none border-2 border-slate-950 bg-surface px-3 text-xs font-medium text-slate-950"
            >
              <option value="npm">npm</option>
              <option value="cargo">Cargo</option>
              <option value="composer">Composer</option>
              <option value="docker">Docker OCI</option>
              <option value="github">GitHub Private Repo</option>
            </select>
          </div>
          <AppInput
            id="proxy-feat"
            v-model="proxyFeature"
            label="Feature Flag"
            placeholder="pro_sdk"
          />
        </div>
        <AppInput
          id="proxy-url"
          v-model="proxyUrl"
          type="url"
          label="Upstream Registry URL"
          placeholder="https://registry.example.com"
          mono
          required
        />
        <AppInput
          id="proxy-token"
          v-model="proxyToken"
          type="password"
          label="Upstream Auth Token (Opsional)"
          placeholder="Token registry private asal"
          mono
        />
        <div class="flex justify-end gap-2 pt-2">
          <AppButton variant="secondary" @click="showModal = false">Batal</AppButton>
          <AppButton type="submit" :loading="savingProxy">Simpan</AppButton>
        </div>
      </form>
    </BottomSheet>
  </div>
</template>
