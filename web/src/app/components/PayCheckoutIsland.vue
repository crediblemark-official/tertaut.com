<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { apiJson, copyText, extractApiError, formatCurrency } from "../lib/api";

interface ProductPriceItem {
  id: string;
  name: string;
  pricingModel: string;
  billingInterval?: string | null;
  amountIdr: number;
  amountUsdCents: number;
  minAmountIdr?: number | null;
  licenseType: string;
  maxSeats: number;
  maintenanceDays?: number | null;
  creditsGrant?: number | null;
}

interface CheckoutProductMeta {
  appId: string;
  name: string;
  slug: string;
  priceCents: number;
  currency: string;
  sandboxMode: boolean;
  enabledProviders: string[];
  prices: ProductPriceItem[];
}

const appId = ref("");
const product = ref<CheckoutProductMeta | null>(null);
const selectedPriceId = ref<string>("");
const currency = ref<"IDR" | "USD">("IDR");
const quantity = ref(1);
const customAmount = ref<number>(100000);
const couponCode = ref("");
const appliedCoupon = ref<{
  code: string;
  listAmount: number;
  discountAmount: number;
  finalAmount: number;
} | null>(null);
const couponError = ref("");
const validatingCoupon = ref(false);

const loadingProduct = ref(true);
const loadError = ref("");
const email = ref("");
const method = ref<"qris" | "va" | "card">("qris");
const busy = ref(false);
const error = ref("");
const issuedKey = ref("");
const copied = ref(false);

onMounted(async () => {
  const params = new URLSearchParams(window.location.search);
  const qApp = (params.get("app") || params.get("appId") || "").trim();
  const qPrice = (params.get("price") || "").trim();
  appId.value = qApp;
  if (!qApp) {
    loadingProduct.value = false;
    loadError.value = "Parameter produk (?app=...) tidak ditemukan pada tautan checkout.";
    return;
  }
  await fetchProductMeta(qApp, qPrice);
});

async function fetchProductMeta(targetAppId: string, preferredPriceId = "") {
  loadingProduct.value = true;
  loadError.value = "";
  try {
    const data = await apiJson<CheckoutProductMeta>(
      `/v1/checkout/product/${encodeURIComponent(targetAppId)}`
    );
    product.value = data;
    const prices = data.prices || [];
    if (prices.length > 0) {
      const matched = preferredPriceId ? prices.find((p) => p.id === preferredPriceId) : null;
      selectedPriceId.value = (matched || prices[0]).id;
      const chosen = matched || prices[0];
      if (chosen.amountIdr <= 0 && chosen.amountUsdCents > 0) {
        currency.value = "USD";
        method.value = "card";
      } else {
        currency.value = "IDR";
        method.value = "qris";
      }
      if (chosen.pricingModel === "pwyw") {
        customAmount.value = chosen.minAmountIdr || chosen.amountIdr || 50000;
      }
    } else if (data.currency === "USD") {
      currency.value = "USD";
      method.value = "card";
    }
  } catch (e: any) {
    loadError.value = extractApiError(e?.message, "Produk checkout tidak ditemukan");
  } finally {
    loadingProduct.value = false;
  }
}

const selectedPlan = computed<ProductPriceItem | null>(() => {
  const prices = product.value?.prices || [];
  return prices.find((p) => p.id === selectedPriceId.value) || null;
});

watch(currency, (cur) => {
  if (cur === "USD") method.value = "card";
  else if (method.value === "card") method.value = "qris";
  appliedCoupon.value = null;
});

watch([selectedPriceId, quantity, customAmount], () => {
  appliedCoupon.value = null;
});

const baseUnitAmount = computed(() => {
  if (!product.value) return 0;
  if (!selectedPlan.value) return product.value.priceCents;
  if (selectedPlan.value.pricingModel === "pwyw") return Math.max(0, customAmount.value || 0);
  return currency.value === "USD"
    ? selectedPlan.value.amountUsdCents
    : selectedPlan.value.amountIdr;
});

const subtotalAmount = computed(() => baseUnitAmount.value * Math.max(1, quantity.value));
const finalAmount = computed(() =>
  appliedCoupon.value ? appliedCoupon.value.finalAmount : subtotalAmount.value
);
const formattedTotal = computed(() => formatCurrency(finalAmount.value, currency.value));

