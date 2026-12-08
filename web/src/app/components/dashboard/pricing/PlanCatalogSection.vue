<script setup lang="ts">
import { ref } from "vue";
import { apiJson, copyText, extractApiError, formatCurrency } from "../../../lib/api";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";

const props = defineProps<{
  appId: string;
  prices: any[];
  loading: boolean;
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  reload: [];
}>();

const name = ref("");
const pricingModel = ref<
  "one_time" | "subscription" | "perpetual_maintenance" | "credit_pack" | "pwyw"
>("one_time");
const billingInterval = ref<"month" | "year">("month");
const amountIdr = ref(299000);
const amountUsdCents = ref(1900);
const minAmountIdr = ref(50000);
const licenseType = ref("node_locked");
const maxSeats = ref(3);
const maintenanceDays = ref(365);
const creditsGrant = ref(1000);
const savingPlan = ref(false);

const modelLabels: Record<string, string> = {
  one_time: "One-Time",
  subscription: "Subscription",
  perpetual_maintenance: "Perpetual + Maint",
  credit_pack: "Credit Pack",
  pwyw: "Pay-What-You-Want",
};

async function createPlan() {
  if (!name.value.trim()) return;
  savingPlan.value = true;
  try {
    await apiJson(`/v1/products/${encodeURIComponent(props.appId)}/prices`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        name: name.value.trim(),
        pricingModel: pricingModel.value,
        billingInterval: pricingModel.value === "subscription" ? billingInterval.value : undefined,
        amountIdr: amountIdr.value,
        amountUsdCents: amountUsdCents.value,
        minAmountIdr: pricingModel.value === "pwyw" ? minAmountIdr.value : undefined,
        licenseType:
          pricingModel.value === "perpetual_maintenance" ? "perpetual_fallback" : licenseType.value,
        maxSeats: maxSeats.value,
        maintenanceDays:
          pricingModel.value === "perpetual_maintenance" ? maintenanceDays.value : undefined,
        creditsGrant: pricingModel.value === "credit_pack" ? creditsGrant.value : undefined,
      }),
    });
    name.value = "";
    emit("toast", "Paket harga ditambahkan");
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menambah paket harga"), "error");
  } finally {
    savingPlan.value = false;
  }
}

async function deletePlan(priceId: string) {
  try {
    await apiJson(
      `/v1/products/${encodeURIComponent(props.appId)}/prices/${encodeURIComponent(priceId)}`,
      { method: "DELETE" }
    );
    emit("toast", "Paket harga dihapus");
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menghapus paket"), "error");
  }
}

async function copyCheckoutLink(priceId: string) {
  const origin = typeof window !== "undefined" ? window.location.origin : "";
  const url = `${origin}/pay/?app=${encodeURIComponent(props.appId)}&price=${encodeURIComponent(priceId)}`;
  if (await copyText(url)) emit("toast", "Link checkout paket disalin");
}
</script>

