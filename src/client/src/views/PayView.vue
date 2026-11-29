<script setup lang="ts">
import { ref, onMounted, onUnmounted, computed } from "vue";
import { useRoute, useRouter } from "vue-router";
import { api } from "../lib/api";
import { ShieldCheck, Lock, ArrowLeft, FlaskConical } from "lucide-vue-next";
import PayOrderSummary from "../components/pay/PayOrderSummary.vue";
import PayPaymentForm from "../components/pay/PayPaymentForm.vue";
import { useSeo } from "../composables/useSeo";

const props = withDefaults(
  defineProps<{
    isDemo?: boolean;
  }>(),
  {
    isDemo: false,
  }
);

const route = useRoute();
const router = useRouter();

const isDemoMode = computed(
  () => props.isDemo || route.name === "demo-checkout" || route.path.startsWith("/demo")
);

// Can be /pay/:slug or /pay?app_id=...&amount=...
const slug = computed(
  () =>
    (route.params.slug as string) ||
    (route.query.app_slug as string) ||
    (route.query.slug as string) ||
    (isDemoMode.value ? "fastmail-ai" : "")
);
const queryAppId = computed(() => (route.query.app_id as string) || "");
const queryAmount = computed(() => (route.query.amount ? Number(route.query.amount) : null));
const queryProductName = computed(() => (route.query.product_name as string) || "");
const queryGrantDays = computed(() =>
  route.query.grant_days ? Number(route.query.grant_days) : 30
);
const queryRedirectUrl = computed(() => (route.query.redirect_url as string) || "");
const queryPaymentRail = computed(() => {
  const rail = String(route.query.rail || route.query.payment_rail || "").toLowerCase();
  return (["qris", "va", "ewallet", "card", "retail"].includes(rail) ? rail : "") as
    "qris" | "va" | "ewallet" | "card" | "retail" | "";
});
const queryBank = computed(() =>
  String(route.query.bank || route.query.va_bank || "").toUpperCase()
);
const queryEwallet = computed(() => String(route.query.ewallet || "").toUpperCase());
const queryRetailOutlet = computed(() => String(route.query.outlet || "").toUpperCase());

const product = ref<{
  id: string;
  name: string;
  slug: string;
  mode: "sandbox" | "live";
  checkoutMode?: "custom" | "hosted";
  activePaymentGateway?: "xendit" | "sandbox";
  availableChannels?: import("../types/app").AvailableChannels;
  targetPrice: number;
  pricingType?: "one_time" | "subscription" | "free";
  billingPeriod?: string | null;
  trialPeriodDays?: number;
  licenseKeyEnabled?: boolean;
  description: string | null;
  headline: string | null;
  subheadline: string | null;
  mediaUrl: string | null;
  logoUrl?: string | null;
  brandColor?: string | null;
  ctaText?: string | null;
  valueProps: string[];
  redirectUrl: string | null;
  deliveryConfig?: import("../types/app").DeliveryConfig | null;
} | null>(null);

useSeo(() => ({
  title: product.value
    ? `Beli ${product.value.name} — Tertaut Checkout Resmi`
    : "Checkout Pembayaran — Tertaut",
  description:
    product.value?.headline ||
    product.value?.description ||
    "Sistem pembayaran resmi produk digital & software dengan QRIS dan Virtual Account di tertaut.com.",
  canonicalUrl: product.value?.slug ? `/pay/${product.value.slug}` : "/pay",
}));

const emailInput = ref("");
const couponInput = ref("");
const appliedCoupon = ref<{ code: string; discountPercent: number; discountAmount: number } | null>(
  null
);
const couponError = ref("");
const loading = ref(true);
const notFound = ref(false);
const isSubmitting = ref(false);
const errorMessage = ref("");
const selectedPaymentRail = ref<"qris" | "va" | "ewallet" | "card" | "retail">(
  (queryPaymentRail.value || "qris") as "qris" | "va" | "ewallet" | "card" | "retail"
);
const selectedBank = ref(queryBank.value || "MANDIRI");
const selectedEwallet = ref(queryEwallet.value || "OVO");
const selectedRetail = ref(queryRetailOutlet.value || "ALFAMART");
const activeCustomOrder = ref<{
  transactionId: string;
  scenario?: string;
  paymentRail?: string;
  paymentCode?: string;
  qrDataUrl?: string;
  actionUrl?: string;
  vaBank?: string;
  ewalletChannel?: string;
  retailOutlet?: string;
  amount?: number;
  checkoutUrl?: string;
  ticket?: string;
} | null>(null);
const isPaid = ref(false);
const paidResult = ref<{
  licenseKey?: string;
  message?: string;
  delivery?: {
    licenseKeyEnabled?: boolean;
    fileDownload?: { title?: string; fileUrl?: string; fileName?: string };
    privateNote?: { title?: string; note?: string };
    apiAccess?: { enabled?: boolean; endpointUrl?: string; instruction?: string; apiKey?: string };
    redirectUrl?: string;
  };
} | null>(null);
let pollTimer: any = null;