async function applyCoupon() {
  if (!couponCode.value.trim() || !appId.value) return;
  validatingCoupon.value = true;
  couponError.value = "";
  try {
    const res = await apiJson<any>("/v1/checkout/validate-coupon", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: appId.value,
        priceId: selectedPriceId.value || undefined,
        code: couponCode.value.trim(),
        currency: currency.value,
        quantity: quantity.value,
        customAmount: selectedPlan.value?.pricingModel === "pwyw" ? customAmount.value : undefined,
      }),
    });
    appliedCoupon.value = {
      code: res.code,
      listAmount: res.listAmount,
      discountAmount: res.discountAmount,
      finalAmount: res.finalAmount,
    };
  } catch (e: any) {
    appliedCoupon.value = null;
    couponError.value = extractApiError(e?.message, "Kupon tidak valid");
  } finally {
    validatingCoupon.value = false;
  }
}

function removeCoupon() {
  appliedCoupon.value = null;
  couponCode.value = "";
  couponError.value = "";
}

async function submitCheckout() {
  if (!email.value.trim() || !appId.value) return;
  busy.value = true;
  error.value = "";
  try {
    const payload = {
      appId: appId.value,
      customerEmail: email.value.trim(),
      paymentMethod: method.value,
      priceId: selectedPriceId.value || undefined,
      currency: currency.value,
      quantity: quantity.value,
      customAmount: selectedPlan.value?.pricingModel === "pwyw" ? customAmount.value : undefined,
      couponCode: appliedCoupon.value?.code || undefined,
    };

    const session = await apiJson<any>("/v1/checkout/session", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(payload),
    });

    if (session.mode === "live" && session.checkoutUrl) {
      window.location.href = session.checkoutUrl;
      return;
    }

    if (session.mode === "sandbox") {
      const completed = await apiJson<any>("/v1/checkout/complete", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(payload),
      });
      issuedKey.value = completed.licenseKey || "";
      return;
    }

    throw new Error("Mode checkout tidak didukung");
  } catch (e: any) {
    error.value = extractApiError(e?.message, "Gagal memproses pembayaran");
  } finally {
    busy.value = false;
  }
}

async function handleCopyKey() {
  if (!issuedKey.value) return;
  if (await copyText(issuedKey.value)) {
    copied.value = true;
    setTimeout(() => (copied.value = false), 1500);
  }
}
</script>

