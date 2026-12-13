<script setup lang="ts">
import { ref } from "vue";
import { formatTableDate } from "../../lib/api";
import AppBadge from "../common/AppBadge.vue";
import AppButton from "../common/AppButton.vue";
import AppInput from "../common/AppInput.vue";

defineProps<{
  coupons: any[];
  busyId: string | null;
}>();

const emit = defineEmits<{
  create: [
    payload: { code: string; discountType: string; discountValue: number; maxRedemptions?: number },
  ];
  remove: [id: string];
}>();

const code = ref("");
const discountType = ref("percent");
const discountValue = ref(20);
const maxRedemptions = ref("");

function onSubmit() {
  if (!code.value.trim()) return;
  emit("create", {
    code: code.value.trim().toUpperCase(),
    discountType: discountType.value,
    discountValue: Number(discountValue.value) || 10,
    maxRedemptions: maxRedemptions.value.trim() ? Number(maxRedemptions.value) : undefined,
  });
  code.value = "";
  maxRedemptions.value = "";
}
</script>

<template>
  <section class="space-y-4 bg-slate-100/60 p-4 lg:p-6">
    <form
      @submit.prevent="onSubmit"
      class="grid grid-cols-1 items-end gap-3 border-2 border-slate-950 bg-surface p-4 sm:grid-cols-2 lg:grid-cols-5 wa-cta-offset"
    >
      <AppInput
        id="pc-code"
        v-model="code"
        label="Kode Promo"
        placeholder="LAUNCH25"
        mono
        required
      />
      <div class="space-y-1.5">
        <label
          for="pc-type"
          class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
          >Tipe</label
        >
        <select
          id="pc-type"
          v-model="discountType"
          class="h-[44px] w-full rounded-none border-2 border-slate-950 bg-surface px-3 text-xs font-bold"
        >
          <option value="percent">Persen (%)</option>
          <option value="fixed">Potongan (USD cents)</option>
        </select>
      </div>
      <AppInput id="pc-val" v-model="discountValue" type="number" label="Nilai" mono />
      <AppInput
        id="pc-max"
        v-model="maxRedemptions"
        type="number"
        label="Kuota (Opsional)"
        placeholder="100"
        mono
      />
      <AppButton type="submit" variant="accent" :loading="busyId === 'create_coupon'"
        >Buat Kupon</AppButton
      >
    </form>

    <div class="overflow-x-auto border-2 border-slate-950 bg-surface">
      <table class="w-full border-collapse text-left">
        <thead>
          <tr
            class="h-10 border-b border-slate-950 bg-slate-50 font-mono text-[11px] uppercase tracking-wider text-slate-600"
          >
            <th class="px-4 lg:px-5">Kode</th>
            <th class="px-4 lg:px-5">Diskon</th>
            <th class="px-4 lg:px-5">Pemakaian</th>
            <th class="px-4 lg:px-5">Status</th>
            <th class="px-4 lg:px-5">Tanggal</th>
            <th class="px-4 text-right lg:px-5">Aksi</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-slate-200 text-xs">
          <tr v-if="coupons.length === 0">
            <td colspan="6" class="py-10 text-center text-slate-600">
              Belum ada kupon promo SaaS.
            </td>
          </tr>
          <tr v-for="c in coupons" :key="c.id" class="h-12 hover:bg-slate-50">
            <td class="px-4 font-mono font-extrabold text-slate-950 lg:px-5">{{ c.code }}</td>
            <td class="px-4 font-mono lg:px-5">
              {{
                c.discountType === "percent" ? `${c.discountValue}%` : `${c.discountValue} cents`
              }}
            </td>
            <td class="px-4 font-mono tabular-nums lg:px-5">
              {{ c.redeemedCount }} / {{ c.maxRedemptions ?? "∞" }}
            </td>
            <td class="px-4 lg:px-5">
              <AppBadge variant="signal" :tone="c.active ? 'success' : 'neutral'">
                {{ c.active ? "AKTIF" : "NONAKTIF" }}
              </AppBadge>
            </td>
            <td class="px-4 font-mono text-[11px] whitespace-nowrap text-slate-600 lg:px-5">
              {{ formatTableDate(c.createdAt) }}
            </td>
            <td class="px-4 text-right lg:px-5">
              <button
                type="button"
                :disabled="busyId === c.id"
                @click="emit('remove', c.id)"
                class="border-2 border-slate-950 bg-rose-50 px-2.5 py-1 text-[11px] font-bold text-rose-800 hover:bg-rose-100"
              >
                Hapus
              </button>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </section>
</template>
