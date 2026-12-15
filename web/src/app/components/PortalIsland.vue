<script setup lang="ts">
import { computed, ref } from "vue";
import { useI18n } from "../composables/useI18n";
import { usePortalSession } from "../composables/usePortalSession";
import AppIcon from "./AppIcon.vue";
import AppButton from "./common/AppButton.vue";
import PortalAuthCard from "./PortalAuthCard.vue";
import PortalExtrasPanel from "./PortalExtrasPanel.vue";
import PortalLicenseList from "./PortalLicenseList.vue";

const { t } = useI18n();

const {
  email,
  token,
  sessionToken,
  step,
  loading,
  message,
  error,
  licenses,
  brandName,
  confirmUnlinkId,
  copiedKeyId,
  copyKey,
  requestMagicLink,
  verifyToken,
  unlinkDevice,
  logoutPortal,
} = usePortalSession();

type PortalTab = "all" | "licenses" | "releases" | "invoices";
const activeTab = ref<PortalTab>("all");
const extrasCounts = ref({ releases: 0, invoices: 0 });

const totalDevices = computed(() =>
  licenses.value.reduce((sum, lic) => sum + lic.activations.length, 0)
);
</script>

<template>
  <section class="w-full px-0 sm:px-6 lg:px-8">
    <div class="wa-rail border-b-2 border-slate-950 bg-surface">
      <div
        class="flex flex-wrap items-start justify-between gap-4 border-b-2 border-slate-950 px-4 py-8 sm:px-6"
      >
        <div>
          <p class="font-mono text-xs font-bold uppercase tracking-widest text-amber-700">
            {{
              brandName
                ? t("portal.brandEyebrow", { brand: brandName })
                : t("portal.defaultEyebrow")
            }}
          </p>
          <h1 class="mt-1.5 text-2xl font-extrabold tracking-tight text-slate-950 sm:text-3xl">
            {{ t("portal.title") }}
          </h1>
          <p class="mt-1.5 max-w-2xl text-sm text-slate-600">
            {{ t("portal.subtitle") }}
          </p>
        </div>
        <AppButton v-if="step === 'portal'" variant="secondary" @click="logoutPortal">
          {{ t("portal.signOut") }}
        </AppButton>
      </div>

      <div
        v-if="error || message"
        role="status"
        aria-live="polite"
        class="space-y-2 px-4 pt-5 sm:px-6"
      >
        <div
          v-if="error"
          class="flex items-center gap-2 border-2 border-slate-950 bg-rose-50 p-3 text-sm text-rose-700"
        >
          <AppIcon name="alert" :size="16" />
          <span>{{ error }}</span>
        </div>
        <div
          v-if="message"
          class="border-2 border-slate-950 bg-amber-50 p-3 text-sm font-medium text-amber-950"
        >
          {{ message }}
        </div>
      </div>

      <PortalAuthCard
        v-if="step === 'request' || step === 'verify'"
        :step="step"
        :email="email"
        :token="token"
        :loading="loading"
        @update:email="email = $event"
        @update:token="token = $event"
        @requestLink="requestMagicLink"
        @verify="verifyToken"
        @changeEmail="step = 'request'"
      />

      <div v-else>
        <div
          class="flex flex-wrap items-center justify-between gap-2 border-b border-slate-200 bg-slate-50 px-4 py-3 text-xs text-slate-600 sm:px-6"
        >
          <span>
            {{ t("portal.signedInAs") }} <strong class="text-slate-950">{{ email }}</strong>
          </span>
          <span class="font-mono font-semibold">{{
            t("portal.licenseCount", { count: licenses.length })
          }}</span>
        </div>

        <div
          class="grid grid-cols-2 divide-x-2 divide-y-2 divide-slate-950 border-b-2 border-slate-950 bg-surface sm:grid-cols-4 sm:divide-y-0"
        >
          <div class="px-4 py-3.5 sm:px-6">
            <div class="font-mono text-lg font-extrabold text-slate-950">{{ licenses.length }}</div>
            <div class="text-[11px] text-slate-600">{{ t("portal.summaryLicenses") }}</div>
          </div>
          <div class="px-4 py-3.5 sm:px-6">
            <div class="font-mono text-lg font-extrabold text-slate-950">{{ totalDevices }}</div>
            <div class="text-[11px] text-slate-600">{{ t("portal.summaryDevices") }}</div>
          </div>
          <div class="px-4 py-3.5 sm:px-6">
            <div class="font-mono text-lg font-extrabold text-slate-950">
              {{ extrasCounts.releases }}
            </div>
            <div class="text-[11px] text-slate-600">{{ t("portal.summaryReleases") }}</div>
          </div>
          <div class="px-4 py-3.5 sm:px-6">
            <div class="font-mono text-lg font-extrabold text-slate-950">
              {{ extrasCounts.invoices }}
            </div>
            <div class="text-[11px] text-slate-600">{{ t("portal.summaryInvoices") }}</div>
          </div>
        </div>

        <div
          role="tablist"
          class="flex flex-wrap gap-2 border-b-2 border-slate-950 bg-slate-50 px-4 py-3 sm:px-6"
        >
          <button
            v-for="tab in [
              { id: 'all', label: t('portal.tabAll') },
              { id: 'licenses', label: `${t('portal.tabLicenses')} (${licenses.length})` },
              { id: 'releases', label: `${t('portal.tabReleases')} (${extrasCounts.releases})` },
              { id: 'invoices', label: `${t('portal.tabInvoices')} (${extrasCounts.invoices})` },
            ] as const"
            :key="tab.id"
            type="button"
            role="tab"
            :aria-selected="activeTab === tab.id"
            class="min-h-[44px] border-2 border-slate-950 px-3 py-1 font-mono text-xs font-bold transition"
            :class="
              activeTab === tab.id
                ? 'bg-amber-300 text-slate-950'
                : 'bg-surface text-slate-700 hover:bg-slate-100'
            "
            @click="activeTab = tab.id"
          >
            {{ tab.label }}
          </button>
        </div>

        <PortalLicenseList
          v-if="activeTab === 'all' || activeTab === 'licenses'"
          :email="email"
          :licenses="licenses"
          :loading="loading"
          :copiedKeyId="copiedKeyId"
          :confirmUnlinkId="confirmUnlinkId"
          @copyKey="copyKey"
          @confirmUnlink="confirmUnlinkId = $event"
          @unlinkDevice="unlinkDevice"
        />

        <PortalExtrasPanel
          v-if="activeTab !== 'licenses'"
          :sessionToken="sessionToken"
          :email="email"
          :brandName="brandName"
          :section="
            activeTab === 'releases' ? 'releases' : activeTab === 'invoices' ? 'invoices' : 'all'
          "
          @loaded="extrasCounts = $event"
        />
      </div>
    </div>
  </section>
</template>
