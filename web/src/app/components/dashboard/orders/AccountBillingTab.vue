<script setup lang="ts">
import { ref } from "vue";
import { useI18n } from "../../../composables/useI18n";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import AccountProfileCard from "./AccountProfileCard.vue";
import AccountSecurityCard from "./AccountSecurityCard.vue";
import AccountTeamCard from "./AccountTeamCard.vue";
import ProductSubTabBar from "../shell/ProductSubTabBar.vue";

const activeSubTab = ref<"plan" | "profile" | "team" | "security">("plan");
const accountTabs = [
  { id: "plan", label: "Paket & Kuota", icon: "receipt" },
  { id: "profile", label: "Profil Bisnis", icon: "globe" },
  { id: "team", label: "Anggota Tim", icon: "users" },
  { id: "security", label: "Keamanan & Sesi", icon: "shield" },
];

const { t } = useI18n();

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
    limit: "250 aktivasi/cus · Semua tipe lisensi · 1 produk · 1 GB · 3% MoR",
  },
  {
    id: "starter",
    label: "Starter",
    price: "$9/bln",
    limit: "1.000 aktivasi/cus · Semua tipe lisensi · 3 produk · 5 GB · 1,5% MoR",
  },
  {
    id: "indie_pro",
    label: "Indie Pro",
    price: "$29/bln",
    limit: "2.500 aktivasi/cus · Produk unlimited + Metering · 10 GB · 0% MoR",
  },
  {
    id: "scale",
    label: "Scale",
    price: "$99/bln",
    limit: "15.000 aktivasi/cus · Custom Domain + Reseller · 50 GB · 0% MoR",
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
  <div class="divide-y-2 divide-slate-950 bg-slate-100/60">
    <!-- Account Status Strip -->
    <div
      class="flex flex-nowrap items-center justify-between gap-3 overflow-x-auto whitespace-nowrap bg-slate-950 px-4 py-2.5 text-white lg:px-6"
    >
      <div class="flex shrink-0 items-center gap-2.5 text-xs">
        <span class="font-mono font-bold text-amber-300">
          {{ userEmail || "Vendor Workspace" }}
        </span>
        <AppBadge :tone="emailVerified ? 'success' : 'warning'" class="shrink-0">
          {{ emailVerified ? t("billing.verified") : t("billing.unverified") }}
        </AppBadge>
      </div>
      <AppBadge v-if="props.accountPlan?.sandboxMode" tone="info" class="shrink-0"
        >SANDBOX PLAN SWITCH AKTIF</AppBadge
      >
    </div>

    <ProductSubTabBar
      :tabs="accountTabs"
      :activeId="activeSubTab"
      @select="(id) => (activeSubTab = id as any)"
    />

    <template v-if="activeSubTab === 'plan'">
      <!-- 3-Axis Monetization Bento Cards (horizontal rail on mobile) -->
      <div
        class="flex snap-x snap-mandatory scroll-pl-4 gap-3.5 overflow-x-auto p-4 text-xs md:grid md:grid-cols-3 md:overflow-visible lg:p-6"
      >
        <div
          class="w-[82%] shrink-0 snap-start border-2 border-slate-950 bg-surface p-4 wa-cta-offset md:w-auto"
        >
          <p class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-600">
            1. Managed MoR Fee
          </p>
          <p class="mt-2 font-mono text-lg font-extrabold text-slate-950">
            {{ Number(props.accountPlan?.morPricing?.platformFeePct ?? 3).toFixed(1) }}% Platform
            Fee
          </p>
          <p class="mt-1 text-slate-600">
            Di atas biaya riil PSP (QRIS/VA/Stripe). 0% mulai Indie Pro.
          </p>
        </div>
        <div
          class="w-[82%] shrink-0 snap-start border-2 border-slate-950 bg-surface p-4 wa-cta-offset md:w-auto"
        >
          <p class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-600">
            2. Aktivasi &amp; Customers
          </p>
          <p class="mt-2 font-mono text-lg font-extrabold text-slate-950">
            {{ props.accountPlan?.usage?.activeActivations ?? 0 }} HWID ·
            {{ props.accountPlan?.usage?.activeCustomers ?? 0 }} Customers
          </p>
          <p class="mt-1 text-slate-600">
            {{ t("billing.tierLimit") }}:
            {{ props.accountPlan?.usage?.maxActiveActivations ?? "Unlimited" }}
          </p>
        </div>
        <div
          class="w-[82%] shrink-0 snap-start border-2 border-slate-950 bg-surface p-4 wa-cta-offset md:w-auto"
        >
          <p class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-600">
            3. Distribution Bandwidth
          </p>
          <p class="mt-2 font-mono text-lg font-extrabold text-slate-950">
            {{ formatGb(props.accountPlan?.usage?.distributionBytesUsed) }} /
            {{ formatGb(props.accountPlan?.usage?.distributionLimitBytes) }}
          </p>
          <p class="mt-1 text-slate-600">
            Package Proxy &amp; Releases (Add-on: +{{
              props.accountPlan?.usage?.distributionAddonGb ?? 0
            }}
            GB)
          </p>
        </div>
      </div>

      <!-- 5-Column Neo-Brutalist Plan Grid (horizontal rail on mobile, no orphan card on tablet) -->
      <div
        class="flex snap-x snap-mandatory scroll-pl-4 gap-3.5 overflow-x-auto p-4 sm:grid sm:grid-cols-6 sm:overflow-visible lg:grid-cols-5 lg:p-6"
      >
        <div
          v-for="(p, idx) in plans"
          :key="p.id"
          class="flex w-[80%] shrink-0 snap-start flex-col justify-between border-2 border-slate-950 p-4 text-xs wa-cta-offset transition sm:w-auto"
          :class="[
            idx < 3 ? 'sm:col-span-2 lg:col-span-1' : 'sm:col-span-3 lg:col-span-1',
            props.accountPlan?.planTier === p.id ? 'bg-amber-300' : 'bg-surface',
          ]"
        >
          <div>
            <div class="flex items-center justify-between gap-2">
              <span class="text-sm font-extrabold text-slate-950">{{ p.label }}</span>
              <span class="font-mono font-extrabold text-slate-950">{{ p.price }}</span>
            </div>
            <p class="mt-2 text-xs leading-relaxed text-slate-800">{{ p.limit }}</p>
          </div>
          <AppButton
            class="mt-5"
            block
            size="sm"
            :variant="props.accountPlan?.planTier === p.id ? 'primary' : 'secondary'"
            :disabled="switchingPlan || props.accountPlan?.planTier === p.id"
            @click="emit('selectPlan', p.id)"
          >
            {{
              props.accountPlan?.planTier === p.id
                ? t("billing.activePlan")
                : t("billing.choosePlan")
            }}
          </AppButton>
        </div>
      </div>
    </template>

    <div v-else-if="activeSubTab === 'profile'" class="p-4 lg:p-6">
      <AccountProfileCard />
    </div>

    <div v-else-if="activeSubTab === 'team'" class="p-4 lg:p-6">
      <AccountTeamCard />
    </div>

    <div v-else class="space-y-4 p-4 lg:p-6">
      <AccountSecurityCard />
      <div class="border-2 border-slate-950 bg-surface px-4 py-3 text-xs wa-cta-offset">
        <div class="font-extrabold text-slate-950">{{ t("billing.authStackLabel") }}</div>
        <div class="mt-0.5 font-mono text-slate-600">
          Session Cookie (Dashboard) · Per-Product S2S API Key (Server Backend) · Ed25519 Signed
          Lease (Client Offline)
        </div>
      </div>
    </div>
  </div>
</template>
