<script setup lang="ts">
import AppIcon from "./AppIcon.vue";
import AppBadge from "./common/AppBadge.vue";
import AppButton from "./common/AppButton.vue";
import AppInput from "./common/AppInput.vue";
import PortalExtrasPanel from "./PortalExtrasPanel.vue";
import { useI18n } from "../composables/useI18n";
import { usePortalSession } from "../composables/usePortalSession";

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

function statusTone(status: string): "success" | "danger" | "warning" {
  switch ((status || "").toUpperCase()) {
    case "ACTIVE":
      return "success";
    case "REVOKED":
      return "danger";
    default:
      return "warning";
  }
}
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
          <p class="mt-1.5 text-sm text-slate-600">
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

      <form
        v-if="step === 'request'"
        @submit.prevent="requestMagicLink"
        class="max-w-lg space-y-4 px-4 py-8 sm:px-6"
      >
        <AppInput
          id="portal-email"
          v-model="email"
          type="email"
          :label="t('portal.emailLabel')"
          placeholder="nama@perusahaan.com"
          required
        />
        <AppButton type="submit" class="w-full sm:w-auto" :loading="loading">
          {{ t("portal.sendMagicLink") }}
        </AppButton>
      </form>

      <form
        v-else-if="step === 'verify'"
        @submit.prevent="verifyToken"
        class="max-w-lg space-y-4 px-4 py-8 sm:px-6"
      >
        <AppInput id="portal-token" v-model="token" :label="t('portal.tokenLabel')" mono required />
        <div class="flex flex-col gap-2.5 sm:flex-row sm:flex-wrap sm:items-center sm:gap-3">
          <AppButton type="submit" class="w-full sm:w-auto" :loading="loading">
            {{ t("portal.verify") }}
          </AppButton>
          <AppButton variant="secondary" class="w-full sm:w-auto" @click="step = 'request'">
            {{ t("portal.changeEmail") }}
          </AppButton>
        </div>
      </form>

      <div v-else class="divide-y divide-slate-200">
        <div
          class="flex items-center justify-between bg-slate-50 px-4 py-3 text-xs text-slate-600 sm:px-6"
        >
          <span>
            {{ t("portal.signedInAs") }} <strong class="text-slate-950">{{ email }}</strong>
          </span>
          <span class="font-mono font-semibold">{{
            t("portal.licenseCount", { count: licenses.length })
          }}</span>
        </div>

        <div v-if="licenses.length === 0" class="px-4 py-10 text-sm text-slate-600 sm:px-6">
          {{ t("portal.emptyLicenses") }} <strong>{{ email }}</strong
          >.
        </div>

        <div v-for="lic in licenses" :key="lic.id" class="px-4 py-6 sm:px-6">
          <div class="flex flex-wrap items-center justify-between gap-3 pb-4">
            <div>
              <div class="flex flex-wrap items-center gap-2">
                <p class="font-mono text-base font-bold text-slate-950">{{ lic.licenseKey }}</p>
                <AppButton variant="secondary" size="sm" @click="copyKey(lic.id, lic.licenseKey)">
                  <AppIcon :name="copiedKeyId === lic.id ? 'check' : 'copy'" :size="13" />
                  <span>{{ copiedKeyId === lic.id ? t("portal.copied") : t("portal.copy") }}</span>
                </AppButton>
              </div>
              <p class="mt-1 font-mono text-xs text-slate-600">
                {{ t("portal.maxSeats", { app: lic.appId, max: lic.maxSeats }) }}
              </p>
            </div>
            <AppBadge :tone="statusTone(lic.status)">{{ lic.status }}</AppBadge>
          </div>

          <div class="space-y-2 border-t-2 border-slate-950 pt-4">
            <p class="font-mono text-xs font-semibold uppercase tracking-wider text-slate-600">
              {{ t("portal.boundDevices", { used: lic.activations.length, max: lic.maxSeats }) }}
            </p>
            <p v-if="lic.activations.length === 0" class="text-xs text-slate-600">
              {{ t("portal.noDevices") }}
            </p>
            <ul
              v-else
              class="-mx-4 divide-y-2 divide-slate-950 border-y-2 border-slate-950 bg-slate-50 sm:mx-0 sm:border-2"
            >
              <li
                v-for="act in lic.activations"
                :key="act.id"
                class="flex flex-wrap items-center justify-between gap-2 px-3.5 py-2.5 text-xs"
              >
                <div class="min-w-0">
                  <p class="truncate font-semibold text-slate-900">
                    {{ act.deviceName || t("portal.defaultDevice") }}
                  </p>
                  <p class="truncate font-mono text-[11px] text-slate-600">{{ act.hwidHash }}</p>
                </div>
                <div v-if="confirmUnlinkId === act.id" class="flex items-center gap-2">
                  <AppButton
                    variant="danger"
                    size="sm"
                    :loading="loading"
                    @click="unlinkDevice(act.id)"
                  >
                    {{ t("portal.unlink") }}
                  </AppButton>
                  <AppButton variant="secondary" size="sm" @click="confirmUnlinkId = null">
                    {{ t("portal.cancel") }}
                  </AppButton>
                </div>
                <AppButton
                  v-else
                  variant="secondary"
                  size="sm"
                  :disabled="loading"
                  @click="confirmUnlinkId = act.id"
                >
                  {{ t("portal.unlinkHwid") }}
                </AppButton>
              </li>
            </ul>
          </div>
        </div>
      </div>

      <PortalExtrasPanel v-if="step === 'portal'" :sessionToken="sessionToken" />
    </div>
  </section>
</template>
