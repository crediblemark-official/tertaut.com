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
  { id: "free", label: "Free", price: "$0/bln", limit: "250 aktivasi · 1 produk" },
  {
    id: "indie_pro",
    label: "Indie Pro",
    price: "$29/bln",
    limit: "2.500 aktivasi · Floating + Metering",
  },
  {
    id: "scale",
    label: "Scale",
    price: "$99/bln",
    limit: "15.000 aktivasi · Custom Domain + Reseller",
  },
  {
    id: "enterprise",
    label: "Enterprise",
    price: "$399/bln",
    limit: "Unlimited · SAML SSO + Self-Hosted",
  },
];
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

    <!-- 4-Column Hairline Plan Grid -->
    <div
      class="grid grid-cols-1 divide-y divide-slate-200 sm:grid-cols-2 sm:divide-x sm:divide-y-0 lg:grid-cols-4"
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
