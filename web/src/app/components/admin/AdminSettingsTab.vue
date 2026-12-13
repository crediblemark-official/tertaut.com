<script setup lang="ts">
import { ref, watch } from "vue";
import { DEFAULT_XENDIT_FEE_SCHEDULE, type XenditFeeSchedule } from "../../lib/xenditFeeTypes";
import AppButton from "../common/AppButton.vue";
import AppInput from "../common/AppInput.vue";
import AdminXenditFeeTable from "./AdminXenditFeeTable.vue";

const props = defineProps<{
  settings: {
    morFeeBps: number;
    minPayoutIdr: number;
    autoHoldFlaggedPayout: boolean;
    xenditFeeSchedule?: XenditFeeSchedule;
  };
  saving: boolean;
}>();

const emit = defineEmits<{
  save: [
    payload: {
      morFeeBps: number;
      minPayoutIdr: number;
      autoHoldFlaggedPayout: boolean;
      xenditFeeSchedule: XenditFeeSchedule;
    },
  ];
}>();

const morFeeBps = ref(props.settings.morFeeBps);
const minPayoutIdr = ref(props.settings.minPayoutIdr);
const autoHoldFlaggedPayout = ref(props.settings.autoHoldFlaggedPayout);
const xenditFeeSchedule = ref<XenditFeeSchedule>(
  structuredClone(props.settings.xenditFeeSchedule || DEFAULT_XENDIT_FEE_SCHEDULE)
);

watch(
  () => props.settings,
  (next) => {
    morFeeBps.value = next.morFeeBps;
    minPayoutIdr.value = next.minPayoutIdr;
    autoHoldFlaggedPayout.value = next.autoHoldFlaggedPayout;
    xenditFeeSchedule.value = structuredClone(
      next.xenditFeeSchedule || DEFAULT_XENDIT_FEE_SCHEDULE
    );
  },
  { deep: true }
);

function onSubmit() {
  emit("save", {
    morFeeBps: Number(morFeeBps.value) || 0,
    minPayoutIdr: Number(minPayoutIdr.value) || 0,
    autoHoldFlaggedPayout: Boolean(autoHoldFlaggedPayout.value),
    xenditFeeSchedule: xenditFeeSchedule.value,
  });
}
</script>

<template>
  <section class="bg-slate-100/60 p-4 lg:p-6">
    <form
      @submit.prevent="onSubmit"
      class="max-w-4xl space-y-5 border-2 border-slate-950 bg-surface p-5 wa-cta-offset"
    >
      <div>
        <h2 class="text-sm font-extrabold uppercase tracking-wider text-slate-950">
          Konfigurasi Platform Global
        </h2>
        <p class="mt-1 text-xs text-slate-600">
          Parameter bisnis global untuk fee MoR, skema biaya channel Xendit, batas minimum
          penarikan, dan penahanan otomatis akun berisiko.
        </p>
      </div>

      <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <AppInput
          id="adm-fee-bps"
          v-model="morFeeBps"
          type="number"
          label="Fee MoR Tier Free (Basis Points, 300 = 3%)"
          mono
        />
        <AppInput
          id="adm-min-payout"
          v-model="minPayoutIdr"
          type="number"
          label="Minimum Payout (IDR)"
          mono
        />
      </div>

      <label
        class="flex cursor-pointer items-center justify-between gap-3 border-2 border-slate-950 bg-slate-50 px-4 py-3 text-xs font-bold text-slate-950"
      >
        <span>Tahan otomatis pencairan untuk akun berstatus UNDER_REVIEW / SUSPENDED</span>
        <input v-model="autoHoldFlaggedPayout" type="checkbox" class="h-4 w-4 accent-slate-950" />
      </label>

      <AdminXenditFeeTable v-model="xenditFeeSchedule" />

      <div class="flex justify-end">
        <AppButton type="submit" variant="accent" :loading="saving">Simpan Pengaturan</AppButton>
      </div>
    </form>
  </section>
</template>
