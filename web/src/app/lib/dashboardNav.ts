export type GlobalTab = "products" | "customers" | "payout" | "gateways" | "account";
export type AdminTab =
  | "payouts"
  | "transactions"
  | "products"
  | "builders"
  | "webhooks"
  | "coupons"
  | "audit"
  | "settings";
export type WsTab =
  "overview" | "monetization" | "customers" | "licensing" | "distribution" | "settings";
export type MonetizationSubTab = "plans" | "coupons" | "transactions";
export type CustomersSubTab = "customers" | "entitlements" | "metering" | "resellers";
export type LicenseSubTab = "keys" | "airgap" | "policy";
export type DistSubTab = "proxy" | "releases" | "outbound";
export type SettingsSubTab = "general" | "import" | "domains" | "audit" | "sso";

export interface NavItem<T extends string> {
  id: T;
  label: string;
  labelKey?: string;
  icon?: string;
  badge?: string | number;
}

export const WS_NAV_ITEMS: NavItem<WsTab>[] = [
  { id: "overview", label: "Ringkasan", labelKey: "nav.overview", icon: "activity" },
  {
    id: "monetization",
    label: "Monetisasi & Tagihan",
    labelKey: "nav.monetization",
    icon: "receipt",
  },
  { id: "customers", label: "Pelanggan & Akses", labelKey: "nav.wsCustomers", icon: "users" },
  {
    id: "licensing",
    label: "Lisensi & Keamanan",
    labelKey: "nav.licensing",
    icon: "key",
    badge: "OPSIONAL",
  },
  {
    id: "distribution",
    label: "Distribusi & Kait Web",
    labelKey: "nav.distribution",
    icon: "plug",
    badge: "BETA",
  },
  { id: "settings", label: "Pengaturan", labelKey: "nav.settings", icon: "settings" },
];

export const MONETIZATION_SUB_TABS: NavItem<MonetizationSubTab>[] = [
  { id: "plans", label: "Paket Harga", labelKey: "nav.plansCoupons", icon: "receipt" },
];

export const CUSTOMERS_SUB_TABS: NavItem<CustomersSubTab>[] = [
  { id: "customers", label: "Pelanggan 360", labelKey: "nav.customers360", icon: "users" },
  {
    id: "entitlements",
    label: "Hak Akses & Pemetaan",
    labelKey: "nav.entitlements",
    icon: "shield",
  },
  {
    id: "metering",
    label: "Meteran & Kredit",
    labelKey: "nav.metering",
    icon: "activity",
    badge: "BETA",
  },
  { id: "resellers", label: "Penyalur & Kursi", labelKey: "nav.resellers", icon: "layers" },
];

export const LICENSE_SUB_TABS: NavItem<LicenseSubTab>[] = [
  { id: "keys", label: "Kunci & Perangkat", labelKey: "nav.keysDevices", icon: "key" },
  { id: "airgap", label: "Air-Gap & Kunci Penanda", labelKey: "nav.airgap", icon: "shield" },
  { id: "policy", label: "Kebijakan Masa Sewa", labelKey: "nav.leasePolicy", icon: "sliders" },
];

export const DIST_SUB_TABS: NavItem<DistSubTab>[] = [
  { id: "proxy", label: "Proksi Paket", labelKey: "nav.packageProxy", icon: "layers" },
  {
    id: "releases",
    label: "Rilis & Pembaru",
    labelKey: "nav.releasesUpdater",
    icon: "terminal",
    badge: "BETA",
  },
  {
    id: "outbound",
    label: "Kait Web Keluar",
    labelKey: "nav.outboundWebhook",
    icon: "zap",
    badge: "BETA",
  },
];

export const SETTINGS_SUB_TABS: NavItem<SettingsSubTab>[] = [
  { id: "general", label: "Umum & Mode Produk", labelKey: "nav.generalMode", icon: "sliders" },
  { id: "import", label: "Impor / Migrasi", labelKey: "nav.importer", icon: "refresh" },
  { id: "domains", label: "Domain Kustom", labelKey: "nav.customDomain", icon: "globe" },
  { id: "audit", label: "Catatan Audit", labelKey: "nav.auditLog", icon: "terminal" },
  { id: "sso", label: "SAML & SCIM", labelKey: "nav.samlScim", icon: "shield", badge: "LAB" },
];

export const PLAN_LABEL_MAP: Record<string, string> = {
  free: "Free ($0)",
  starter: "Starter ($9)",
  indie_pro: "Indie Pro ($29)",
  scale: "Scale ($99)",
  enterprise: "Enterprise ($399)",
};
