<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { apiJson, extractApiError, formatCurrency } from "../../lib/api";
import AppBadge from "../common/AppBadge.vue";
import TelemetryStrip, { type TelemetryCell } from "../common/TelemetryStrip.vue";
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
  <section class="divide-y-2 divide-slate-950 bg-surface">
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
      <TelemetryStrip
        bordered
        :items="
          [
            {
              id: 'mtr_idr',
              idx: '01',
              icon: 'activity',
              label: 'MTR IDR (30h)',
              value: formatCurrency(analytics?.mtrIdr30d ?? 0, 'IDR'),
              sub: '// Metered IDR',
            },
            {
              id: 'mtr_usd',
              idx: '02',
              icon: 'activity',
              label: 'MTR USD (30h)',
              value: formatCurrency(analytics?.mtrUsdCents30d ?? 0, 'USD'),
              sub: '// Metered USD',
            },
            {
              id: 'nodes',
              idx: '03',
              icon: 'terminal',
              label: 'Perangkat Aktif',
              value: String(analytics?.activeActivations ?? 0),
              sub: '// Node terhubung',
            },
            {
              id: 'licenses',
              idx: '04',
              icon: 'key',
              label: 'Lisensi Aktif',
              value: String(analytics?.activeLicenses ?? 0),
              sub: '// Lease aktif',
            },
          ] satisfies TelemetryCell[]
        "
      />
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
