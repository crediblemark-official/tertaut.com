<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { useI18n } from "../../composables/useI18n";
import { apiJson, extractApiError } from "../../lib/api";
import CouponCatalogSection from "./pricing/CouponCatalogSection.vue";

const props = defineProps<{
  appId: string;
}>();

const { t } = useI18n();
const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
}>();

const coupons = ref<any[]>([]);
const loading = ref(false);

async function loadCoupons() {
  loading.value = true;
  try {
    const aid = encodeURIComponent(props.appId);
    const cRes = await apiJson<any>(`/v1/products/${aid}/coupons`);
    coupons.value = cRes.coupons || [];
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("pricing.couponsLoadFail")), "error");
  } finally {
    loading.value = false;
  }
}

watch(() => props.appId, loadCoupons);
onMounted(loadCoupons);
</script>

<template>
  <section class="bg-slate-100/60">
    <CouponCatalogSection
      :appId="appId"
      :coupons="coupons"
      @toast="(m, v) => emit('toast', m, v)"
      @reload="loadCoupons"
    />
  </section>
</template>
