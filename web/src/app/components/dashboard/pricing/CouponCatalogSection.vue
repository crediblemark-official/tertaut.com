<script setup lang="ts">
import { ref } from "vue";
import { apiJson, extractApiError } from "../../../lib/api";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";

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
  <div class="grid grid-cols-1 gap-6 bg-slate-100/60 p-4 lg:grid-cols-12 lg:p-6">
    <form
      @submit.prevent="createCoupon"
      class="space-y-4 border-2 border-slate-950 bg-surface p-5 wa-cta-offset lg:col-span-5"
    >
      <div class="flex items-center justify-between gap-2">
        <div>
          <h3 class="text-sm font-bold text-slate-950">Buat Kupon Diskon</h3>
          <p class="text-xs text-slate-600">Kode promo persentase atau potongan tetap.</p>
        </div>
        <AppBadge tone="success">PROMO / PPP</AppBadge>
      </div>

      <AppInput
        id="cpn-code"
        v-model="couponCode"
        label="Kode Kupon"
        placeholder="LAUNCH30"
        mono
        required
      />

      <div class="grid grid-cols-2 gap-3">
        <div class="space-y-1.5">
          <label for="cpn-type" class="block text-xs font-semibold text-slate-700">Tipe</label>
          <select
            id="cpn-type"
            v-model="discountType"
            class="min-h-[44px] w-full rounded-none border border-[1.5px] border-slate-950 bg-surface px-3 text-sm text-slate-950 focus:border-amber-600 focus:outline-none"
          >
            <option value="percent">Persen (%)</option>
            <option value="fixed">Nominal Tetap</option>
          </select>
        </div>
        <AppInput id="cpn-val" v-model="discountValue" type="number" label="Nilai Diskon" mono />
      </div>

      <div class="grid grid-cols-2 gap-3">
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

      <AppButton type="submit" variant="accent" block :loading="savingCoupon">Buat Kupon</AppButton>
    </form>

    <div class="border-2 border-slate-950 bg-surface p-5 wa-cta-offset lg:col-span-7">
      <div class="mb-4">
        <h3 class="text-sm font-bold text-slate-950">Kupon Aktif ({{ coupons.length }})</h3>
        <p class="text-xs text-slate-600">
          Divalidasi server-side lewat <code class="font-mono">/v1/checkout/validate-coupon</code>.
        </p>
      </div>

      <div
        v-if="coupons.length === 0"
        class="rounded-none border border-[1.5px] border-dashed border-slate-950 bg-slate-50 p-6 text-center text-xs text-slate-600"
      >
        <p class="font-semibold text-slate-900">Belum ada kupon diskon</p>
        <p class="mt-1">Buat kode promo untuk diskon peluncuran atau PPP.</p>
      </div>

      <div v-else class="overflow-x-auto border-2 border-slate-950">
        <table class="w-full text-left text-xs">
          <thead
            class="border-b-2 border-slate-950 bg-slate-100 font-mono text-[11px] font-extrabold uppercase text-slate-950"
          >
            <tr>
              <th class="px-3.5 py-2.5">Kode</th>
              <th class="px-3.5 py-2.5">Potongan</th>
              <th class="px-3.5 py-2.5">Pemakaian</th>
              <th class="px-3.5 py-2.5 text-right">Aksi</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-200">
            <tr v-for="c in coupons" :key="c.id" class="hover:bg-amber-50/40">
              <td class="px-3.5 py-2.5">
                <AppBadge variant="signal" tone="warning">{{ c.code }}</AppBadge>
              </td>
              <td class="px-3.5 py-2.5 font-mono font-semibold text-slate-900">
                {{
                  c.discountType === "percent"
                    ? `${c.discountValue}% OFF`
                    : `${c.discountValue} OFF`
                }}
              </td>
              <td class="px-3.5 py-2.5 font-mono tabular-nums text-slate-600">
                {{ c.redeemedCount }} / {{ c.maxRedemptions ?? "∞" }}
              </td>
              <td class="px-3.5 py-2.5 text-right">
                <AppButton variant="ghost" size="sm" @click="deleteCoupon(c.id)">
                  <span class="text-rose-700">Hapus</span>
                </AppButton>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </div>
</template>
