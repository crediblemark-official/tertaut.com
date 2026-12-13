<script setup lang="ts">
import { ref } from "vue";
import { apiJson, extractApiError, formatTableDate } from "../../../lib/api";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";
import BottomSheet from "../../common/BottomSheet.vue";

const showModal = ref(false);

const props = defineProps<{
  appId: string;
  coupons: any[];
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  reload: [];
}>();

const couponCode = ref("");
const discountType = ref<"percent" | "fixed">("percent");
const discountValue = ref(20);
const maxRedemptions = ref<number | undefined>(undefined);
const expiresInDays = ref<number | undefined>(undefined);
const savingCoupon = ref(false);

async function createCoupon() {
  if (!couponCode.value.trim()) return;
  savingCoupon.value = true;
  try {
    await apiJson(`/v1/products/${encodeURIComponent(props.appId)}/coupons`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        code: couponCode.value.trim().toUpperCase(),
        discountType: discountType.value,
        discountValue: discountValue.value,
        maxRedemptions:
          maxRedemptions.value && maxRedemptions.value > 0 ? maxRedemptions.value : undefined,
        expiresInDays:
          expiresInDays.value && expiresInDays.value > 0 ? expiresInDays.value : undefined,
      }),
    });
    couponCode.value = "";
    emit("toast", "Kupon diskon dibuat");
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal membuat kupon"), "error");
  } finally {
    savingCoupon.value = false;
  }
}

async function deleteCoupon(couponId: string) {
  try {
    await apiJson(
      `/v1/products/${encodeURIComponent(props.appId)}/coupons/${encodeURIComponent(couponId)}`,
      { method: "DELETE" }
    );
    emit("toast", "Kupon dihapus");
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menghapus kupon"), "error");
  }
}
</script>

<template>
  <div class="bg-surface">
    <div
      class="flex flex-nowrap items-center justify-between gap-2 overflow-x-auto whitespace-nowrap border-b border-slate-950 bg-slate-50 px-4 py-2 lg:px-5"
    >
      <div class="flex min-w-0 items-center gap-2.5">
        <h3 class="truncate font-mono text-xs font-extrabold uppercase text-slate-950">
          Kupon Aktif ({{ coupons.length }})
        </h3>
        <AppBadge tone="success" class="hidden shrink-0 sm:inline-flex">PROMO / PPP</AppBadge>
      </div>
      <AppButton size="sm" variant="accent" class="shrink-0" @click="showModal = true"
        >+ Buat Kupon</AppButton
      >
    </div>

    <div class="overflow-x-auto">
      <table class="w-full border-collapse text-left">
        <thead>
          <tr
            class="h-10 border-b border-slate-950 bg-slate-50 font-mono text-[11px] uppercase text-slate-600"
          >
            <th class="px-4 lg:px-5">Kode</th>
            <th class="px-4 lg:px-5">Potongan</th>
            <th class="px-4 lg:px-5">Pemakaian</th>
            <th class="px-4 lg:px-5">Tanggal</th>
            <th class="px-4 text-right lg:px-5">Aksi</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-slate-200 text-xs">
          <tr v-if="coupons.length === 0">
            <td colspan="5" class="py-10 text-center text-slate-600">Belum ada kupon diskon.</td>
          </tr>
          <tr v-for="c in coupons" :key="c.id" class="h-12 hover:bg-slate-50">
            <td class="px-4 lg:px-5">
              <AppBadge variant="signal" tone="warning">{{ c.code }}</AppBadge>
            </td>
            <td class="px-4 font-mono font-semibold text-slate-900 lg:px-5">
              {{
                c.discountType === "percent" ? `${c.discountValue}% OFF` : `${c.discountValue} OFF`
              }}
            </td>
            <td class="px-4 font-mono tabular-nums text-slate-600 lg:px-5">
              {{ c.redeemedCount }} / {{ c.maxRedemptions ?? "∞" }}
            </td>
            <td class="px-4 font-mono text-[11px] whitespace-nowrap text-slate-600 lg:px-5">
              {{ formatTableDate(c.createdAt) }}
            </td>
            <td class="px-4 text-right lg:px-5">
              <AppButton variant="ghost" size="sm" @click="deleteCoupon(c.id)"
                ><span class="text-rose-700">Hapus</span></AppButton
              >
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <BottomSheet
      :open="showModal"
      title="Buat Kupon Diskon"
      maxWidth="lg"
      @close="showModal = false"
    >
      <form
        @submit.prevent="createCoupon().then(() => (showModal = false))"
        class="space-y-4 p-5 text-sm"
      >
        <AppInput
          id="cpn-code"
          v-model="couponCode"
          label="Kode Kupon"
          placeholder="LAUNCH30"
          mono
          required
        />
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <div class="space-y-1.5">
            <label
              for="cpn-type"
              class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
              >Tipe</label
            >
            <select
              id="cpn-type"
              v-model="discountType"
              class="h-[44px] w-full rounded-none border-2 border-slate-950 bg-surface px-3 text-xs font-medium text-slate-950"
            >
              <option value="percent">Persen (%)</option>
              <option value="fixed">Nominal Tetap</option>
            </select>
          </div>
          <AppInput id="cpn-val" v-model="discountValue" type="number" label="Nilai Diskon" mono />
        </div>
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <AppInput
            id="cpn-max"
            :modelValue="maxRedemptions ?? ''"
            @update:modelValue="(v) => (maxRedemptions = v ? Number(v) : undefined)"
            type="number"
            label="Maksimal Klaim"
            placeholder="Opsional"
            mono
          />
          <AppInput
            id="cpn-exp"
            :modelValue="expiresInDays ?? ''"
            @update:modelValue="(v) => (expiresInDays = v ? Number(v) : undefined)"
            type="number"
            label="Berlaku (Hari)"
            placeholder="Opsional"
            mono
          />
        </div>
        <div class="flex justify-end gap-2 pt-2">
          <AppButton variant="secondary" @click="showModal = false">Batal</AppButton>
          <AppButton type="submit" variant="accent" :loading="savingCoupon">Buat Kupon</AppButton>
        </div>
      </form>
    </BottomSheet>
  </div>
</template>
