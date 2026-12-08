<script setup lang="ts">
import type {
  CustomersSubTab,
  DistSubTab,
  LicenseSubTab,
  MonetizationSubTab,
  SettingsSubTab,
  WsTab,
} from "../../../lib/dashboardNav";
import {
  CUSTOMERS_SUB_TABS,
  LICENSE_SUB_TABS,
  MONETIZATION_SUB_TABS,
} from "../../../lib/dashboardNav";
import ProductSecondaryTabs from "./ProductSecondaryTabs.vue";
import ProductSubTabBar from "./ProductSubTabBar.vue";
import AirgapSigningPanel from "../AirgapSigningPanel.vue";
import AuditMeteringPanel from "../AuditMeteringPanel.vue";
import BillingPanel from "../BillingPanel.vue";
import CustomersPanel from "../CustomersPanel.vue";
import EnterpriseLabPanel from "../EnterpriseLabPanel.vue";
import EntitlementsPanel from "../EntitlementsPanel.vue";
import LeasePolicyPanel from "../LeasePolicyPanel.vue";
import LicensingPanel from "../LicensingPanel.vue";
import PricingPlansPanel from "../PricingPlansPanel.vue";
import ProductOverviewPanel from "../ProductOverviewPanel.vue";
import ResellersDomainsPanel from "../ResellersDomainsPanel.vue";

defineProps<{
  product: any;
  activeWsTab: WsTab;
  monetizationSubTab: MonetizationSubTab;
  customersSubTab: CustomersSubTab;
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
  "update:monetizationSubTab": [v: MonetizationSubTab];
  "update:customersSubTab": [v: CustomersSubTab];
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

  <div v-else-if="activeWsTab === 'monetization'">
    <ProductSubTabBar
      :tabs="MONETIZATION_SUB_TABS"
      :activeId="monetizationSubTab"
      @select="(id) => emit('update:monetizationSubTab', id as MonetizationSubTab)"
    />
    <PricingPlansPanel
      v-if="monetizationSubTab === 'plans'"
      :appId="product.id"
      @toast="(m, v) => emit('toast', m, v)"
    />
    <BillingPanel
      v-else
      :appId="product.id"
      :connectors="connectors"
      @refresh="emit('refresh')"
      @toast="(m, v) => emit('toast', m, v)"
    />
  </div>

  <div v-else-if="activeWsTab === 'customers'">
    <ProductSubTabBar
      :tabs="CUSTOMERS_SUB_TABS"
      :activeId="customersSubTab"
      @select="(id) => emit('update:customersSubTab', id as CustomersSubTab)"
    />
    <CustomersPanel
      v-if="customersSubTab === 'customers'"
      :appId="product.id"
      @toast="(m, v) => emit('toast', m, v)"
    />
    <EntitlementsPanel
      v-else-if="customersSubTab === 'entitlements'"
      :appId="product.id"
      @toast="(m, v) => emit('toast', m, v)"
    />
    <div v-else-if="customersSubTab === 'metering'" class="divide-y divide-slate-200">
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

  <div v-else-if="activeWsTab === 'licensing'">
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
    <LeasePolicyPanel
      v-else
      :product="product"
      @refresh="emit('refresh')"
      @toast="(m, v) => emit('toast', m, v)"
    />
  </div>

  <ProductSecondaryTabs
    v-else
    :section="activeWsTab === 'distribution' ? 'distribution' : 'settings'"
    :product="product"
    :distSubTab="distSubTab"
    :settingsSubTab="settingsSubTab"
    :productLicenses="productLicenses"
    :publicKey="publicKey"
    :upstreams="upstreams"
    :resellers="resellers"
    :domains="domains"
    :auditLogs="auditLogs"
    :meteringMetrics="meteringMetrics"
    @update:distSubTab="(v) => emit('update:distSubTab', v)"
    @update:settingsSubTab="(v) => emit('update:settingsSubTab', v)"
    @toast="(m, v) => emit('toast', m, v)"
    @refresh="emit('refresh')"
    @backProducts="emit('backProducts')"
  />
</template>
