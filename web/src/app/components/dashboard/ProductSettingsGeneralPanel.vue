<script setup lang="ts">
import { ref, watch } from "vue";
import { useI18n } from "../../composables/useI18n";
import { apiJson, extractApiError } from "../../lib/api";
import AppIcon from "../AppIcon.vue";
import AppBadge from "../common/AppBadge.vue";
import AppButton from "../common/AppButton.vue";
import AppInput from "../common/AppInput.vue";
import AppSelect from "../common/AppSelect.vue";

const props = defineProps<{
  product: {
    id: string;
    name: string;
    slug: string;
    appType: string;
    priceCents: number;
    currency: string;
    useManagedPayment?: boolean;
  };
}>();

const { t } = useI18n();
const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  updated: [];
  deleted: [];
}>();

const name = ref(props.product.name);
const appType = ref(props.product.appType);
const priceCents = ref(props.product.priceCents ?? 299000);
const currency = ref(props.product.currency || "IDR");
const saving = ref(false);
const confirmDelete = ref(false);
const deleting = ref(false);

watch(
  () => props.product,
  (p) => {
    name.value = p.name;
    appType.value = p.appType;
    priceCents.value = p.priceCents ?? 299000;
    currency.value = p.currency || "IDR";
    confirmDelete.value = false;
  }
);

async function saveGeneral() {
  if (!name.value.trim()) return;
  saving.value = true;
  try {
    await apiJson(`/v1/products/${encodeURIComponent(props.product.id)}`, {
      method: "PATCH",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        name: name.value.trim(),
        appType: appType.value,
        priceCents: priceCents.value,
        currency: currency.value,
      }),
    });
    emit("toast", t("prodSettings.updated"));
    emit("updated");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("prodSettings.updateFail")), "error");
  } finally {
    saving.value = false;
  }
}

async function deleteProduct() {
  deleting.value = true;
  try {
    await apiJson(`/v1/products/${encodeURIComponent(props.product.id)}`, { method: "DELETE" });
    emit("toast", t("prodSettings.deleted"));
    emit("deleted");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("prodSettings.deleteFail")), "error");
  } finally {
    deleting.value = false;
    confirmDelete.value = false;
  }
}
</script>

<template>
  <div class="grid grid-cols-1 gap-6 bg-slate-100/60 p-4 lg:grid-cols-12 lg:p-6">
    <form
      @submit.prevent="saveGeneral"
      class="space-y-4 border-2 border-slate-950 bg-surface p-5 wa-cta-offset lg:col-span-7"
    >
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h2 class="flex items-center gap-2 text-sm font-bold text-slate-950">
            <AppIcon name="settings" :size="15" />
            <span>{{ t("prodSettings.title") }}</span>
          </h2>
          <p class="mt-0.5 font-mono text-xs text-slate-600">
            App ID: {{ product.id }} · Slug: {{ product.slug }}
          </p>
        </div>
        <AppBadge>{{ appType }}</AppBadge>
      </div>

      <AppInput id="gen-name" v-model="name" :label="t('prodSettings.nameLabel')" required />

      <AppSelect id="gen-type" v-model="appType" :label="t('prodSettings.typeLabel')">
        <option value="desktop_onprem">{{ t("prodSettings.typeDesktop") }}</option>
        <option value="saas_web">{{ t("prodSettings.typeSaas") }}</option>
      </AppSelect>

      <div class="grid gap-3 sm:grid-cols-2">
        <AppInput
          id="gen-price"
          v-model="priceCents"
          type="number"
          :label="t('prodSettings.priceLabel')"
          mono
        />
        <AppSelect id="gen-cur" v-model="currency" :label="t('prodSettings.currencyLabel')">
          <option value="IDR">IDR</option>
          <option value="USD">USD (cents)</option>
        </AppSelect>
      </div>

      <AppButton type="submit" :loading="saving">{{ t("prodSettings.saveBtn") }}</AppButton>
    </form>

    <section class="space-y-4 border-2 border-slate-950 bg-rose-50 p-5 wa-cta-offset lg:col-span-5">
      <div>
        <h3 class="flex items-center gap-2 text-sm font-bold text-rose-900">
          <AppIcon name="alert" :size="15" />
          <span>{{ t("prodSettings.dangerTitle") }}</span>
        </h3>
        <p class="mt-0.5 text-xs text-rose-800">{{ t("prodSettings.dangerSub") }}</p>
      </div>

      <p class="text-xs leading-relaxed text-slate-700">
        {{ t("prodSettings.dangerPrefix") }}
        <code class="font-mono font-bold text-slate-950">{{ product.name }}</code>
        {{ t("prodSettings.dangerSuffix") }}
      </p>

      <div
        v-if="confirmDelete"
        class="flex flex-wrap items-center gap-2 rounded-none border border-rose-200 bg-rose-50 p-3"
      >
        <AppButton variant="danger" size="sm" :loading="deleting" @click="deleteProduct">
          {{ t("prodSettings.confirmDelete") }}
        </AppButton>
        <AppButton variant="secondary" size="sm" @click="confirmDelete = false">
          {{ t("prodSettings.cancel") }}
        </AppButton>
      </div>
      <AppButton v-else variant="danger" block @click="confirmDelete = true">
        {{ t("prodSettings.deleteBtn") }}
      </AppButton>
    </section>
  </div>
</template>