<template>
  <div class="mx-auto max-w-lg px-4 py-12">
    <div class="brutal-card p-6">
      <div class="border-b border-zinc-900/15 pb-4">
        <div class="flex items-center justify-between gap-2">
          <span class="font-mono text-[11px] font-semibold uppercase tracking-wider text-zinc-500">
            Tertaut Hosted Checkout
          </span>
          <span v-if="product?.sandboxMode" class="brutal-badge-sandbox">SANDBOX</span>
        </div>
        <h1 class="mt-1.5 text-lg font-bold text-zinc-950">
          {{ product ? product.name : "Beli Lisensi Produk" }}
        </h1>
        <p v-if="product" class="mt-0.5 font-mono text-xs text-zinc-600">
          {{ formattedTotal }} • <span class="text-zinc-400">{{ product.appId }}</span>
        </p>
      </div>

      <div v-if="loadingProduct" class="py-8 text-center text-xs text-zinc-500">
        Memuat informasi produk...
      </div>

      <div
        v-else-if="loadError"
        class="mt-6 border-2 border-rose-600 bg-rose-50 p-4 text-xs text-rose-800"
      >
        <p class="font-semibold">Checkout Tidak Tersedia</p>
        <p class="mt-1">{{ loadError }}</p>
        <a href="/" class="mt-3 inline-block font-semibold underline">Kembali ke Beranda</a>
      </div>

      <div v-else-if="issuedKey" class="mt-6 space-y-4">
        <div
          class="border-2 border-zinc-950 bg-emerald-50 p-4 text-xs text-emerald-950 shadow-[2px_2px_0_#09090b]"
        >
          <div class="font-bold">Pembayaran Sukses &amp; Lisensi Terbit</div>
          <div
            class="mt-2.5 flex items-center justify-between gap-2 border border-zinc-950 bg-white px-3 py-2 font-mono text-sm font-bold text-zinc-950"
          >
            <span class="truncate">{{ issuedKey }}</span>
            <button
              type="button"
              @click="handleCopyKey"
              class="shrink-0 text-xs font-semibold underline"
            >
              {{ copied ? "Disalin!" : "Salin" }}
            </button>
          </div>
          <p class="mt-2.5 text-[11px] text-emerald-900">
            Kunci lisensi juga dikirim ke <strong>{{ email }}</strong
            >. Kelola perangkat di
            <a href="/portal/" class="font-semibold underline">Customer Portal</a>.
          </p>
        </div>
      </div>

      <form v-else @submit.prevent="submitCheckout" class="mt-6 space-y-4 text-xs">
        <div
          v-if="product?.sandboxMode"
          class="border border-sky-400 bg-sky-50 px-3 py-2 text-[11px] text-sky-900"
        >
          Mode <strong>Sandbox</strong> aktif: pembayaran disimulasikan dan lisensi uji diterbitkan
          secara instan.
        </div>

        <!-- Multi-Plan Picker -->
        <div v-if="product?.prices?.length" class="space-y-2">
          <div class="flex items-center justify-between">
            <span class="font-semibold text-zinc-800">Pilih Paket</span>
            <div class="inline-flex border border-zinc-950">
              <button
                type="button"
                @click="currency = 'IDR'"
                :class="currency === 'IDR' ? 'bg-amber-300 font-bold' : 'bg-white text-zinc-600'"
                class="px-2 py-0.5 font-mono text-[10px]"
              >
                IDR
              </button>
              <button
                type="button"
                @click="currency = 'USD'"
                :class="currency === 'USD' ? 'bg-amber-300 font-bold' : 'bg-white text-zinc-600'"
                class="border-l border-zinc-950 px-2 py-0.5 font-mono text-[10px]"
              >
                USD
              </button>
            </div>
          </div>

          <div class="grid gap-2">
            <button
              v-for="p in product.prices"
              :key="p.id"
              type="button"
              @click="selectedPriceId = p.id"
              class="flex items-center justify-between border-2 p-3 text-left transition"
              :class="
                selectedPriceId === p.id
                  ? 'border-zinc-950 bg-amber-50 shadow-[2px_2px_0_#09090b]'
                  : 'border-zinc-900/20 bg-white hover:border-zinc-950'
              "
            >
              <div>
                <div class="font-bold text-zinc-950">{{ p.name }}</div>
                <div class="mt-0.5 font-mono text-[11px] text-zinc-500">
                  {{ p.maxSeats }} perangkat · {{ p.licenseType }}
                  <span v-if="p.creditsGrant"> · +{{ p.creditsGrant }} kredit</span>
                </div>
              </div>
              <div class="font-mono font-bold text-zinc-950">
                {{
                  p.pricingModel === "pwyw"
                    ? "PWYW"
                    : formatCurrency(currency === "USD" ? p.amountUsdCents : p.amountIdr, currency)
                }}
              </div>
            </button>
          </div>
        </div>

        <div v-if="selectedPlan?.pricingModel === 'pwyw'">
          <label for="chk-pwyw" class="mb-1 block font-semibold text-zinc-800">
            Nominal Pilihan Anda ({{ currency }})
          </label>
          <input
            id="chk-pwyw"
            v-model.number="customAmount"
            type="number"
            :min="selectedPlan.minAmountIdr || 0"
            class="brutal-input min-h-[44px] font-mono"
          />
        </div>

        <div class="grid grid-cols-3 gap-3">
          <div class="col-span-2">
            <label for="chk-email" class="mb-1 block font-semibold text-zinc-800"
              >Email Pembeli</label
            >
            <input
              id="chk-email"
              v-model="email"
              type="email"
              required
              placeholder="nama@perusahaan.com"
              class="brutal-input min-h-[44px]"
            />
          </div>
          <div>
            <label for="chk-qty" class="mb-1 block font-semibold text-zinc-800">Jumlah</label>
            <input
              id="chk-qty"
              v-model.number="quantity"
              type="number"
              min="1"
              max="20"
              class="brutal-input min-h-[44px] font-mono"
            />
          </div>
        </div>

        <!-- Coupon -->
        <div class="space-y-1.5">
          <label for="chk-coupon" class="block font-semibold text-zinc-800">
            Kode Kupon (Opsional)
          </label>
          <div
            v-if="appliedCoupon"
            class="flex items-center justify-between border border-zinc-950 bg-emerald-50 px-3 py-2 font-mono"
          >
            <span>
              <strong>{{ appliedCoupon.code }}</strong> (-{{
                formatCurrency(appliedCoupon.discountAmount, currency)
              }})
            </span>
            <button
              type="button"
              @click="removeCoupon"
              class="font-semibold text-rose-700 underline"
            >
              Hapus
            </button>
          </div>
          <div v-else class="flex gap-2">
            <input
              id="chk-coupon"
              v-model="couponCode"
              placeholder="LAUNCH30"
              class="brutal-input flex-1 font-mono uppercase"
            />
            <button
              type="button"
              :disabled="validatingCoupon"
              @click="applyCoupon"
              class="brutal-btn-secondary"
            >
              {{ validatingCoupon ? "Cek..." : "Terapkan" }}
            </button>
          </div>
          <p v-if="couponError" class="text-[11px] text-rose-700">{{ couponError }}</p>
        </div>

        <div>
          <span class="mb-1.5 block font-semibold text-zinc-800">Metode Pembayaran</span>
          <div class="grid grid-cols-3 gap-2">
            <button
              type="button"
              @click="
                method = 'qris';
                currency = 'IDR';
              "
              class="min-h-[44px] border-2 px-2 py-2 font-semibold transition"
              :class="
                method === 'qris'
                  ? 'border-zinc-950 bg-amber-300 text-zinc-950 shadow-[2px_2px_0_#09090b]'
                  : 'border-zinc-900/20 bg-white text-zinc-700 hover:border-zinc-950'
              "
            >
              QRIS
            </button>
            <button
              type="button"
              @click="
                method = 'va';
                currency = 'IDR';
              "
              class="min-h-[44px] border-2 px-2 py-2 font-semibold transition"
              :class="
                method === 'va'
                  ? 'border-zinc-950 bg-amber-300 text-zinc-950 shadow-[2px_2px_0_#09090b]'
                  : 'border-zinc-900/20 bg-white text-zinc-700 hover:border-zinc-950'
              "
            >
              VA Bank
            </button>
            <button
              type="button"
              @click="
                method = 'card';
                currency = 'USD';
              "
              class="min-h-[44px] border-2 px-2 py-2 font-semibold transition"
              :class="
                method === 'card'
                  ? 'border-zinc-950 bg-amber-300 text-zinc-950 shadow-[2px_2px_0_#09090b]'
                  : 'border-zinc-900/20 bg-white text-zinc-700 hover:border-zinc-950'
              "
            >
              Card (USD)
            </button>
          </div>
        </div>

        <div class="border-t border-zinc-900/15 pt-3 space-y-1 font-mono text-[11px] text-zinc-600">
          <div class="flex justify-between">
            <span>Subtotal</span>
            <span>{{ formatCurrency(subtotalAmount, currency) }}</span>
          </div>
          <div v-if="appliedCoupon" class="flex justify-between text-emerald-700">
            <span>Diskon ({{ appliedCoupon.code }})</span>
            <span>-{{ formatCurrency(appliedCoupon.discountAmount, currency) }}</span>
          </div>
          <div class="flex justify-between text-sm font-bold text-zinc-950 pt-1">
            <span>Total</span>
            <span>{{ formattedTotal }}</span>
          </div>
        </div>

        <div
          v-if="error"
          role="alert"
          class="border-2 border-rose-600 bg-rose-50 p-3 text-rose-800"
        >
          {{ error }}
        </div>

        <button type="submit" :disabled="busy" class="brutal-btn min-h-[44px] w-full">
          {{
            busy
              ? "Memproses..."
              : product?.sandboxMode
                ? `Simulasi Bayar ${formattedTotal}`
                : `Bayar ${formattedTotal}`
          }}
        </button>
      </form>
    </div>
  </div>
</template>
