<script setup lang="ts">
import type { DistSubTab, SettingsSubTab } from "../../../lib/dashboardNav";
import { DIST_SUB_TABS, SETTINGS_SUB_TABS } from "../../../lib/dashboardNav";
import ProductSubTabBar from "./ProductSubTabBar.vue";
import AuditMeteringPanel from "../AuditMeteringPanel.vue";
import EnterpriseLabPanel from "../EnterpriseLabPanel.vue";
import LicensingPanel from "../LicensingPanel.vue";
import MigratorPanel from "../MigratorPanel.vue";
import ProductSettingsGeneralPanel from "../ProductSettingsGeneralPanel.vue";
import ResellersDomainsPanel from "../ResellersDomainsPanel.vue";

defineProps<{
  section: "distribution" | "settings";
  product: any;
  distSubTab: DistSubTab;
  settingsSubTab: SettingsSubTab;
  productLicenses: any[];
  publicKey: string;
  upstreams: any[];
  resellers: any[];
  domains: any[];
  auditLogs: any[];
  meteringMetrics: any[];
}>();

const emit = defineEmits<{
  "update:distSubTab": [v: DistSubTab];
  "update:settingsSubTab": [v: SettingsSubTab];
  toast: [msg: string, variant?: "success" | "error"];
  refresh: [];
  backProducts: [];
}>();
</script>

<template>
  <div v-if="section === 'distribution'">
    <ProductSubTabBar
      :tabs="DIST_SUB_TABS"
      :activeId="distSubTab"
      @select="(id) => emit('update:distSubTab', id as DistSubTab)"
    />
    <LicensingPanel
      v-if="distSubTab === 'proxy'"
      proxyOnly
      :appId="product.id"
      :publicKey="publicKey"
      :licenses="productLicenses"
      :upstreams="upstreams"
      @refresh="emit('refresh')"
      @toast="(m, v) => emit('toast', m, v)"
    />
    <EnterpriseLabPanel
      v-else-if="distSubTab === 'releases'"
      mode="releases"
      :appId="product.id"
      @toast="(m, v) => emit('toast', m, v)"
    />
    <EnterpriseLabPanel
      v-else
      mode="webhooks"
      :appId="product.id"
      @toast="(m, v) => emit('toast', m, v)"
    />
  </div>

  <div v-else>
    <ProductSubTabBar
      :tabs="SETTINGS_SUB_TABS"
      :activeId="settingsSubTab"
      badgeTone="studio"
      @select="(id) => emit('update:settingsSubTab', id as SettingsSubTab)"
    />
    <ProductSettingsGeneralPanel
      v-if="settingsSubTab === 'general'"
      :product="product"
      @toast="(m, v) => emit('toast', m, v)"
      @updated="emit('refresh')"
      @deleted="
        () => {
          emit('refresh');
          emit('backProducts');
        }
      "
    />
    <MigratorPanel
      v-else-if="settingsSubTab === 'import'"
      :appId="product.id"
      @refresh="emit('refresh')"
      @toast="(m, v) => emit('toast', m, v)"
    />
    <ResellersDomainsPanel
      v-else-if="settingsSubTab === 'domains'"
      section="domains"
      :appId="product.id"
      :resellers="resellers"
      :domains="domains"
      @refresh="emit('refresh')"
      @toast="(m, v) => emit('toast', m, v)"
    />
    <AuditMeteringPanel
      v-else-if="settingsSubTab === 'audit'"
      section="audit"
      :meteringMetrics="meteringMetrics"
      :auditLogs="auditLogs"
    />
    <EnterpriseLabPanel
      v-else
      mode="sso"
      :appId="product.id"
      @toast="(m, v) => emit('toast', m, v)"
    />
  </div>
</template>
