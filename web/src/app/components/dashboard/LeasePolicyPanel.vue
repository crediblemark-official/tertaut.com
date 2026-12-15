<script setup lang="ts">
import { ref, watch } from "vue";
import { useI18n } from "../../composables/useI18n";
import { apiJson, extractApiError } from "../../lib/api";
import AppButton from "../common/AppButton.vue";
import AppInput from "../common/AppInput.vue";

const props = defineProps<{
  product: any;
}>();

const { t } = useI18n();
const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  refresh: [];
}>();

const leaseTtlPolicy = ref(props.product?.leaseTtlPolicy || "sync_subscription");
const leaseMaxDays = ref(Number(props.product?.leaseMaxDays || 7));
const saving = ref(false);

watch(
  () => props.product,
  (p) => {
    if (!p) return;
    leaseTtlPolicy.value = p.leaseTtlPolicy || "sync_subscription";
    leaseMaxDays.value = Number(p.leaseMaxDays || 7);
  }
);

async function savePolicy() {
  saving.value = true;
  try {
    await apiJson(`/v1/products/${encodeURIComponent(props.product.id)}`, {
      method: "PATCH",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        leaseTtlPolicy: leaseTtlPolicy.value,
        leaseMaxDays: Number(leaseMaxDays.value) || 7,
      }),
    });
    emit("toast", t("leasePolicy.saved"), "success");
    emit("refresh");
  } catch (err) {
    emit("toast", extractApiError(err, t("leasePolicy.saveFail")), "error");
  } finally {
    saving.value = false;
  }
}
</script>

<template>
  <form @submit.prevent="savePolicy" class="max-w-2xl space-y-5 p-4 lg:p-6">
    <div>
      <h2 class="text-sm font-bold text-slate-950">{{ t("leasePolicy.title") }}</h2>
      <p class="mt-0.5 text-xs text-slate-500">
        {{ t("leasePolicy.subtitle") }}
      </p>
    </div>

    <div class="space-y-3 border-2 border-slate-950 bg-surface p-4 text-xs wa-cta-offset">
      <label class="flex items-start gap-2.5">
        <input v-model="leaseTtlPolicy" type="radio" value="sync_subscription" class="mt-0.5" />
        <div>
          <p class="font-bold text-slate-950">{{ t("leasePolicy.syncTitle") }}</p>
          <p class="text-slate-500">
            {{ t("leasePolicy.syncDesc") }}
          </p>
        </div>
      </label>

      <label class="flex items-start gap-2.5">
        <input v-model="leaseTtlPolicy" type="radio" value="static" class="mt-0.5" />
        <div>
          <p class="font-bold text-slate-950">{{ t("leasePolicy.staticTitle") }}</p>
          <p class="text-slate-500">
            {{ t("leasePolicy.staticDesc") }}
          </p>
        </div>
      </label>
    </div>

    <AppInput
      v-if="leaseTtlPolicy === 'sync_subscription'"
      id="lease-max-days"
      v-model="leaseMaxDays"
      type="number"
      :label="t('leasePolicy.maxDaysLabel')"
      mono
    />

    <AppButton type="submit" variant="accent" size="sm" :loading="saving">
      {{ t("leasePolicy.saveBtn") }}
    </AppButton>
  </form>
</template>
