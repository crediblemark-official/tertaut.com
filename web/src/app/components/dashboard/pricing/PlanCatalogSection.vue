<script setup lang="ts">
import { ref } from "vue";
import { useI18n } from "../../../composables/useI18n";
import { apiJson, copyText, extractApiError, formatCurrency } from "../../../lib/api";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import CreatePlanSheet from "./CreatePlanSheet.vue";

const { t } = useI18n();
const showModal = ref(false);

const props = defineProps<{
  appId: string;
  prices: any[];
  loading: boolean;
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  reload: [];
}>();

const modelLabels: Record<string, string> = {
  one_time: "One-Time",
  subscription: "Subscription",
  perpetual_maintenance: "Perpetual + Maint",
  credit_pack: "Credit Pack",
  pwyw: "Pay-What-You-Want",
};

async function deletePlan(priceId: string) {
  try {
    await apiJson(
      `/v1/products/${encodeURIComponent(props.appId)}/prices/${encodeURIComponent(priceId)}`,
      { method: "DELETE" }
    );
    emit("toast", t("planCatalog.deleted"));
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("planCatalog.deleteFail")), "error");
  }
}

async function copyCheckoutLink(priceId: string) {
  const origin = typeof window !== "undefined" ? window.location.origin : "";
  const url = `${origin}/pay/?app=${encodeURIComponent(props.appId)}&price=${encodeURIComponent(priceId)}`;
  if (await copyText(url)) emit("toast", t("planCatalog.linkCopied"));
}
</script>

<template>
  <div class="bg-surface">
    <div
      class="flex flex-nowrap items-center justify-between gap-2 overflow-x-auto whitespace-nowrap border-b border-slate-950 bg-slate-50 px-4 py-2 lg:px-5"
    >
      <div class="flex min-w-0 items-center gap-2.5">
        <h3 class="truncate font-mono text-xs font-extrabold uppercase text-slate-950">
          {{ t("planCatalog.title", { count: prices.length }) }}
        </h3>
        <span v-if="loading" class="shrink-0 font-mono text-xs text-slate-600">{{
          t("planCatalog.loading")
        }}</span>
      </div>
      <AppButton size="sm" variant="accent" class="shrink-0" @click="showModal = true">
        {{ t("planCatalog.addBtn") }}
      </AppButton>
    </div>

    <div class="p-4 lg:p-6">
      <div
        v-if="prices.length === 0"
        class="rounded-none border border-[1.5px] border-dashed border-slate-950 bg-slate-50 p-6 text-center text-xs text-slate-600"
      >
        <p class="font-semibold text-slate-900">{{ t("planCatalog.emptyTitle") }}</p>
        <p class="mt-1">{{ t("planCatalog.emptySub") }}</p>
      </div>

      <ul
        v-else
        class="divide-y divide-slate-200 border-2 border-slate-950 bg-surface text-xs wa-cta-offset"
      >
        <li
          v-for="p in prices"
          :key="p.id"
          class="flex flex-wrap items-center justify-between gap-3 px-4 py-3.5"
        >
          <div class="min-w-0 space-y-1">
            <div class="flex flex-wrap items-center gap-2">
              <span class="text-sm font-bold text-slate-950">{{ p.name }}</span>
              <AppBadge tone="warning">{{
                modelLabels[p.pricingModel] || p.pricingModel
              }}</AppBadge>
            </div>
            <div class="flex flex-wrap items-center gap-2 font-mono text-slate-700">
              <span class="font-bold text-slate-950">{{ formatCurrency(p.amountIdr, "IDR") }}</span>
              <span>/</span>
              <span>{{ formatCurrency(p.amountUsdCents, "USD") }}</span>
              <span>·</span>
              <span>{{ p.maxSeats }} seats · {{ p.licenseType }}</span>
            </div>
          </div>
          <div class="flex shrink-0 items-center gap-2">
            <AppButton variant="secondary" size="sm" @click="copyCheckoutLink(p.id)">
              {{ t("planCatalog.copyLink") }}
            </AppButton>
            <AppButton variant="ghost" size="sm" @click="deletePlan(p.id)">
              <span class="text-rose-700">{{ t("planCatalog.deleteBtn") }}</span>
            </AppButton>
          </div>
        </li>
      </ul>
    </div>

    <CreatePlanSheet
      :open="showModal"
      :appId="appId"
      @close="showModal = false"
      @created="emit('reload')"
      @toast="(m, v) => emit('toast', m, v)"
    />
  </div>
</template>