// Sesi Hosted Checkout tertunda (menunggu pembeli memilih metode pembayaran di /pay/:slug)
const pendingHostedSessionId = ref<string | null>(null);
const couponExplicitlyRemoved = ref(false);

// Poll ticket (BUG-5): bukti kepemilikan transaksi untuk polling status publik.
// Diterima dari respons createCheckoutSession atau dari redirect finish (?ticket=...).
let currentTicket = "";

const isMobileOrderExpanded = ref(false);

/** Estimasi diskon & total bayar untuk pratinjau langsung saat mengetik kupon. */
const estimatedDiscount = computed(() => {
  if (!product.value || !appliedCoupon.value) return 0;
  return Math.min(appliedCoupon.value.discountAmount, product.value.targetPrice);
});
const payableAmount = computed(() =>
  product.value ? Math.max(0, product.value.targetPrice - estimatedDiscount.value) : 0
);

let pollStartTime = 0;

function stopPolling() {
  if (pollTimer) {
    clearTimeout(pollTimer);
    clearInterval(pollTimer);
    pollTimer = null;
  }
}

function startPolling(txId: string, isQris = false) {
  stopPolling();
  pollStartTime = Date.now();

  const pollStep = async () => {
    try {
      const res = await api.getPaymentStatus(txId, currentTicket);
      if (res && res.paymentStatus === "PAID") {
        stopPolling();
        isPaid.value = true;
        paidResult.value = {
          licenseKey: res.licenseKey || undefined,
          delivery: res.delivery,
          message: "Pembayaran berhasil diverifikasi secara instan.",
        };
        return;
      } else if (res && (res.paymentStatus === "EXPIRED" || res.paymentStatus === "FAILED")) {
        stopPolling();
        errorMessage.value = "Sesi pembayaran ini telah kedaluwarsa atau gagal. Silakan coba lagi.";
        activeCustomOrder.value = null;
        return;
      }
    } catch {}

    // Short-polling adaptif:
    // Pada 30 detik pertama saat QRIS dibuka, interval dinaikkan ke 1.5 detik (1500ms)
    // agar layar sukses muncul lebih cepat saat pembeli selesai scan.
    // Setelah 30 detik atau untuk rail selain QRIS, interval normal 2.5 detik (2500ms).
    const elapsed = Date.now() - pollStartTime;
    const nextInterval = isQris && elapsed < 30_000 ? 1500 : 2500;
    pollTimer = setTimeout(pollStep, nextInterval);
  };

  const initialDelay = isQris ? 1500 : 2500;
  pollTimer = setTimeout(pollStep, initialDelay);
}

function onPaymentSuccess(result: {
  licenseKey?: string;
  message?: string;
  delivery?: NonNullable<typeof paidResult.value>["delivery"];
}) {
  stopPolling();
  pendingHostedSessionId.value = null;
  isPaid.value = true;
  paidResult.value = result;
}

function onPaymentFailed(reason?: string) {
  stopPolling();
  activeCustomOrder.value = null;
  pendingHostedSessionId.value = null;
  errorMessage.value =
    reason || "Sesi pembayaran ini disimulasikan gagal atau kedaluwarsa. Silakan coba lagi.";
}

function resetCheckoutOrder() {
  activeCustomOrder.value = null;
  pendingHostedSessionId.value = null;
  couponExplicitlyRemoved.value = false;
  isPaid.value = false;
  paidResult.value = null;
  stopPolling();
  const query = { ...route.query };
  delete query.externalId;
  delete query.ticket;
  router.replace({ query });
}

/** Fallback produk resmi FastMail AI untuk demo audit mandiri */
const DEFAULT_DEMO_PRODUCT = {
  id: "app_fastmail_ai",
  name: "FastMail AI Summarizer",
  slug: "fastmail-ai",
  mode: "sandbox" as const,
  checkoutMode: "custom" as const,
  activePaymentGateway: "xendit" as const,
  targetPrice: 49000,
  description:
    "Ekstensi Chrome & web app untuk merangkum email penting secara otomatis menggunakan Gemini AI.",
  headline: "FastMail AI Summarizer",
  subheadline: "Lisensi universal software dengan aktivasi Ed25519 terikat hardware.",
  mediaUrl:
    "https://images.unsplash.com/photo-1557804506-669a67965ba0?auto=format&fit=crop&w=800&q=80",
  valueProps: [
    "Aktivasi lisensi resmi terikat hardware (HWID)",
    "Masa berlaku 365 hari dengan offline grace token 30 hari",
    "Pembaruan versi otomatis & dukungan teknis langsung",
  ],
  redirectUrl: null,
};

