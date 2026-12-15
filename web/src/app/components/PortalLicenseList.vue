<script setup lang="ts">
import { useI18n } from "../composables/useI18n";
import type { LicenseItem } from "../lib/portalTypes";
import AppIcon from "./AppIcon.vue";
import AppBadge from "./common/AppBadge.vue";
import AppButton from "./common/AppButton.vue";

const { locale, t } = useI18n();

defineProps<{
  email: string;
  licenses: LicenseItem[];
  loading: boolean;
  copiedKeyId: string | null;
  confirmUnlinkId: string | null;
}>();

const emit = defineEmits<{
  copyKey: [id: string, key: string];
  confirmUnlink: [id: string | null];
  unlinkDevice: [id: string];
}>();

function formatDate(raw?: string | null): string {
  if (!raw) return "";
  const d = new Date(raw);
  if (Number.isNaN(d.getTime())) return raw;
  return d.toLocaleDateString(locale.value === "en" ? "en-US" : "id-ID", {
    day: "numeric",
    month: "short",
    year: "numeric",
  });
}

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
  <div class="divide-y divide-slate-200">
    <div v-if="licenses.length === 0" class="px-4 py-10 text-sm text-slate-600 sm:px-6">
      {{ t("portal.emptyLicenses") }} <strong>{{ email }}</strong
      >.
    </div>

    <div v-for="lic in licenses" :key="lic.id" class="px-4 py-6 sm:px-6">
      <div class="flex flex-wrap items-center justify-between gap-3 pb-4">
        <div>
          <div class="flex flex-wrap items-center gap-2">
            <p class="font-mono text-base font-bold text-slate-950">{{ lic.licenseKey }}</p>
            <AppButton
              variant="secondary"
              size="sm"
              @click="emit('copyKey', lic.id, lic.licenseKey)"
            >
              <AppIcon :name="copiedKeyId === lic.id ? 'check' : 'copy'" :size="13" />
              <span>{{ copiedKeyId === lic.id ? t("portal.copied") : t("portal.copy") }}</span>
            </AppButton>
          </div>
          <p class="mt-1 font-mono text-xs text-slate-600">
            {{ t("portal.maxSeats", { app: lic.appId, max: lic.maxSeats }) }}
            ·
            {{
              lic.expiresAt
                ? t("portal.expiresLabel", { date: formatDate(lic.expiresAt) })
                : t("portal.perpetualLabel")
            }}
          </p>
        </div>
        <AppBadge :tone="statusTone(lic.status)">{{ lic.status }}</AppBadge>
      </div>

      <div class="space-y-2.5 border-t-2 border-slate-950 pt-4">
        <div
          v-if="lic.activations.length >= lic.maxSeats && lic.maxSeats > 0"
          class="border-2 border-slate-950 bg-amber-50 px-3 py-2 text-xs font-medium text-amber-950"
        >
          {{
            t("portal.seatsFullNotice", {
              used: lic.activations.length,
              max: lic.maxSeats,
            })
          }}
        </div>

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
              <p v-if="act.lastValidatedAt" class="mt-0.5 font-mono text-[11px] text-slate-500">
                {{ t("portal.lastSeen", { date: formatDate(act.lastValidatedAt) }) }}
              </p>
            </div>
            <div v-if="confirmUnlinkId === act.id" class="flex items-center gap-2">
              <AppButton
                variant="danger"
                size="sm"
                :loading="loading"
                @click="emit('unlinkDevice', act.id)"
              >
                {{ t("portal.unlink") }}
              </AppButton>
              <AppButton variant="secondary" size="sm" @click="emit('confirmUnlink', null)">
                {{ t("portal.cancel") }}
              </AppButton>
            </div>
            <AppButton
              v-else
              variant="secondary"
              size="sm"
              :disabled="loading"
              @click="emit('confirmUnlink', act.id)"
            >
              {{ t("portal.unlinkHwid") }}
            </AppButton>
          </li>
        </ul>
      </div>
    </div>
  </div>
</template>
