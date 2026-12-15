<script setup lang="ts">
import { useResellersSection } from "../../../composables/useResellersSection";
import { copyText } from "../../../lib/api";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import TelemetryStrip, { type TelemetryCell } from "../../common/TelemetryStrip.vue";
import AddResellerForm from "./AddResellerForm.vue";
import ResellerCommissionPanel from "./ResellerCommissionPanel.vue";
import { useI18n } from "../../../composables/useI18n";

const { t } = useI18n();

const props = defineProps<{
  appId: string;
  resellers: any[];
}>();

const emit = defineEmits<{
  refresh: [];
  toast: [msg: string, variant?: "success" | "error"];
}>();

const {
  createdResellerKey,
  showAddModal,
  deletingResellerId,
  issueTargetId,
  issueCustomerEmail,
  issueResellerStatus,
  issuingReseller,
  commissionTargetId,
  commissionLedger,
  loadingCommissions,
  payoutAmount,
  payoutCurrency,
  payingCommission,
  totalAllocatedSeats,
  totalUsedSeats,
  deleteReseller,
  issueResellerLicense,
  toggleCommissionLedger,
  submitCommissionPayout,
} = useResellersSection(props, emit);
</script>

<template>
  <div class="divide-y-2 divide-slate-950 bg-slate-100/60">
    <TelemetryStrip
      :items="
        [
          {
            id: 'resellers',
            idx: '01',
            icon: 'users',
            label: t('resellerSub.section.tPartners'),
            value: String(resellers.length),
            sub: t('resellerSub.section.tPartnersSub'),
          },
          {
            id: 'allocated',
            idx: '02',
            icon: 'layers',
            label: t('resellerSub.section.tAllocated'),
            value: String(totalAllocatedSeats),
            sub: t('resellerSub.section.tAllocatedSub'),
          },
          {
            id: 'used',
            idx: '03',
            icon: 'key',
            label: t('resellerSub.section.tUsed'),
            value: String(totalUsedSeats),
            valueClass: 'text-emerald-700',
            sub: t('resellerSub.section.tUsedSub'),
          },
          {
            id: 'remaining',
            idx: '04',
            icon: 'shield',
            label: t('resellerSub.section.tRemaining'),
            value: String(Math.max(0, totalAllocatedSeats - totalUsedSeats)),
            sub: t('resellerSub.section.tRemainingSub'),
          },
        ] satisfies TelemetryCell[]
      "
    />

    <div class="bg-surface">
      <div
        class="flex flex-nowrap items-center justify-between gap-2 overflow-x-auto whitespace-nowrap border-b border-slate-950 bg-slate-50 px-4 py-2 lg:px-5"
      >
        <h2 class="truncate font-mono text-xs font-extrabold uppercase text-slate-950">
          {{ t("resellerSub.section.listTitle", { n: resellers.length }) }}
        </h2>
        <AppButton size="sm" variant="accent" class="shrink-0" @click="showAddModal = true">
          {{ t("resellerSub.section.addPartner") }}
        </AppButton>
      </div>

      <section class="space-y-4 p-4 lg:p-6">
        <div
          v-if="createdResellerKey"
          class="rounded-none border-2 border-slate-950 bg-amber-100 p-3 text-xs text-slate-950"
        >
          <div class="flex flex-wrap items-center justify-between gap-2">
            <span class="font-bold">{{ t("resellerSub.section.apiKeyOnce") }}</span>
            <AppButton variant="secondary" size="sm" @click="copyText(createdResellerKey)">
              {{ t("resellerSub.section.copy") }}
            </AppButton>
          </div>
          <code class="mt-1.5 block break-all font-mono text-xs text-slate-800">{{
            createdResellerKey
          }}</code>
        </div>

        <div
          v-if="resellers.length === 0"
          class="rounded-none border border-[1.5px] border-dashed border-slate-950 bg-slate-50 p-6 text-center text-xs text-slate-600"
        >
          {{ t("resellerSub.section.empty") }}
        </div>

        <ul v-else class="divide-y divide-slate-200 border-y-2 border-slate-950">
          <li v-for="r in resellers" :key="r.id" class="space-y-2.5 py-3.5 text-xs">
            <div class="flex flex-wrap items-center justify-between gap-2">
              <div>
                <div class="flex flex-wrap items-center gap-2">
                  <span class="font-bold text-slate-950">{{ r.name }}</span>
                  <AppBadge>Tier {{ r.tierLevel }}</AppBadge>
                  <AppBadge v-if="r.commissionBps !== undefined" tone="warning">
                    {{
                      t("resellerSub.section.commissionPct", {
                        pct: (Number(r.commissionBps) / 100).toFixed(0),
                      })
                    }}
                  </AppBadge>
                </div>
                <p class="mt-0.5 text-xs text-slate-600">{{ r.contactEmail }}</p>
              </div>
              <div class="flex flex-wrap items-center gap-2">
                <span class="font-mono font-bold tabular-nums text-slate-800"
                  >{{ r.usedSeats }} / {{ r.allocatedSeats }}</span
                >
                <AppButton
                  variant="secondary"
                  size="sm"
                  @click="issueTargetId = issueTargetId === r.id ? '' : r.id"
                >
                  {{
                    issueTargetId === r.id
                      ? t("resellerSub.section.close")
                      : t("resellerSub.section.issue")
                  }}
                </AppButton>
                <AppButton variant="secondary" size="sm" @click="toggleCommissionLedger(r.id)">
                  {{
                    commissionTargetId === r.id
                      ? t("resellerSub.section.closeCommission")
                      : t("resellerSub.section.commission")
                  }}
                </AppButton>
                <AppButton
                  variant="ghost"
                  size="sm"
                  :disabled="deletingResellerId === r.id"
                  @click="deleteReseller(r.id)"
                >
                  <span class="text-rose-700">{{ t("resellerSub.section.delete") }}</span>
                </AppButton>
              </div>
            </div>
            <div class="h-1.5 w-full overflow-hidden rounded-full bg-slate-200">
              <div
                class="h-full rounded-full bg-amber-500"
                :style="{
                  width: `${r.allocatedSeats > 0 ? Math.min(100, Math.round((r.usedSeats / r.allocatedSeats) * 100)) : 0}%`,
                }"
              ></div>
            </div>
            <form
              v-if="issueTargetId === r.id"
              @submit.prevent="issueResellerLicense(r.id)"
              class="flex flex-wrap gap-2 pt-2"
            >
              <input
                v-model="issueCustomerEmail"
                type="email"
                required
                :placeholder="t('resellerSub.section.clientEmailPlaceholder')"
                class="min-h-[44px] min-w-0 flex-1 rounded-none border-2 border-slate-950 bg-surface px-3 text-sm focus:border-amber-600 focus:outline-none"
              />
              <AppButton type="submit" variant="accent" :loading="issuingReseller">{{
                t("resellerSub.section.send")
              }}</AppButton>
            </form>
            <ResellerCommissionPanel
              v-if="commissionTargetId === r.id"
              :loading="loadingCommissions"
              :ledger="commissionLedger"
              v-model:payoutCurrency="payoutCurrency"
              v-model:payoutAmount="payoutAmount"
              :paying="payingCommission"
              @submitPayout="submitCommissionPayout(r.id)"
            />
          </li>
        </ul>

        <p
          v-if="issueResellerStatus"
          role="status"
          class="rounded-none border-2 border-slate-950 bg-amber-50 px-3 py-2 font-mono text-xs text-slate-950"
        >
          {{ issueResellerStatus }}
        </p>
      </section>
    </div>

    <AddResellerForm
      :open="showAddModal"
      @close="showAddModal = false"
      @created="(k) => (createdResellerKey = k)"
      @refresh="emit('refresh')"
      @toast="(m, v) => emit('toast', m, v)"
    />
  </div>
</template>