async function loadCheckoutData() {
  loading.value = true;
  errorMessage.value = "";
  try {
    let identifier = slug.value || queryAppId.value || (isDemoMode.value ? "fastmail-ai" : "");
    const externalIdParam = (route.query.externalId as string) || "";
    currentTicket = (route.query.ticket as string) || currentTicket || "";
    const queryEmail = (
      (route.query.email || route.query.customer_email || route.query.buyer_email || "") as string
    ).trim();
    if (queryEmail && !emailInput.value) {
      emailInput.value = queryEmail;
    }

    let statusRes: any = null;
    if (externalIdParam) {
      try {
        statusRes = await api.getPaymentStatus(externalIdParam, currentTicket);
        if (statusRes?.appId && !identifier) {
          identifier = statusRes.appId;
        }
        if (statusRes?.customerEmail) {
          emailInput.value = statusRes.customerEmail;
        }
      } catch {}
    }

    if (!identifier && !externalIdParam) {
      if (isDemoMode.value) {
        identifier = "fastmail-ai";
      } else {
        notFound.value = true;
        return;
      }
    }

    let loadedApp: any = null;
    if (identifier) {
      try {
        const data = await api.getAppBySlug(identifier);
        if (data && data.id) {
          loadedApp = data;
        }
      } catch {
        try {
          const json = await api.getApps();
          if (json.apps) {
            const found = json.apps.find((a: any) => a.slug === identifier || a.id === identifier);
            if (found) {
              loadedApp = found;
            }
          }
        } catch {}
      }
    }

    if (!loadedApp) {
      if (isDemoMode.value) {
        loadedApp = { ...DEFAULT_DEMO_PRODUCT, slug: identifier || "fastmail-ai" };
      } else {
        notFound.value = true;
        return;
      }
    }

    setProductData(loadedApp);

    if ((statusRes?.listPrice || statusRes?.amount) && product.value) {
      product.value.targetPrice = statusRes.listPrice || statusRes.amount;
    }
    if (statusRes?.customerEmail) {
      emailInput.value = statusRes.customerEmail;
    }
    if (statusRes?.couponCode && (statusRes.discountAmount ?? 0) > 0) {
      const basePrice = statusRes.listPrice || statusRes.amount || product.value?.targetPrice || 0;
      appliedCoupon.value = {
        code: statusRes.couponCode,
        discountPercent:
          statusRes.discountPercent ||
          (basePrice > 0 ? Math.round((statusRes.discountAmount / basePrice) * 100) : 0),
        discountAmount: statusRes.discountAmount,
      };
      couponInput.value = statusRes.couponCode;
      couponExplicitlyRemoved.value = false;
    }

    // Cek jika halaman dibuka dengan parameter externalId (misal dari redirect finish / link transaksi)
    if (externalIdParam && statusRes) {
      if (statusRes.success) {
        if ((statusRes.listPrice || statusRes.amount) && product.value) {
          product.value.targetPrice = statusRes.listPrice || statusRes.amount;
        }
        if (statusRes.customerEmail) {
          emailInput.value = statusRes.customerEmail;
        }
        if (statusRes.paymentStatus === "PAID") {
          isPaid.value = true;
          paidResult.value = {
            licenseKey: statusRes.licenseKey || undefined,
            delivery: statusRes.delivery,
            message: "Pembayaran berhasil diverifikasi.",
          };
        } else if (statusRes.paymentStatus === "PENDING") {
          const hasPaymentInstructions = Boolean(
            statusRes.paymentCode || statusRes.qrDataUrl || statusRes.actionUrl
          );
          if (statusRes.needsMethodSelection || !hasPaymentInstructions) {
            // Sesi Hosted Checkout tertunda (TERTAUT_PAY): biarkan pembeli memilih metode bayar & kupon di halaman ini
            pendingHostedSessionId.value = statusRes.transactionId || externalIdParam;
          } else {
            const chLower = (statusRes.channel || "").toLowerCase();
            const restoredRail =
              statusRes.paymentRail ||
              (chLower.includes("va")
                ? "va"
                : ["alfamart", "indomaret", "retail"].some((r) => chLower.includes(r))
                  ? "retail"
                  : ["ovo", "dana", "shopeepay", "linkaja", "gopay", "astrapay", "ewallet"].some(
                        (e) => chLower.includes(e)
                      )
                    ? "ewallet"
                    : "qris");
            activeCustomOrder.value = {
              transactionId: statusRes.transactionId || externalIdParam,
              paymentRail: restoredRail,
              paymentCode: statusRes.paymentCode,
              qrDataUrl: statusRes.qrDataUrl,
              actionUrl: statusRes.actionUrl,
              vaBank:
                statusRes.vaBank ||
                (restoredRail === "va" ? statusRes.channel?.replace(/^VA_/i, "") : undefined),
              ewalletChannel:
                statusRes.ewalletChannel ||
                (restoredRail === "ewallet" ? statusRes.channel : undefined),
              retailOutlet:
                statusRes.retailOutlet ||
                (restoredRail === "retail" ? statusRes.channel : undefined),
              amount: statusRes.amount || payableAmount.value,
              checkoutUrl: statusRes.checkoutUrl,
              ticket: currentTicket,
            };
            startPolling(statusRes.transactionId || externalIdParam, restoredRail === "qris");
          }
        } else if (statusRes.paymentStatus === "EXPIRED" || statusRes.paymentStatus === "FAILED") {
          errorMessage.value =
            "Sesi pembayaran ini telah kedaluwarsa atau gagal. Silakan buat transaksi baru.";
        }
      }
    }
  } catch (err: any) {
    errorMessage.value = err.message || "Gagal memuat produk pembayaran";
  } finally {
    loading.value = false;
  }
}

