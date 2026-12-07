<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { apiJson, copyText, extractApiError, formatCurrency } from "../../lib/api";

const props = defineProps<{
  appId: string;
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
}>();

const prices = ref<any[]>([]);
const coupons = ref<any[]>([]);
const loading = ref(false);

// Create Plan Form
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

// Create Coupon Form
const couponCode = ref("");
const discountType = ref<"percent" | "fixed">("percent");
const discountValue = ref(20);
const maxRedemptions = ref<number | undefined>(undefined);
const expiresInDays = ref<number | undefined>(undefined);
const savingCoupon = ref(false);

const modelLabels: Record<string, string> = {
  one_time: "One-Time / Perpetual",
  subscription: "Subscription",
  perpetual_maintenance: "Perpetual + Maintenance",
  credit_pack: "Credit Pack",
  pwyw: "Pay-What-You-Want",
};

async function loadAll() {
  loading.value = true;
  try {
    const aid = encodeURIComponent(props.appId);
    const [pRes, cRes] = await Promise.all([
      apiJson<any>(`/v1/products/${aid}/prices`),
      apiJson<any>(`/v1/products/${aid}/coupons`),
    ]);
    prices.value = pRes.prices || [];
    coupons.value = cRes.coupons || [];
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal memuat katalog harga"), "error");
  } finally {
    loading.value = false;
  }
}

watch(() => props.appId, loadAll);
onMounted(loadAll);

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
    await loadAll();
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
    await loadAll();
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menghapus paket"), "error");
  }
}

async function copyCheckoutLink(priceId: string) {
  const origin = typeof window !== "undefined" ? window.location.origin : "";
  const url = `${origin}/pay/?app=${encodeURIComponent(props.appId)}&price=${encodeURIComponent(priceId)}`;
  if (await copyText(url)) {
    emit("toast", "Link checkout paket disalin");
  }
}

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
    await loadAll();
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
    await loadAll();
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menghapus kupon"), "error");
  }
}
</script>