<template>
  <div class="grid grid-cols-1 gap-6 bg-slate-100/60 p-4 lg:grid-cols-12 lg:p-6">
    <form
      @submit.prevent="createPlan"
      class="space-y-4 border-2 border-slate-950 bg-surface p-5 wa-cta-offset lg:col-span-5"
    >
      <div class="flex items-center justify-between gap-2">
        <div>
          <h3 class="text-sm font-bold text-slate-950">Tambah Paket Harga (SKU)</h3>
          <p class="text-xs text-slate-600">Atur model lisensi, seat, dan harga IDR/USD.</p>
        </div>
        <AppBadge tone="warning">DUAL-CURRENCY</AppBadge>
      </div>

      <AppInput
        id="prc-name"
        v-model="name"
        label="Nama Paket"
        placeholder="Solo Lifetime / Studio Floating"
        required
      />

      <div class="grid grid-cols-2 gap-3">
        <div class="space-y-1.5">
          <label for="prc-model" class="block text-xs font-semibold text-slate-700">Model</label>
          <select
            id="prc-model"
            v-model="pricingModel"
            class="min-h-[44px] w-full rounded-none border border-[1.5px] border-slate-950 bg-surface px-3 text-sm text-slate-950 focus:border-amber-600 focus:outline-none"
          >
            <option value="one_time">One-Time</option>
            <option value="subscription">Subscription</option>
            <option value="perpetual_maintenance">Perpetual + Maint</option>
            <option value="credit_pack">Credit Pack</option>
            <option value="pwyw">Pay-What-You-Want</option>
          </select>
        </div>
        <div v-if="pricingModel === 'subscription'" class="space-y-1.5">
          <label for="prc-interval" class="block text-xs font-semibold text-slate-700"
            >Interval</label
          >
          <select
            id="prc-interval"
            v-model="billingInterval"
            class="min-h-[44px] w-full rounded-none border border-[1.5px] border-slate-950 bg-surface px-3 text-sm text-slate-950 focus:border-amber-600 focus:outline-none"
          >
            <option value="month">Bulanan</option>
            <option value="year">Tahunan</option>
          </select>
        </div>
        <AppInput v-else id="prc-seats" v-model="maxSeats" type="number" label="Max Seats" mono />
      </div>

      <div class="grid grid-cols-2 gap-3">
        <AppInput id="prc-idr" v-model="amountIdr" type="number" label="Harga IDR (Rp)" mono />
        <AppInput
          id="prc-usd"
          v-model="amountUsdCents"
          type="number"
          label="Harga USD (cents)"
          mono
        />
      </div>

      <div class="grid grid-cols-2 gap-3">
        <div class="space-y-1.5">
          <label for="prc-lic" class="block text-xs font-semibold text-slate-700"
            >Tipe Lisensi</label
          >
          <select
            id="prc-lic"
            v-model="licenseType"
            class="min-h-[44px] w-full rounded-none border border-[1.5px] border-slate-950 bg-surface px-3 font-mono text-xs text-slate-950 focus:border-amber-600 focus:outline-none"
          >
            <option value="node_locked">node_locked</option>
            <option value="floating">floating</option>
            <option value="perpetual_fallback">perpetual_fallback</option>
            <option value="domain_bound">domain_bound</option>
          </select>
        </div>
        <AppInput
          v-if="pricingModel === 'perpetual_maintenance'"
          id="prc-maint"
          v-model="maintenanceDays"
          type="number"
          label="Maintenance (Hari)"
          mono
        />
        <AppInput
          v-else-if="pricingModel === 'credit_pack'"
          id="prc-cred"
          v-model="creditsGrant"
          type="number"
          label="Bonus Kredit"
          mono
        />
        <AppInput
          v-else-if="pricingModel === 'pwyw'"
          id="prc-min"
          v-model="minAmountIdr"
          type="number"
          label="Minimal IDR"
          mono
        />
      </div>

      <AppButton type="submit" block :loading="savingPlan">Simpan</AppButton>
    </form>

    <div class="border-2 border-slate-950 bg-surface p-5 wa-cta-offset lg:col-span-7">
      <div class="mb-4 flex items-center justify-between gap-2">
        <div>
          <h3 class="text-sm font-bold text-slate-950">Daftar Paket ({{ prices.length }})</h3>
          <p class="text-xs text-slate-600">Setiap paket memiliki tautan checkout langsung.</p>
        </div>
        <span v-if="loading" class="font-mono text-xs text-slate-600">Memuat...</span>
      </div>

      <div
        v-if="prices.length === 0"
        class="rounded-none border border-[1.5px] border-dashed border-slate-950 bg-slate-50 p-6 text-center text-xs text-slate-600"
      >
        <p class="font-semibold text-slate-900">Belum ada paket harga khusus</p>
        <p class="mt-1">Checkout saat ini memakai harga default produk.</p>
      </div>

      <ul v-else class="divide-y divide-slate-200 border-y-2 border-slate-950 text-xs">
        <li
          v-for="p in prices"
          :key="p.id"
          class="flex flex-wrap items-center justify-between gap-3 py-3.5"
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
            <AppButton variant="secondary" size="sm" @click="copyCheckoutLink(p.id)"
              >Salin Link</AppButton
            >
            <AppButton variant="ghost" size="sm" @click="deletePlan(p.id)">
              <span class="text-rose-700">Hapus</span>
            </AppButton>
          </div>
        </li>
      </ul>
    </div>
  </div>
</template>