async function applyCoupon() {
  if (!product.value || !couponInput.value.trim()) return;
  couponError.value = "";
  appliedCoupon.value = null;
  couponExplicitlyRemoved.value = false;

  try {
    const data = await api.previewCoupon({
      appId: product.value.id,
      couponCode: couponInput.value.trim(),
      amount: product.value.targetPrice,
    });
    if (!data.valid || !data.coupon) {
      couponError.value = data.message || data.error || "Kupon tidak valid";
      return;
    }
    appliedCoupon.value = {
      code: data.coupon.code,
      discountPercent: data.discountPercent || 0,
      discountAmount: data.discountAmount || 0,
    };
  } catch (err: any) {
    couponError.value = err.message || "Gagal memvalidasi kupon. Coba lagi.";
  }
}

function setProductData(app: any) {
  product.value = {
    id: app.id,
    name: queryProductName.value || app.name,
    slug: app.slug || "",
    mode: app.mode || "live",
    checkoutMode: app.checkoutMode || "custom",
    activePaymentGateway: app.activePaymentGateway || "xendit",
    availableChannels: app.availableChannels,
    targetPrice: app.pricingType === "free" ? 0 : queryAmount.value || app.targetPrice || 0,
    pricingType: app.pricingType,
    billingPeriod: app.billingPeriod ?? null,
    trialPeriodDays: app.trialPeriodDays ?? 0,
    licenseKeyEnabled: app.licenseKeyEnabled !== false,
    description: app.description || "Solusi software premium otomatis & berlisensi resmi.",
    headline: app.headline || null,
    subheadline: app.subheadline || null,
    mediaUrl: app.mediaUrl || null,
    logoUrl: app.logoUrl || null,
    brandColor: app.brandColor || null,
    ctaText: app.ctaText || null,
    valueProps: Array.isArray(app.valueProps)
      ? app.valueProps
      : app.valueProps
        ? JSON.parse(app.valueProps)
        : [
            "Aktivasi instan dan otomatis via email",
            "Lisensi resmi terikat hardware / device",
            "Update versi & dukungan pelanggan langsung",
          ],
    redirectUrl: queryRedirectUrl.value || app.redirectUrl || null,
    deliveryConfig: app.deliveryConfig || null,
  };

  // Pilih payment rail & sub-channel yang benar-benar aktif di akun gateway
  if (app.availableChannels) {
    const { qrisEnabled, activeRails, activeBanks, activeEwallets, activeRetails } =
      app.availableChannels;
    // Jika rail qris nonaktif, alihkan ke rail pertama yang aktif
    if (selectedPaymentRail.value === "qris" && !qrisEnabled && activeRails?.length > 0) {
      selectedPaymentRail.value = activeRails[0];
    }
    // Jika bank terpilih tidak aktif di gateway, pilih bank pertama yang aktif
    if (activeBanks?.length > 0 && !activeBanks.includes(selectedBank.value)) {
      selectedBank.value = activeBanks[0];
    }
    // Ewallet & retail
    if (activeEwallets?.length > 0 && !activeEwallets.includes(selectedEwallet.value)) {
      selectedEwallet.value = activeEwallets[0];
    }
    if (activeRetails?.length > 0 && !activeRetails.includes(selectedRetail.value)) {
      selectedRetail.value = activeRetails[0];
    }
  }
}

