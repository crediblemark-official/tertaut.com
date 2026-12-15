<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useI18n } from "../../composables/useI18n";
import { apiJson, copyText, extractApiError } from "../../lib/api";
import AppIcon from "../AppIcon.vue";
import AppButton from "../common/AppButton.vue";
import KpiStatCard from "../common/KpiStatCard.vue";
import PlanCatalogSection from "./pricing/PlanCatalogSection.vue";

const props = defineProps<{
  appId: string;
  useManagedPayment?: boolean;
}>();

const { t } = useI18n();
const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  refresh: [];
}>();

const prices = ref<any[]>([]);
const loading = ref(false);
const togglingCheckout = ref(false);
const checkoutSource = computed(() => (props.useManagedPayment ? "managed_payment" : "none"));
const s2sSnippet = computed(
  () => `// Panggil di webhook handler Stripe / Polar.sh / Paddle Anda:
const lic = await tertaut.s2s.licenses.issue({
  appId: "${props.appId}",
  customerEmail: buyerEmail,
  seats: 3,
});`
);

async function copyS2sSnippet() {
  if (await copyText(s2sSnippet.value)) {
    emit("toast", t("pricing.snippetCopied"));
  }
}

async function setCheckoutManaged(enable: boolean) {
  togglingCheckout.value = true;
  try {
    await apiJson(`/v1/products/${encodeURIComponent(props.appId)}`, {
      method: "PATCH",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ useManagedPayment: enable }),
    });
    emit("toast", enable ? t("pricing.mpEnabled") : t("pricing.mpDisabled"), "success");
    emit("refresh");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("pricing.toggleFail")), "error");
  } finally {
    togglingCheckout.value = false;
  }
}
const idrCount = computed(() => prices.value.filter((p) => (p.currency || "IDR") === "IDR").length);
const usdCount = computed(() => prices.value.filter((p) => p.currency === "USD").length);
const recurringCount = computed(
  () =>
    prices.value.filter((p) => p.licenseType === "subscription" || Boolean(p.billingInterval))
      .length
);

async function loadAll() {
  loading.value = true;
  try {
    const aid = encodeURIComponent(props.appId);
    const pRes = await apiJson<any>(`/v1/products/${aid}/prices`);
    prices.value = pRes.prices || [];
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("pricing.loadFail")), "error");
  } finally {
    loading.value = false;
  }
}

watch(() => props.appId, loadAll);
onMounted(loadAll);
</script>

<template>
  <section class="divide-y-2 divide-slate-950 bg-slate-100/60">
    <!-- 4-Card Bento KPI Grid -->
    <div
      class="flex snap-x snap-mandatory scroll-pl-4 gap-3.5 overflow-x-auto bg-slate-100/80 p-4 sm:grid sm:grid-cols-2 sm:overflow-visible lg:grid-cols-4 lg:p-6"
    >
      <KpiStatCard
        :label="t('pricing.activeSku')"
        :value="prices.length"
        :hint="t('pricing.activeSkuHint')"
        snapMobile
      />
      <KpiStatCard
        :label="t('pricing.currencyCov')"
        :value="`${idrCount} IDR · ${usdCount} USD`"
        :hint="t('pricing.currencyHint')"
        snapMobile
      />
      <KpiStatCard
        :label="t('pricing.billingModel')"
        :value="`${recurringCount} / ${Math.max(0, prices.length - recurringCount)}`"
        :hint="t('pricing.billingHint')"
        snapMobile
      />

      <div
        v-if="checkoutSource === 'managed_payment'"
        class="flex min-h-[124px] min-w-[78%] shrink-0 snap-start flex-col justify-between gap-2 border-2 border-slate-950 bg-amber-300 p-4 wa-cta-offset sm:min-w-0"
      >
        <div>
          <div class="flex items-center justify-between gap-2">
            <span
              class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-950"
            >
              {{ t("pricing.checkoutMp") }}
            </span>
            <button
              type="button"
              :disabled="togglingCheckout"
              @click="setCheckoutManaged(false)"
              class="font-mono text-[10px] font-bold text-slate-800 underline hover:text-slate-950 disabled:opacity-50"
            >
              {{ t("pricing.disconnect") }}
            </button>
          </div>
          <p class="mt-1 truncate font-mono text-xs font-bold text-slate-900">
            /pay/?app={{ appId }}
          </p>
        </div>
        <a
          :href="`/pay/?app=${encodeURIComponent(appId)}`"
          target="_blank"
          rel="noopener noreferrer"
        >
          <AppButton block size="sm" variant="primary">
            <span>{{ t("pricing.openCheckout") }}</span>
            <AppIcon name="arrow-right" :size="14" />
          </AppButton>
        </a>
      </div>

      <div
        v-else
        class="flex min-h-[124px] min-w-[78%] shrink-0 snap-start flex-col justify-between gap-3 border-2 border-dashed border-slate-400 bg-surface p-4 sm:min-w-0"
      >
        <div>
          <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
            {{ t("pricing.byoTitle") }}
          </div>
          <p class="mt-1 text-xs text-slate-600">
            {{ t("pricing.byoDesc") }}
          </p>
        </div>
        <AppButton
          block
          size="sm"
          variant="secondary"
          :loading="togglingCheckout"
          @click="setCheckoutManaged(true)"
        >
          {{ t("pricing.enableMp") }}
        </AppButton>
      </div>
    </div>

    <div v-if="checkoutSource === 'none'" class="bg-surface px-4 py-4 lg:px-6">
      <div class="space-y-2.5 border-2 border-slate-950 bg-slate-50 p-3.5 text-xs">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <span
            class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-950"
          >
            {{ t("pricing.s2sTitle") }}
          </span>
          <a
            href="/docs/api/server-to-server/"
            target="_blank"
            rel="noopener noreferrer"
            class="font-mono text-[11px] font-bold text-amber-700 underline hover:text-slate-950"
          >
            {{ t("pricing.readS2sDocs") }}
          </a>
        </div>
        <p class="leading-relaxed text-slate-700">
          {{ t("pricing.s2sDesc") }}
          <code class="font-mono font-semibold text-slate-950">POST /v1/licenses/issue</code>:
        </p>
        <pre
          class="overflow-x-auto border border-slate-950 bg-slate-950 p-2.5 font-mono text-[11px] leading-relaxed text-slate-100"
        ><code>{{ s2sSnippet }}</code></pre>
        <div>
          <button
            type="button"
            @click="copyS2sSnippet"
            class="inline-flex min-h-[34px] items-center gap-1.5 border border-slate-950 bg-amber-300 px-2.5 py-1 font-mono text-[11px] font-bold text-slate-950 hover:bg-amber-200"
          >
            <AppIcon name="copy" :size="12" />
            <span>{{ t("pricing.copySnippet") }}</span>
          </button>
        </div>
      </div>
    </div>

    <PlanCatalogSection
      :appId="appId"
      :prices="prices"
      :loading="loading"
      @toast="(m, v) => emit('toast', m, v)"
      @reload="loadAll"
    />
  </section>
</template>
