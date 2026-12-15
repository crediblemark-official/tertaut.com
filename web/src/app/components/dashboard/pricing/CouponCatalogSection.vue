<script setup lang="ts">
import { ref } from "vue";
import { useI18n } from "../../../composables/useI18n";
import { apiJson, extractApiError, formatTableDate } from "../../../lib/api";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";
import AppSelect from "../../common/AppSelect.vue";
import BottomSheet from "../../common/BottomSheet.vue";

const { t } = useI18n();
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
    emit("toast", t("couponCatalog.created"));
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("couponCatalog.createFail")), "error");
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
    emit("toast", t("couponCatalog.deleted"));
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("couponCatalog.deleteFail")), "error");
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
          {{ t("couponCatalog.title", { count: coupons.length }) }}
        </h3>
        <AppBadge tone="success" class="hidden shrink-0 sm:inline-flex">PROMO / PPP</AppBadge>
      </div>
      <AppButton size="sm" variant="accent" class="shrink-0" @click="showModal = true">
        {{ t("couponCatalog.addBtn") }}
      </AppButton>
    </div>

    <div class="overflow-x-auto">
      <table class="w-full border-collapse text-left">
        <thead>
          <tr
            class="h-10 border-b border-slate-950 bg-slate-50 font-mono text-[11px] uppercase text-slate-600"
          >
            <th class="px-4 lg:px-5">{{ t("couponCatalog.colCode") }}</th>
            <th class="px-4 lg:px-5">{{ t("couponCatalog.colDiscount") }}</th>
            <th class="px-4 lg:px-5">{{ t("couponCatalog.colUsage") }}</th>
            <th class="px-4 lg:px-5">{{ t("couponCatalog.colDate") }}</th>
            <th class="px-4 text-right lg:px-5">{{ t("couponCatalog.colAction") }}</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-slate-200 text-xs">
          <tr v-if="coupons.length === 0">
            <td colspan="5" class="py-10 text-center text-slate-600">
              {{ t("couponCatalog.empty") }}
            </td>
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
              <AppButton variant="ghost" size="sm" @click="deleteCoupon(c.id)">
                <span class="text-rose-700">{{ t("couponCatalog.deleteBtn") }}</span>
              </AppButton>
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <BottomSheet
      :open="showModal"
      :title="t('couponCatalog.modalTitle')"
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
          :label="t('couponCatalog.codeLabel')"
          placeholder="LAUNCH30"
          mono
          required
        />
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <AppSelect id="cpn-type" v-model="discountType" :label="t('couponCatalog.typeLabel')">
            <option value="percent">{{ t("couponCatalog.percentOpt") }}</option>
            <option value="fixed">{{ t("couponCatalog.fixedOpt") }}</option>
          </AppSelect>
          <AppInput
            id="cpn-val"
            v-model="discountValue"
            type="number"
            :label="t('couponCatalog.valueLabel')"
            mono
          />
        </div>
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <AppInput
            id="cpn-max"
            :modelValue="maxRedemptions ?? ''"
            @update:modelValue="(v) => (maxRedemptions = v ? Number(v) : undefined)"
            type="number"
            :label="t('couponCatalog.maxLabel')"
            :placeholder="t('couponCatalog.optPlaceholder')"
            mono
          />
          <AppInput
            id="cpn-exp"
            :modelValue="expiresInDays ?? ''"
            @update:modelValue="(v) => (expiresInDays = v ? Number(v) : undefined)"
            type="number"
            :label="t('couponCatalog.expLabel')"
            :placeholder="t('couponCatalog.optPlaceholder')"
            mono
          />
        </div>
        <div class="flex justify-end gap-2 pt-2">
          <AppButton variant="secondary" @click="showModal = false">{{
            t("couponCatalog.cancel")
          }}</AppButton>
          <AppButton type="submit" variant="accent" :loading="savingCoupon">{{
            t("couponCatalog.submit")
          }}</AppButton>
        </div>
      </form>
    </BottomSheet>
  </div>
</template>