async function handlePay(payload?: {
  paymentRail?: "qris" | "va" | "ewallet" | "card" | "retail";
  vaBank?: string;
  ewalletChannel?: string;
  ewalletPhone?: string;
  retailOutlet?: string;
  startTrial?: boolean;
}) {
  if (!product.value || !emailInput.value) return;
  isSubmitting.value = true;
  errorMessage.value = "";
  isPaid.value = false;
  paidResult.value = null;

  const rail = payload?.paymentRail || selectedPaymentRail.value;
  const bank = payload?.vaBank || selectedBank.value;
  const ewallet = payload?.ewalletChannel || selectedEwallet.value;
  const ewalletPhone = payload?.ewalletPhone;
  const retail = payload?.retailOutlet || selectedRetail.value;

  try {
    const couponToApply = appliedCoupon.value?.code || couponInput.value.trim() || undefined;
    const data = pendingHostedSessionId.value
      ? await api.selectCheckoutMethod(pendingHostedSessionId.value, {
          ticket: currentTicket,
          preferredPaymentChannel: rail,
          paymentRail: rail,
          vaBank: bank,
          ewalletChannel: ewallet,
          ewalletPhone,
          retailOutlet: retail,
          couponCode: couponToApply,
          removeCoupon: couponExplicitlyRemoved.value && !couponToApply,
        })
      : await api.createCheckoutSession({
          appId: product.value.id,
          paymentGateway: product.value.activePaymentGateway || "xendit",
          demoMode: isDemoMode.value,
          customerEmail: emailInput.value,
          amount: product.value.targetPrice,
          preferredPaymentChannel: rail,
          paymentRail: rail,
          vaBank: bank,
          ewalletChannel: ewallet,
          ewalletPhone,
          retailOutlet: retail,
          startTrial: payload?.startTrial,
          redirectUrl: product.value.redirectUrl || `${window.location.origin}/dashboard`,
          couponCode: couponToApply,
        });

    if (!data.success) {
      const rawErr = (data as any).error;
      errorMessage.value =
        typeof rawErr === "string"
          ? rawErr
          : typeof rawErr?.message === "string"
            ? rawErr.message
            : typeof (data as any).message === "string"
              ? (data as any).message
              : "Gagal menyiapkan sesi checkout";
      return;
    }

    pendingHostedSessionId.value = null;

    const activeExtId =
      (data as any).externalId || (data as any).data?.externalId || data.transactionId;

    // Simpan ticket polling (BUG-5) supaya licenseKey tidak bocor ke pemegang txId saja,
    // sekaligus pertahankan di URL agar refresh halaman tetap memulihkan detail pembayaran.
    currentTicket = data.ticket || (data as any).data?.ticket || "";
    if (typeof window !== "undefined") {
      const currentUrl = new URL(window.location.href);
      if (activeExtId) currentUrl.searchParams.set("externalId", activeExtId);
      if (currentTicket) currentUrl.searchParams.set("ticket", currentTicket);
      if (activeExtId || currentTicket) {
        window.history.replaceState({}, "", currentUrl.toString());
      }
    }

    // Aktivasi instan untuk produk gratis atau Free Trial
    if (data.isFree || data.isTrial) {
      isPaid.value = true;
      paidResult.value = {
        licenseKey: data.licenseKey || undefined,
        delivery: data.delivery,
        message: data.message || "Akses produk berhasil diaktifkan!",
      };
      return;
    }

    // Full Custom Mode: scenario === "API" selalu menampilkan custom view di tertaut.com
    if (data.scenario === "API") {
      activeCustomOrder.value = {
        transactionId: data.transactionId || "",
        scenario: data.scenario,
        paymentRail: data.paymentRail || rail,
        paymentCode: data.paymentCode,
        qrDataUrl: data.qrDataUrl,
        actionUrl: data.actionUrl,
        vaBank: data.vaBank || bank,
        ewalletChannel: ewallet,
        retailOutlet: data.retailOutlet || retail,
        amount: data.amount || payableAmount.value,
        checkoutUrl: data.checkoutUrl,
        ticket: currentTicket,
      };
      if (data.transactionId) {
        const isQris = (data.paymentRail || rail) === "qris";
        startPolling(data.transactionId, isQris);
      }
    } else if (data.checkoutUrl) {
      // Hosted Fallback: dialihkan ke halaman pembayaran
      window.location.href = data.checkoutUrl;
    }
  } catch (err: any) {
    const rawMsg = err?.message || err?.error || err;
    errorMessage.value =
      typeof rawMsg === "string" ? rawMsg : "Terjadi kesalahan jaringan atau data tidak valid";
  } finally {
    isSubmitting.value = false;
  }
}

onMounted(() => {
  loadCheckoutData();
});

onUnmounted(() => {
  stopPolling();
});
</script>

