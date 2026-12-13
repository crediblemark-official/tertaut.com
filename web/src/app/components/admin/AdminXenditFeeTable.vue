<script setup lang="ts">
import { useI18n } from "../../composables/useI18n";
import type { XenditFeeSchedule } from "../../lib/xenditFeeTypes";

const props = defineProps<{
  modelValue: XenditFeeSchedule;
}>();

const { t } = useI18n();

const channels: { key: keyof Omit<XenditFeeSchedule, "disbursementFeeIdr">; labelKey: string }[] = [
  { key: "qris", labelKey: "admin.xenditFee.chQris" },
  { key: "va", labelKey: "admin.xenditFee.chVa" },
  { key: "ewallet", labelKey: "admin.xenditFee.chEwallet" },
  { key: "retail", labelKey: "admin.xenditFee.chRetail" },
  { key: "card", labelKey: "admin.xenditFee.chCard" },
];
</script>

<template>
  <div class="space-y-3 border-t-2 border-slate-950 pt-4">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div>
        <h3 class="font-mono text-xs font-extrabold uppercase tracking-wider text-slate-950">
          {{ t("admin.xenditFee.title") }}
        </h3>
        <p class="text-[11px] text-slate-600">
          {{ t("admin.xenditFee.hint") }}
        </p>
      </div>
      <label class="flex items-center gap-2 font-mono text-xs font-bold text-slate-950">
        <span>{{ t("admin.xenditFee.disbursementLabel") }}</span>
        <input
          v-model.number="props.modelValue.disbursementFeeIdr"
          type="number"
          min="0"
          class="h-9 w-28 border-2 border-slate-950 bg-surface px-2 font-mono text-xs"
        />
      </label>
    </div>

    <div class="overflow-x-auto border-2 border-slate-950">
      <table class="w-full border-collapse text-left text-xs">
        <thead>
          <tr
            class="h-9 border-b-2 border-slate-950 bg-slate-100 font-mono text-[11px] uppercase text-slate-700"
          >
            <th class="px-3">{{ t("admin.xenditFee.colChannel") }}</th>
            <th class="px-2">{{ t("admin.xenditFee.colMdr") }}</th>
            <th class="px-2">{{ t("admin.xenditFee.colFixed") }}</th>
            <th class="px-2">{{ t("admin.xenditFee.colProcessing") }}</th>
            <th class="px-2">{{ t("admin.xenditFee.colVat") }}</th>
            <th class="px-2">{{ t("admin.xenditFee.colMin") }}</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-slate-200 bg-surface font-mono">
          <tr v-for="ch in channels" :key="ch.key" class="h-11">
            <td class="px-3 font-sans font-bold text-slate-950">{{ t(ch.labelKey) }}</td>
            <td class="px-2">
              <input
                v-model.number="props.modelValue[ch.key].mdrBps"
                type="number"
                min="0"
                max="2000"
                class="h-8 w-20 border border-slate-400 px-1.5"
              />
            </td>
            <td class="px-2">
              <input
                v-model.number="props.modelValue[ch.key].fixedFeeIdr"
                type="number"
                min="0"
                class="h-8 w-24 border border-slate-400 px-1.5"
              />
            </td>
            <td class="px-2">
              <input
                v-model.number="props.modelValue[ch.key].processingFeeIdr"
                type="number"
                min="0"
                class="h-8 w-24 border border-slate-400 px-1.5"
              />
            </td>
            <td class="px-2">
              <input
                v-model.number="props.modelValue[ch.key].vatBps"
                type="number"
                min="0"
                max="5000"
                class="h-8 w-20 border border-slate-400 px-1.5"
              />
            </td>
            <td class="px-2">
              <input
                v-model.number="props.modelValue[ch.key].minAmountIdr"
                type="number"
                min="0"
                class="h-8 w-24 border border-slate-400 px-1.5"
              />
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>
