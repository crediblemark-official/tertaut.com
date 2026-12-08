<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { apiJson, extractApiError } from "../../lib/api";
import CouponCatalogSection from "./pricing/CouponCatalogSection.vue";

const props = defineProps<{
  appId: string;
}>();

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
    emit("toast", extractApiError(e?.message, "Gagal memuat daftar kupon"), "error");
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