<template>
  <div
    class="relative min-h-screen lg:h-screen lg:max-h-screen bg-[#090A0C] text-white flex flex-col justify-start lg:justify-center items-center p-3 sm:p-5 lg:p-6 overflow-y-auto lg:overflow-hidden selection:bg-gold/30 selection:text-white py-4 sm:py-6"
  >
    <!-- Ambient Lighting & Developer Grid Background -->
    <div class="fixed inset-0 pointer-events-none z-0">
      <div
        class="absolute inset-0 bg-[linear-gradient(to_right,#ffffff05_1px,transparent_1px),linear-gradient(to_bottom,#ffffff05_1px,transparent_1px)] bg-[size:40px_40px]"
      ></div>
      <div
        class="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-[650px] h-[450px] bg-gradient-to-tr from-forest/20 via-gold/10 to-transparent rounded-full blur-[140px]"
      ></div>
    </div>

    <!-- 1. Skeleton Loading State (CLS = 0, Exact 50/50 Luxury Split Outline) -->
    <template v-if="loading">
      <!-- Top Navigation Bar Skeleton -->
      <div
        class="relative z-10 w-full max-w-4xl mb-2 sm:mb-3 flex items-center justify-between px-1 shrink-0 animate-pulse"
      >
        <div class="h-4 w-28 rounded bg-white/10"></div>
        <div class="flex items-center gap-3">
          <div class="h-5 w-24 rounded-full bg-emerald-500/10 border border-emerald-500/20"></div>
          <span class="w-1 h-1 rounded-full bg-white/20"></span>
          <div class="h-3.5 w-16 rounded bg-white/10"></div>
        </div>
      </div>

      <!-- Master Unified Skeleton Card (Exact same dimensions & split as active card) -->
      <div
        class="relative z-10 w-full max-w-4xl h-auto lg:h-[560px] lg:max-h-[calc(100vh-4rem)] rounded-2xl border border-slate-200/90 bg-white shadow-[0_25px_70px_rgba(0,0,0,0.6)] overflow-hidden grid grid-cols-1 lg:grid-cols-2 shrink-0 my-auto animate-pulse"
      >
        <!-- Mobile Header Skeleton (Mobile-only) -->
        <div class="lg:hidden p-3.5 border-b border-slate-200 bg-slate-50/80 space-y-2">
          <div class="flex items-center justify-between">
            <div class="space-y-1">
              <div class="h-2.5 w-20 bg-amber-200 rounded"></div>
              <div class="h-4 w-36 bg-slate-300 rounded"></div>
            </div>
            <div class="h-6 w-24 bg-slate-300 rounded"></div>
          </div>
        </div>

        <!-- LEFT PANE SKELETON: Desktop Order Summary -->
        <div
          class="hidden lg:flex flex-col justify-between p-6 xl:p-7 border-r border-slate-200 bg-slate-50/70 h-full overflow-hidden shrink-0 space-y-5"
        >
          <div class="space-y-4 my-auto py-1">
            <div class="space-y-2">
              <div class="h-7 w-3/4 bg-slate-200 rounded-lg"></div>
              <div class="h-4 w-5/6 bg-slate-200/70 rounded"></div>
              <div class="h-3.5 w-1/2 bg-slate-200/60 rounded"></div>
            </div>

            <!-- Benefits Bullets -->
            <div class="space-y-2.5 pt-2">
              <div class="flex items-center gap-2">
                <div class="w-4 h-4 rounded-full bg-emerald-100 shrink-0"></div>
                <div class="h-3.5 w-48 bg-slate-200 rounded"></div>
              </div>
              <div class="flex items-center gap-2">
                <div class="w-4 h-4 rounded-full bg-emerald-100 shrink-0"></div>
                <div class="h-3.5 w-40 bg-slate-200 rounded"></div>
              </div>
              <div class="flex items-center gap-2">
                <div class="w-4 h-4 rounded-full bg-emerald-100 shrink-0"></div>
                <div class="h-3.5 w-52 bg-slate-200 rounded"></div>
              </div>
            </div>

            <!-- Email Input -->
            <div class="space-y-1.5 pt-3 border-t border-slate-200">
              <div class="h-3 w-36 bg-slate-200 rounded"></div>
              <div class="h-10 w-full rounded-xl bg-white border border-slate-300"></div>
            </div>

            <!-- Coupon Box -->
            <div class="pt-2 border-t border-slate-200 space-y-1.5">
              <div class="h-3 w-24 bg-slate-200 rounded"></div>
              <div class="flex items-center gap-2">
                <div class="h-9 flex-1 bg-white border border-slate-300 rounded-xl"></div>
                <div class="h-9 w-16 bg-slate-200 rounded-xl"></div>
              </div>
            </div>
          </div>

          <!-- Bottom Total & Trust Info -->
          <div class="space-y-3 pt-3 border-t border-slate-200 shrink-0">
            <div class="flex items-center justify-between">
              <div class="h-3.5 w-20 bg-slate-200 rounded"></div>
              <div class="h-7 w-32 bg-slate-300 rounded-lg"></div>
            </div>
            <div class="flex items-center justify-between pt-1">
              <div class="h-3 w-28 bg-slate-200 rounded"></div>
              <div class="h-3 w-24 bg-slate-200 rounded"></div>
            </div>
          </div>
        </div>

        <!-- RIGHT PANE SKELETON: Payment Multi-Rail Form -->
        <div
          class="flex flex-col h-full overflow-hidden bg-white text-slate-900 p-4 sm:p-6 lg:p-7 xl:p-8 justify-between space-y-5"
        >
          <div class="space-y-4">
            <div class="flex items-center justify-between">
              <div class="h-3.5 w-36 bg-slate-200 rounded"></div>
              <div class="h-3.5 w-20 bg-emerald-100 rounded"></div>
            </div>

            <!-- Rail 1: QRIS -->
            <div
              class="p-3.5 rounded-xl border border-slate-200 bg-slate-50/60 flex items-center justify-between"
            >
              <div class="flex items-center gap-3">
                <div class="w-8 h-8 rounded-lg bg-emerald-100 shrink-0"></div>
                <div class="space-y-1">
                  <div class="h-3.5 w-24 bg-slate-200 rounded"></div>
                  <div class="h-2.5 w-36 bg-slate-200/70 rounded"></div>
                </div>
              </div>
              <div class="w-4 h-4 rounded-full bg-slate-200"></div>
            </div>

            <!-- Rail 2: Virtual Account -->
            <div
              class="p-3.5 rounded-xl border border-slate-200 bg-slate-50/60 flex items-center justify-between"
            >
              <div class="flex items-center gap-3">
                <div class="w-8 h-8 rounded-lg bg-blue-100 shrink-0"></div>
                <div class="space-y-1">
                  <div class="h-3.5 w-28 bg-slate-200 rounded"></div>
                  <div class="h-2.5 w-44 bg-slate-200/70 rounded"></div>
                </div>
              </div>
              <div class="w-4 h-4 rounded-full bg-slate-200"></div>
            </div>

            <!-- Rail 3: Retail Minimarket -->
            <div
              class="p-3.5 rounded-xl border border-slate-200 bg-slate-50/60 flex items-center justify-between"
            >
              <div class="flex items-center gap-3">
                <div class="w-8 h-8 rounded-lg bg-amber-100 shrink-0"></div>
                <div class="space-y-1">
                  <div class="h-3.5 w-20 bg-slate-200 rounded"></div>
                  <div class="h-2.5 w-32 bg-slate-200/70 rounded"></div>
                </div>
              </div>
              <div class="w-4 h-4 rounded-full bg-slate-200"></div>
            </div>
          </div>

          <!-- Bottom Action Button -->
          <div class="space-y-2 pt-2">
            <div class="h-11 w-full rounded-xl bg-slate-900/80 shadow-xs"></div>
            <div class="h-3 w-48 mx-auto bg-slate-200 rounded"></div>
          </div>
        </div>
      </div>
    </template>

    <!-- Not Found State -->
    <div
      v-else-if="notFound"
      class="relative z-10 w-full max-w-md rounded-2xl border border-white/10 bg-[#111215]/95 backdrop-blur-2xl p-8 text-center space-y-4 shadow-2xl my-auto"
    >
      <div
        class="w-12 h-12 mx-auto rounded-full bg-red-500/10 border border-red-500/20 flex items-center justify-center text-red-400"
      >
        <Lock class="w-5 h-5" />
      </div>
      <div>
        <h1 class="text-base font-bold text-white">
          {{ isDemoMode ? "Produk Demo Tidak Ditemukan" : "Produk Pembayaran Tidak Ditemukan" }}
        </h1>
        <p class="text-xs text-white/50 mt-1 leading-relaxed">
          Tautan checkout tidak valid, kedaluwarsa, atau produk belum diluncurkan.
        </p>
      </div>
      <router-link
        to="/"
        class="inline-flex items-center gap-1.5 px-4 py-2 rounded-lg bg-gold text-black text-xs font-bold hover:bg-gold-muted transition"
      >
        <span>Kembali ke Beranda</span>
      </router-link>
    </div>

    <!-- Active Checkout Master Container -->
    <template v-else-if="product">
      <!-- Top Navigation Bar (Aligned with Master Card width) -->
      <div
        class="relative z-10 w-full max-w-4xl mb-2 sm:mb-3 flex items-center justify-between px-1 shrink-0"
      >
        <router-link
          to="/"
          class="inline-flex items-center gap-1.5 text-xs font-semibold text-white/60 hover:text-white transition group"
        >
          <ArrowLeft class="w-3.5 h-3.5 group-hover:-translate-x-0.5 transition" />
          <span>Kembali ke Beranda</span>
        </router-link>

        <div class="flex items-center gap-3 text-xs">
          <div
            v-if="product.mode === 'sandbox' || isDemoMode"
            class="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full border border-blue-500/30 bg-blue-500/10 text-blue-400 text-[11px] font-mono"
          >
            <FlaskConical class="w-3 h-3" />
            <span>Sandbox Mode</span>
          </div>
          <div
            v-else
            class="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full border border-emerald-500/30 bg-emerald-500/10 text-emerald-400 text-[11px] font-mono"
          >
            <ShieldCheck class="w-3 h-3" />
            <span>Managed Payment</span>
          </div>
          <span class="w-1 h-1 rounded-full bg-white/20"></span>
          <span class="text-[11px] text-white/40 font-mono">256-Bit SSL</span>
        </div>
      </div>

      <!-- Master Unified Luxury Card (50/50 Precision Split, High Contrast) -->
      <div
        class="relative z-10 w-full max-w-4xl h-auto lg:h-[560px] lg:max-h-[calc(100vh-4rem)] rounded-2xl border border-slate-200/90 bg-white text-slate-900 shadow-[0_25px_70px_rgba(0,0,0,0.6)] overflow-hidden grid grid-cols-1 lg:grid-cols-2 shrink-0 my-auto"
      >
        <!-- LEFT PANE: Order Summary & Product Details (Desktop & Mobile) -->
        <PayOrderSummary
          :product="product"
          :email-input="emailInput"
          :active-order="activeCustomOrder"
          :is-session-locked="Boolean(pendingHostedSessionId)"
          :is-paid="isPaid"
          :applied-coupon="appliedCoupon"
          :coupon-input="couponInput"
          :coupon-error="couponError"
          :estimated-discount="estimatedDiscount"
          :payable-amount="payableAmount"
          :is-mobile-order-expanded="isMobileOrderExpanded"
          @update:email-input="emailInput = $event"
          @update:coupon-input="couponInput = $event"
          @update:is-mobile-order-expanded="isMobileOrderExpanded = $event"
          @apply-coupon="applyCoupon"
          @remove-coupon="
            appliedCoupon = null;
            couponInput = '';
            couponExplicitlyRemoved = true;
          "
          @pay="handlePay"
        />

        <!-- RIGHT PANE: Payment Form & Multi-Rail Selection -->
        <div class="flex flex-col h-full overflow-hidden bg-white text-slate-900">
          <div
            class="flex-1 overflow-y-auto p-4 sm:p-6 lg:p-7 xl:p-8 custom-scrollbar flex flex-col justify-between"
          >
            <PayPaymentForm
              :product="product"
              :checkout-mode="product?.checkoutMode || 'custom'"
              :active-gateway="product?.activePaymentGateway || 'xendit'"
              :demo-mode="isDemoMode"
              :email-input="emailInput"
              :selected-payment-rail="selectedPaymentRail"
              :selected-bank="selectedBank"
              :selected-ewallet="selectedEwallet"
              :selected-retail="selectedRetail"
              :payable-amount="payableAmount"
              :is-submitting="isSubmitting"
              :error-message="errorMessage"
              :active-order="activeCustomOrder"
              :is-paid="isPaid"
              :paid-result="paidResult"
              @update:selected-payment-rail="selectedPaymentRail = $event"
              @update:selected-bank="selectedBank = $event"
              @update:selected-ewallet="selectedEwallet = $event"
              @update:selected-retail="selectedRetail = $event"
              @reset-order="resetCheckoutOrder"
              @payment-success="onPaymentSuccess"
              @payment-failed="onPaymentFailed"
              @pay="handlePay"
            />
          </div>
        </div>
      </div>
    </template>
  </div>
</template>

<style scoped>
/* Internal sleek scrollbar for container */
.custom-scrollbar::-webkit-scrollbar {
  width: 4px;
}

.custom-scrollbar::-webkit-scrollbar-track {
  background: transparent;
}

.custom-scrollbar::-webkit-scrollbar-thumb {
  background: rgba(0, 0, 0, 0.12);
  border-radius: 9999px;
}

.custom-scrollbar::-webkit-scrollbar-thumb:hover {
  background: rgba(0, 0, 0, 0.25);
}

/* Light mode seamless autofill styling */
.auth-input:-webkit-autofill,
.auth-input:-webkit-autofill:hover,
.auth-input:-webkit-autofill:focus,
.auth-input:-webkit-autofill:active {
  -webkit-box-shadow: 0 0 0 30px #ffffff inset !important;
  -webkit-text-fill-color: #0f172a !important;
  caret-color: #0f172a !important;
  transition: background-color 5000s ease-in-out 0s;
}
</style>
