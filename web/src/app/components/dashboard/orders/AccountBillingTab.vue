<script setup lang="ts">
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";

const props = defineProps<{
  accountPlan?: any;
  userEmail?: string;
  emailVerified?: boolean;
  switchingPlan: boolean;
}>();

const emit = defineEmits<{
  selectPlan: [planTier: string];
}>();

const plans = [
  {
    id: "free",
    label: "Free",
    price: "$0/bln",
    limit: "250 aktivasi/cus · 1 produk · 1 GB Proxy · 3% MoR",
  },
  {
    id: "starter",
    label: "Starter",
    price: "$9/bln",
    limit: "1.000 aktivasi/cus · 3 produk · 5 GB Proxy · 1,5% MoR",
  },
  {
    id: "indie_pro",
    label: "Indie Pro",
    price: "$29/bln",
    limit: "2.500 aktivasi/cus · Floating + Metering · 10 GB · 0% MoR",
  },
  {
    id: "scale",
    label: "Scale",
    price: "$99/bln",
    limit: "15.000 aktivasi/cus · Air-Gap + Reseller · 50 GB · 0% MoR",
  },
  {
    id: "enterprise",
    label: "Enterprise",
    price: "$399/bln",
    limit: "Unlimited · SAML/SCIM + Self-Hosted · 250 GB · 0% MoR",
  },
];

function formatGb(bytes?: number): string {
  const b = Number(bytes || 0);
  if (b < 1024 * 1024) return `${(b / 1024).toFixed(1)} KB`;
  if (b < 1024 * 1024 * 1024) return `${(b / (1024 * 1024)).toFixed(1)} MB`;
  return `${(b / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}
</script>

<template>
  <div class="divide-y divide-slate-200 bg-surface">
    <!-- Account Status Strip -->
    <div
      class="flex flex-wrap items-center justify-between gap-3 bg-slate-950 px-4 py-3 text-white lg:px-6"
    >
      <div class="flex flex-wrap items-center gap-2.5 text-xs">
        <span class="font-mono font-bold text-amber-300">
          {{ userEmail || "Vendor Workspace" }}
        </span>
        <AppBadge :tone="emailVerified ? 'success' : 'warning'">
          {{ emailVerified ? "TERVERIFIKASI" : "BELUM VERIFIKASI" }}
        </AppBadge>
      </div>
      <AppBadge v-if="props.accountPlan?.sandboxMode" tone="info"
        >SANDBOX PLAN SWITCH AKTIF</AppBadge
      >
    </div>

    <!-- 3-Axis Monetization Summary Strip -->
    <div
      class="grid grid-cols-1 divide-y divide-slate-200 bg-slate-50/70 text-xs md:grid-cols-3 md:divide-x md:divide-y-0"
    >
      <div class="p-4 lg:px-6">
        <p class="font-bold uppercase tracking-wider text-slate-500">1. Managed MoR Fee</p>
        <p class="mt-1 font-mono text-sm font-bold text-slate-950">
          {{ Number(props.accountPlan?.morPricing?.platformFeePct ?? 3).toFixed(1) }}% Platform Fee
        </p>
        <p class="mt-0.5 text-slate-500">
          Di atas biaya riil PSP (QRIS/VA/Stripe). 0% mulai Indie Pro.
        </p>
      </div>
      <div class="p-4 lg:px-6">
        <p class="font-bold uppercase tracking-wider text-slate-500">2. Aktivasi &amp; Customers</p>
        <p class="mt-1 font-mono text-sm font-bold text-slate-950">
          {{ props.accountPlan?.usage?.activeActivations ?? 0 }} HWID ·
          {{ props.accountPlan?.usage?.activeCustomers ?? 0 }} Customers
        </p>
        <p class="mt-0.5 text-slate-500">
          Batas tier: {{ props.accountPlan?.usage?.maxActiveActivations ?? "Unlimited" }}
        </p>
      </div>
      <div class="p-4 lg:px-6">
        <p class="font-bold uppercase tracking-wider text-slate-500">3. Distribution Bandwidth</p>
        <p class="mt-1 font-mono text-sm font-bold text-slate-950">
          {{ formatGb(props.accountPlan?.usage?.distributionBytesUsed) }} /
          {{ formatGb(props.accountPlan?.usage?.distributionLimitBytes) }}
        </p>
        <p class="mt-0.5 text-slate-500">
          Package Proxy &amp; Releases (Add-on: +{{
            props.accountPlan?.usage?.distributionAddonGb ?? 0
          }}
          GB)
        </p>
      </div>
    </div>

    <!-- 5-Column Hairline Plan Grid -->
    <div
      class="grid grid-cols-1 divide-y divide-slate-200 sm:grid-cols-2 sm:divide-x sm:divide-y-0 lg:grid-cols-5"
    >
      <div
        v-for="p in plans"
        :key="p.id"
        class="flex flex-col justify-between p-5 text-xs transition"
        :class="props.accountPlan?.planTier === p.id ? 'bg-amber-50/60' : 'bg-surface'"
      >
        <div>
          <div class="flex items-center justify-between gap-2">
            <span class="text-sm font-bold text-slate-950">{{ p.label }}</span>
            <span class="font-mono font-bold text-slate-950">{{ p.price }}</span>
          </div>
          <p class="mt-1.5 text-xs leading-relaxed text-slate-600">{{ p.limit }}</p>
        </div>
        <AppButton
          class="mt-5"
          block
          size="sm"
          :variant="props.accountPlan?.planTier === p.id ? 'accent' : 'secondary'"
          :disabled="switchingPlan || props.accountPlan?.planTier === p.id"
          @click="emit('selectPlan', p.id)"
        >
          {{ props.accountPlan?.planTier === p.id ? "Paket Aktif" : "Pilih" }}
        </AppButton>
      </div>
    </div>

    <!-- Account Info Rows -->
    <div class="divide-y divide-slate-200 text-xs">
      <div class="flex flex-wrap items-center justify-between gap-2 px-4 py-4 lg:px-6">
        <div>
          <div class="font-bold text-slate-950">Email Akun Control Plane</div>
          <div class="mt-0.5 font-mono text-slate-600">{{ userEmail || "Vendor Workspace" }}</div>
        </div>
        <AppBadge :tone="emailVerified ? 'success' : 'warning'">
          {{ emailVerified ? "TERVERIFIKASI" : "BELUM VERIFIKASI" }}
        </AppBadge>
      </div>
      <div class="px-4 py-4 lg:px-6">
        <div class="font-bold text-slate-950">Autentikasi Control Plane &amp; Data Plane</div>
        <div class="mt-0.5 font-mono text-slate-600">
          Session Cookie (Dashboard) · Per-Product S2S API Key (Server Backend) · Ed25519 Signed
          Lease (Client Offline)
        </div>
      </div>
    </div>
  </div>
</template>
