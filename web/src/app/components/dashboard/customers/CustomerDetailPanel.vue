<script setup lang="ts">
import { useI18n } from "../../../composables/useI18n";
import AppBadge from "../../common/AppBadge.vue";

const { t } = useI18n();
import AppButton from "../../common/AppButton.vue";
import AppSelect from "../../common/AppSelect.vue";

defineProps<{
  detail: any;
  loading: boolean;
  entitlements: any[];
  grantEntitlementId: string;
  granting: boolean;
}>();

const emit = defineEmits<{
  "update:grantEntitlementId": [v: string];
  grant: [];
  revoke: [entitlementId: string];
  close: [];
}>();
</script>

<template>
  <div class="bg-surface p-5">
    <div v-if="loading" class="text-xs text-slate-500">{{ t("customerDetail.loading") }}</div>
    <div v-else-if="detail" class="space-y-6">
      <div
        class="flex flex-wrap items-start justify-between gap-3 border-b-2 border-slate-950 pb-4"
      >
        <div>
          <h3 class="text-sm font-bold text-slate-950">{{ detail.customer.email }}</h3>
          <p class="mt-0.5 font-mono text-xs text-slate-500">
            ID: {{ detail.customer.id }}
            <span v-if="detail.customer.externalUserId">
              · app_user_id: {{ detail.customer.externalUserId }}
            </span>
          </p>
        </div>
        <div class="flex items-start gap-4">
          <div class="text-right">
            <p class="text-[11px] font-semibold uppercase tracking-wider text-slate-500">
              {{ t("customerDetail.creditBalance") }}
            </p>
            <p class="font-mono text-sm font-bold text-slate-950">
              {{ Number(detail.creditBalance || 0).toLocaleString("id-ID") }}
            </p>
          </div>
          <button
            type="button"
            :aria-label="t('customerDetail.closeAria')"
            @click="emit('close')"
            class="inline-flex min-h-[44px] min-w-[44px] items-center justify-center border-2 border-slate-950 bg-surface font-mono text-xs font-extrabold text-slate-950 hover:bg-slate-100 sm:min-h-[36px] sm:min-w-[36px]"
          >
            ✕
          </button>
        </div>
      </div>

      <div class="space-y-3">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <h4 class="text-xs font-bold uppercase tracking-wider text-slate-700">
            {{ t("customerDetail.activeEnt") }}
          </h4>
          <form
            v-if="entitlements.length > 0"
            @submit.prevent="emit('grant')"
            class="flex w-full flex-wrap items-center gap-2 sm:w-auto"
          >
            <AppSelect
              :modelValue="grantEntitlementId"
              @update:modelValue="(v) => emit('update:grantEntitlementId', v)"
              size="sm"
              class="min-w-0 flex-1 sm:flex-none"
            >
              <option v-for="e in entitlements" :key="e.id" :value="e.id">
                {{ e.key }} ({{ e.name }})
              </option>
            </AppSelect>
            <AppButton type="submit" variant="secondary" size="sm" :loading="granting">
              + Grant
            </AppButton>
          </form>
        </div>
        <div v-if="detail.entitlements.length === 0" class="text-xs text-slate-500">
          {{ t("customerDetail.noEnt") }}
        </div>
        <div v-else class="divide-y divide-slate-200 border-2 border-slate-950">
          <div
            v-for="ce in detail.entitlements"
            :key="ce.id"
            class="flex flex-wrap items-center justify-between gap-2 px-3.5 py-2.5 text-xs"
          >
            <div class="min-w-0">
              <span class="font-mono font-bold text-slate-950">{{ ce.key }}</span>
              <span class="ml-2 text-slate-500">{{ ce.name }}</span>
              <span class="ml-2 text-[11px] text-slate-400">via {{ ce.sourceType }}</span>
            </div>
            <div class="flex items-center gap-2">
              <AppBadge :tone="ce.status === 'ACTIVE' ? 'success' : 'neutral'">
                {{ ce.status }}
              </AppBadge>
              <button
                v-if="ce.status === 'ACTIVE'"
                type="button"
                @click="emit('revoke', ce.entitlementId)"
                class="text-[11px] font-semibold text-rose-600 hover:underline"
              >
                {{ t("customerDetail.revoke") }}
              </button>
            </div>
          </div>
        </div>
      </div>

      <div class="space-y-2">
        <h4 class="text-xs font-bold uppercase tracking-wider text-slate-700">
          {{ t("customerDetail.linkedLicenses", { count: detail.licenses.length }) }}
        </h4>
        <div v-if="detail.licenses.length === 0" class="text-xs text-slate-500">
          {{ t("customerDetail.noLicenses") }}
        </div>
        <div v-else class="divide-y divide-slate-200 border-2 border-slate-950">
          <div
            v-for="lic in detail.licenses"
            :key="lic.id"
            class="flex items-center justify-between px-3.5 py-2.5 text-xs"
          >
            <div>
              <p class="font-mono font-semibold text-slate-950">{{ lic.licenseKey }}</p>
              <p class="text-[11px] text-slate-500">
                {{ lic.licenseType }} · {{ lic.usedSeats }}/{{ lic.maxSeats }} seats
              </p>
            </div>
            <AppBadge :tone="lic.status === 'ACTIVE' ? 'success' : 'danger'">
              {{ lic.status }}
            </AppBadge>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