<template>
  <section class="space-y-8">
    <div class="border-b border-zinc-900/15 pb-4">
      <h2 class="text-base font-bold text-zinc-950">Katalog Paket Harga &amp; Kupon (PPP)</h2>
      <p class="mt-0.5 text-xs text-zinc-600">
        Buat beberapa paket per produk (One-Time, Subscription, Perpetual+Maintenance, Credit Pack,
        atau PWYW) lengkap dengan harga dual-currency IDR &amp; USD.
      </p>
    </div>

    <!-- Multi-Plan Prices -->
    <div class="grid gap-6 lg:grid-cols-12">
      <form @submit.prevent="createPlan" class="brutal-card space-y-3 p-5 lg:col-span-5">
        <h3 class="text-sm font-bold text-zinc-950">Tambah Paket Harga (SKU)</h3>

        <div>
          <label for="prc-name" class="mb-1 block text-xs font-semibold text-zinc-800">
            Nama Paket
          </label>
          <input
            id="prc-name"
            v-model="name"
            required
            placeholder="Misal: Solo Lifetime / Studio Floating"
            class="brutal-input"
          />
        </div>

        <div class="grid grid-cols-2 gap-2">
          <div>
            <label for="prc-model" class="mb-1 block text-xs font-semibold text-zinc-800">
              Model Harga
            </label>
            <select id="prc-model" v-model="pricingModel" class="brutal-input">
              <option value="one_time">One-Time</option>
              <option value="subscription">Subscription</option>
              <option value="perpetual_maintenance">Perpetual + Maint</option>
              <option value="credit_pack">Credit Pack</option>
              <option value="pwyw">Pay-What-You-Want</option>
            </select>
          </div>
          <div v-if="pricingModel === 'subscription'">
            <label for="prc-interval" class="mb-1 block text-xs font-semibold text-zinc-800">
              Interval
            </label>
            <select id="prc-interval" v-model="billingInterval" class="brutal-input">
              <option value="month">Bulanan</option>
              <option value="year">Tahunan</option>
            </select>
          </div>
          <div v-else>
            <label for="prc-seats" class="mb-1 block text-xs font-semibold text-zinc-800">
              Max Seats
            </label>
            <input
              id="prc-seats"
              v-model.number="maxSeats"
              type="number"
              min="1"
              class="brutal-input font-mono"
            />
          </div>
        </div>

        <div class="grid grid-cols-2 gap-2">
          <div>
            <label for="prc-idr" class="mb-1 block text-xs font-semibold text-zinc-800">
              Harga IDR (Rp)
            </label>
            <input
              id="prc-idr"
              v-model.number="amountIdr"
              type="number"
              min="0"
              class="brutal-input font-mono"
            />
          </div>
          <div>
            <label for="prc-usd" class="mb-1 block text-xs font-semibold text-zinc-800">
              Harga USD (cents)
            </label>
            <input
              id="prc-usd"
              v-model.number="amountUsdCents"
              type="number"
              min="0"
              class="brutal-input font-mono"
            />
          </div>
        </div>

        <div class="grid grid-cols-2 gap-2">
          <div>
            <label for="prc-lic" class="mb-1 block text-xs font-semibold text-zinc-800">
              Tipe Lisensi
            </label>
            <select id="prc-lic" v-model="licenseType" class="brutal-input font-mono">
              <option value="node_locked">node_locked</option>
              <option value="floating">floating</option>
              <option value="perpetual_fallback">perpetual_fallback</option>
              <option value="domain_bound">domain_bound</option>
            </select>
          </div>
          <div v-if="pricingModel === 'perpetual_maintenance'">
            <label for="prc-maint" class="mb-1 block text-xs font-semibold text-zinc-800">
              Maintenance (Hari)
            </label>
            <input
              id="prc-maint"
              v-model.number="maintenanceDays"
              type="number"
              min="1"
              class="brutal-input font-mono"
            />
          </div>
          <div v-else-if="pricingModel === 'credit_pack'">
            <label for="prc-cred" class="mb-1 block text-xs font-semibold text-zinc-800">
              Bonus Kredit
            </label>
            <input
              id="prc-cred"
              v-model.number="creditsGrant"
              type="number"
              min="1"
              class="brutal-input font-mono"
            />
          </div>
          <div v-else-if="pricingModel === 'pwyw'">
            <label for="prc-min" class="mb-1 block text-xs font-semibold text-zinc-800">
              Minimal IDR
            </label>
            <input
              id="prc-min"
              v-model.number="minAmountIdr"
              type="number"
              min="0"
              class="brutal-input font-mono"
            />
          </div>
        </div>

        <button type="submit" :disabled="savingPlan" class="brutal-btn w-full">
          {{ savingPlan ? "Menyimpan..." : "Simpan Paket Harga" }}
        </button>
      </form>

      <div class="brutal-card p-5 lg:col-span-7">
        <div class="mb-3 flex items-center justify-between">
          <h3 class="text-sm font-bold text-zinc-950">Daftar Paket ({{ prices.length }})</h3>
          <span v-if="loading" class="text-xs text-zinc-400">Memuat...</span>
        </div>
        <p v-if="prices.length === 0" class="text-xs text-zinc-500">
          Belum ada paket khusus. Checkout menggunakan harga default produk.
        </p>
        <div v-else class="divide-y divide-zinc-900/15 border border-zinc-900/20 text-xs">
          <div v-for="p in prices" :key="p.id" class="space-y-2 p-3.5">
            <div class="flex flex-wrap items-start justify-between gap-2">
              <div>
                <div class="flex items-center gap-2">
                  <span class="font-bold text-zinc-950">{{ p.name }}</span>
                  <span
                    class="border border-zinc-950 bg-amber-200 px-1.5 py-0.5 font-mono text-[10px] font-bold"
                  >
                    {{ modelLabels[p.pricingModel] || p.pricingModel }}
                  </span>
                </div>
                <div class="mt-1 font-mono text-zinc-600">
                  {{ formatCurrency(p.amountIdr, "IDR") }} ·
                  {{ formatCurrency(p.amountUsdCents, "USD") }} · {{ p.maxSeats }} seats ({{
                    p.licenseType
                  }})
                </div>
              </div>
              <div class="flex items-center gap-2">
                <button
                  type="button"
                  @click="copyCheckoutLink(p.id)"
                  class="brutal-btn-secondary min-h-[34px] px-2.5 py-1"
                >
                  Salin Link /pay
                </button>
                <button
                  type="button"
                  @click="deletePlan(p.id)"
                  class="font-semibold text-rose-600 hover:underline"
                >
                  Hapus
                </button>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Coupons -->
    <div class="grid gap-6 lg:grid-cols-12">
      <form @submit.prevent="createCoupon" class="brutal-card space-y-3 p-5 lg:col-span-5">
        <h3 class="text-sm font-bold text-zinc-950">Buat Kupon Diskon</h3>
        <input
          v-model="couponCode"
          required
          placeholder="LAUNCH30"
          class="brutal-input font-mono uppercase"
        />
        <div class="grid grid-cols-2 gap-2">
          <select v-model="discountType" class="brutal-input">
            <option value="percent">Persen (%)</option>
            <option value="fixed">Nominal Tetap</option>
          </select>
          <input
            v-model.number="discountValue"
            type="number"
            min="1"
            class="brutal-input font-mono"
          />
        </div>
        <div class="grid grid-cols-2 gap-2">
          <input
            v-model.number="maxRedemptions"
            type="number"
            min="1"
            placeholder="Maks klaim (opsional)"
            class="brutal-input font-mono"
          />
          <input
            v-model.number="expiresInDays"
            type="number"
            min="1"
            placeholder="Berlaku (hari, opsional)"
            class="brutal-input font-mono"
          />
        </div>
        <button type="submit" :disabled="savingCoupon" class="brutal-btn-amber w-full">
          {{ savingCoupon ? "Menyimpan..." : "Buat Kupon" }}
        </button>
      </form>

      <div class="brutal-card p-5 lg:col-span-7">
        <h3 class="mb-3 text-sm font-bold text-zinc-950">Kupon Aktif ({{ coupons.length }})</h3>
        <p v-if="coupons.length === 0" class="text-xs text-zinc-500">Belum ada kupon diskon.</p>
        <div v-else class="divide-y divide-zinc-900/15 border border-zinc-900/20 text-xs">
          <div
            v-for="c in coupons"
            :key="c.id"
            class="flex items-center justify-between gap-2 px-3.5 py-2.5"
          >
            <div>
              <span class="font-mono font-bold text-zinc-950">{{ c.code }}</span>
              <span class="ml-2 text-zinc-600">
                {{
                  c.discountType === "percent"
                    ? `${c.discountValue}% OFF`
                    : `${c.discountValue} OFF`
                }}
              </span>
              <span class="ml-2 font-mono text-[11px] text-zinc-500">
                ({{ c.redeemedCount }}/{{ c.maxRedemptions ?? "∞" }} dipakai)
              </span>
            </div>
            <button
              type="button"
              @click="deleteCoupon(c.id)"
              class="font-semibold text-rose-600 hover:underline"
            >
              Hapus
            </button>
          </div>
        </div>
      </div>
    </div>
  </section>
</template>
