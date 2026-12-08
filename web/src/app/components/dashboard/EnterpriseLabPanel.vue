<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { apiJson, extractApiError, formatCurrency } from "../../lib/api";
import AppBadge from "../common/AppBadge.vue";
import AppButton from "../common/AppButton.vue";
import EnterpriseReleasesTab from "./enterprise/EnterpriseReleasesTab.vue";
import EnterpriseSsoTab from "./enterprise/EnterpriseSsoTab.vue";
import EnterpriseWalletsTab from "./enterprise/EnterpriseWalletsTab.vue";
import EnterpriseWebhooksTab from "./enterprise/EnterpriseWebhooksTab.vue";

const props = withDefaults(
  defineProps<{
    appId: string;
    mode?: "all" | "releases" | "webhooks" | "wallets" | "analytics" | "sso";
  }>(),
  { mode: "all" }
);

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
}>();

const activeSub = ref<"releases" | "webhooks" | "wallets" | "analytics" | "sso">("releases");
const effectiveSub = computed(() => (props.mode !== "all" ? props.mode : activeSub.value));

const releases = ref<any[]>([]);
const webhooks = ref<any[]>([]);
const deliveries = ref<any[]>([]);
const wallets = ref<any[]>([]);
const analytics = ref<any>(null);
const samlInfo = ref<any>(null);
const scimTokens = ref<any[]>([]);
const scimUsers = ref<any[]>([]);

async function loadAll() {
  const aid = encodeURIComponent(props.appId);
  try {
    const [r, w, d, wl, an, sm, st, su] = await Promise.all([
      apiJson(`/v1/releases?appId=${aid}`),
      apiJson(`/v1/outbound-webhooks?appId=${aid}`),
      apiJson(`/v1/outbound-webhooks/deliveries?appId=${aid}`),
      apiJson(`/v1/wallets?appId=${aid}`),
      apiJson(`/v1/analytics/summary?appId=${aid}`),
      apiJson("/v1/enterprise/saml/config"),
      apiJson("/v1/enterprise/scim/tokens"),
      apiJson("/v1/enterprise/scim/v2/Users"),
    ]);
    releases.value = r.releases || [];
    webhooks.value = w.webhooks || [];
    deliveries.value = d.deliveries || [];
    wallets.value = wl.wallets || [];
    analytics.value = an;
    samlInfo.value = sm;
    scimTokens.value = st.tokens || [];
    scimUsers.value = su.Resources || [];
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal memuat data Enterprise Lab"), "error");
  }
}

watch(() => props.appId, loadAll);
onMounted(loadAll);
</script>

<template>
  <section class="divide-y divide-slate-200 bg-surface">
    <div
      v-if="mode === 'all'"
      class="flex flex-wrap items-center justify-between gap-3 px-4 py-4 lg:px-6"
    >
      <div>
        <div class="flex items-center gap-2">
          <h2 class="text-base font-bold text-slate-950">Enterprise &amp; Automation Suite</h2>
          <AppBadge tone="warning">BETA</AppBadge>
          <AppBadge tone="studio">LAB</AppBadge>
        </div>
        <p class="mt-0.5 text-xs text-slate-600">Fitur pengembangan aktif siap diuji langsung.</p>
      </div>
      <div class="flex snap-x snap-mandatory gap-1.5 overflow-x-auto pb-1">
        <AppButton
          v-for="t in [
            { id: 'releases', label: 'Releases', badge: 'BETA' },
            { id: 'webhooks', label: 'Outbound Webhooks', badge: 'BETA' },
            { id: 'wallets', label: 'Credit Wallets', badge: 'BETA' },
            { id: 'analytics', label: 'Analytics', badge: 'BETA' },
            { id: 'sso', label: 'SAML & SCIM', badge: 'LAB' },
          ]"
          :key="t.id"
          :variant="activeSub === t.id ? 'accent' : 'secondary'"
          size="sm"
          class="shrink-0 snap-start"
          @click="activeSub = t.id as any"
        >
          <span>{{ t.label }}</span>
          <AppBadge :tone="t.badge === 'LAB' ? 'studio' : 'warning'">{{ t.badge }}</AppBadge>
        </AppButton>
      </div>
    </div>

    <EnterpriseReleasesTab
      v-if="effectiveSub === 'releases'"
      :appId="appId"
      :releases="releases"
      @toast="(m, v) => emit('toast', m, v)"
      @reload="loadAll"
    />

    <EnterpriseWebhooksTab
      v-else-if="effectiveSub === 'webhooks'"
      :appId="appId"
      :webhooks="webhooks"
      :deliveries="deliveries"
      @toast="(m, v) => emit('toast', m, v)"
      @reload="loadAll"
    />

    <EnterpriseWalletsTab
      v-else-if="effectiveSub === 'wallets'"
      :appId="appId"
      :wallets="wallets"
      @toast="(m, v) => emit('toast', m, v)"
      @reload="loadAll"
    />

    <div v-else-if="effectiveSub === 'analytics'" class="space-y-4 p-4 lg:p-6">
      <div class="flex items-center justify-between">
        <h3 class="text-sm font-bold text-slate-950">Ringkasan Metrik 30 Hari Terakhir</h3>
        <AppBadge tone="warning">BETA</AppBadge>
      </div>
      <div
        class="flex snap-x snap-mandatory overflow-x-auto divide-x divide-slate-200 border-y border-slate-200 sm:grid sm:grid-cols-4 sm:overflow-visible"
      >
        <div class="min-w-[55%] shrink-0 snap-start p-4 sm:min-w-0">
          <div class="font-mono text-[11px] text-slate-600">MTR IDR (30h)</div>
          <div class="mt-1 font-mono text-lg font-bold text-slate-950">
            {{ formatCurrency(analytics?.mtrIdr30d ?? 0, "IDR") }}
          </div>
        </div>
        <div class="min-w-[55%] shrink-0 snap-start p-4 sm:min-w-0">
          <div class="font-mono text-[11px] text-slate-600">MTR USD (30h)</div>
          <div class="mt-1 font-mono text-lg font-bold text-slate-950">
            {{ formatCurrency(analytics?.mtrUsdCents30d ?? 0, "USD") }}
          </div>
        </div>
        <div class="min-w-[55%] shrink-0 snap-start p-4 sm:min-w-0">
          <div class="font-mono text-[11px] text-slate-600">Perangkat Aktif</div>
          <div class="mt-1 font-mono text-lg font-bold text-slate-950">
            {{ analytics?.activeActivations ?? 0 }}
          </div>
        </div>
        <div class="min-w-[55%] shrink-0 snap-start p-4 sm:min-w-0">
          <div class="font-mono text-[11px] text-slate-600">Lisensi Aktif</div>
          <div class="mt-1 font-mono text-lg font-bold text-slate-950">
            {{ analytics?.activeLicenses ?? 0 }}
          </div>
        </div>
      </div>
    </div>

    <EnterpriseSsoTab
      v-else
      :samlInfo="samlInfo"
      :scimTokens="scimTokens"
      :scimUsers="scimUsers"
      @toast="(m, v) => emit('toast', m, v)"
      @reload="loadAll"
    />
  </section>
</template>
