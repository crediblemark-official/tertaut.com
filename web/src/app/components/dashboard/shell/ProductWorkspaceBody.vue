<script setup lang="ts">
import type { DistSubTab, LicenseSubTab, SettingsSubTab, WsTab } from "../../../lib/dashboardNav";
import { DIST_SUB_TABS, LICENSE_SUB_TABS, SETTINGS_SUB_TABS } from "../../../lib/dashboardNav";
import ProductSubTabBar from "./ProductSubTabBar.vue";
import AirgapSigningPanel from "../AirgapSigningPanel.vue";
import AuditMeteringPanel from "../AuditMeteringPanel.vue";
import BillingPanel from "../BillingPanel.vue";
import EnterpriseLabPanel from "../EnterpriseLabPanel.vue";
import LicensingPanel from "../LicensingPanel.vue";
import MigratorPanel from "../MigratorPanel.vue";
import PricingPlansPanel from "../PricingPlansPanel.vue";
import ProductOverviewPanel from "../ProductOverviewPanel.vue";
import ProductSettingsGeneralPanel from "../ProductSettingsGeneralPanel.vue";
import ResellersDomainsPanel from "../ResellersDomainsPanel.vue";

defineProps<{
  product: any;
  activeWsTab: WsTab;
  licenseSubTab: LicenseSubTab;
  distSubTab: DistSubTab;
  settingsSubTab: SettingsSubTab;
  productLicenses: any[];
  activeConnectorsCount: number;
  publicKey: string;
  revealedApiKey: string;
  sandboxMode: boolean;
  connectors: any[];
  upstreams: any[];
  resellers: any[];
  domains: any[];
  auditLogs: any[];
  meteringMetrics: any[];
  issueModalOpen?: boolean;
}>();

const emit = defineEmits<{
  "update:licenseSubTab": [v: LicenseSubTab];
  "update:distSubTab": [v: DistSubTab];
  "update:settingsSubTab": [v: SettingsSubTab];
  closeIssueModal: [];
  copyKey: [];
  goLicenses: [];
  simulated: [msg: string];
  toast: [msg: string, variant?: "success" | "error"];
  refresh: [];
  backProducts: [];
  apiKeyRotated: [payload: { mode?: string; apiKey: string; apiKeyPreview: string }];
  keyRotated: [newKey: string];
}>();
</script>

<template>
  <ProductOverviewPanel
    v-if="activeWsTab === 'overview'"
    :appId="product.id"
    :appType="product.appType"
    :priceCents="product.priceCents"
    :currency="product.currency"
    :activeLicensesCount="productLicenses.filter((l) => l.status === 'ACTIVE').length"
    :connectorsCount="activeConnectorsCount"
    :publicKey="publicKey"
    :apiKeyPreview="product.apiKeyPreview || ''"
    :testApiKeyPreview="product.testApiKeyPreview || ''"
    :revealedApiKey="revealedApiKey"
    :sandboxMode="sandboxMode"
    @copyKey="emit('copyKey')"
    @goLicenses="emit('goLicenses')"
    @simulated="(m) => emit('simulated', m)"
    @error="(m) => emit('toast', m, 'error')"
    @toast="(m, v) => emit('toast', m, v)"
    @apiKeyRotated="(p) => emit('apiKeyRotated', p)"
  />

  <div v-else-if="activeWsTab === 'licenses'">
    <ProductSubTabBar
      v-if="licenseSubTab !== 'keys'"
      :tabs="LICENSE_SUB_TABS"
      :activeId="licenseSubTab"
      @select="(id) => emit('update:licenseSubTab', id as LicenseSubTab)"
    />
    <LicensingPanel
      v-if="licenseSubTab === 'keys'"
      :appId="product.id"
      :publicKey="publicKey"
      :licenses="productLicenses"
      :issueModalOpen="Boolean(issueModalOpen)"
      @closeIssueModal="emit('closeIssueModal')"
      @refresh="emit('refresh')"
      @toast="(m, v) => emit('toast', m, v)"
    >
      <template #tabs>
        <ProductSubTabBar
          inline
          :tabs="LICENSE_SUB_TABS"
          :activeId="licenseSubTab"
          @select="(id) => emit('update:licenseSubTab', id as LicenseSubTab)"
        />
      </template>
    </LicensingPanel>
    <AirgapSigningPanel
      v-else-if="licenseSubTab === 'airgap'"
      :appId="product.id"
      :publicKey="publicKey"
      @toast="(m, v) => emit('toast', m, v)"
      @keyRotated="(k) => emit('keyRotated', k)"
    />
    <div v-else-if="licenseSubTab === 'metering'" class="divide-y divide-slate-200">
      <AuditMeteringPanel
        section="metering"
        :meteringMetrics="meteringMetrics"
        :auditLogs="auditLogs"
      />
      <EnterpriseLabPanel
        mode="wallets"
        :appId="product.id"
        @toast="(m, v) => emit('toast', m, v)"
      />
    </div>
    <ResellersDomainsPanel
      v-else
      section="resellers"
      :appId="product.id"
      :resellers="resellers"
      :domains="domains"
      @refresh="emit('refresh')"
      @toast="(m, v) => emit('toast', m, v)"
    />
  </div>

  <PricingPlansPanel
    v-else-if="activeWsTab === 'pricing'"
    :appId="product.id"
    @toast="(m, v) => emit('toast', m, v)"
  />

  <div v-else-if="activeWsTab === 'distribution'">
    <ProductSubTabBar
      :tabs="DIST_SUB_TABS"
      :activeId="distSubTab"
      @select="(id) => emit('update:distSubTab', id as DistSubTab)"
    />
    <BillingPanel
      v-if="distSubTab === 'billing'"
      :appId="product.id"
      :connectors="connectors"
      @refresh="emit('refresh')"
      @toast="(m, v) => emit('toast', m, v)"
    />
    <EnterpriseLabPanel
      v-else-if="distSubTab === 'outbound'"
      mode="webhooks"
      :appId="product.id"
      @toast="(m, v) => emit('toast', m, v)"
    />
    <LicensingPanel
      v-else-if="distSubTab === 'proxy'"
      proxyOnly
      :appId="product.id"
      :publicKey="publicKey"
      :licenses="productLicenses"
      :upstreams="upstreams"
      @refresh="emit('refresh')"
      @toast="(m, v) => emit('toast', m, v)"
    />
    <EnterpriseLabPanel
      v-else
      mode="releases"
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
