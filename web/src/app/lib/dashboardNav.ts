export type GlobalTab = "products" | "customers" | "payout" | "gateways" | "account";
export type WsTab =
  "overview" | "monetization" | "customers" | "licensing" | "distribution" | "settings";
export type MonetizationSubTab = "plans" | "billing";
export type CustomersSubTab = "customers" | "entitlements" | "metering" | "resellers";
export type LicenseSubTab = "keys" | "airgap" | "policy";
export type DistSubTab = "proxy" | "releases" | "outbound";
export type SettingsSubTab = "general" | "import" | "domains" | "audit" | "sso";

export interface NavItem<T extends string> {
  id: T;
  label: string;
  icon?: string;
  badge?: string | number;
}

export const WS_NAV_ITEMS: NavItem<WsTab>[] = [
  { id: "overview", label: "Ringkasan", icon: "activity" },
  { id: "monetization", label: "Monetization & Billing", icon: "receipt" },
  { id: "customers", label: "Customers & Access", icon: "users" },
  { id: "licensing", label: "Licensing & Security", icon: "key", badge: "OPSIONAL" },
  { id: "distribution", label: "Distribusi & Webhook", icon: "plug", badge: "BETA" },
  { id: "settings", label: "Pengaturan", icon: "settings" },
];

export const MONETIZATION_SUB_TABS: NavItem<MonetizationSubTab>[] = [
  { id: "plans", label: "Plans & Kupon", icon: "receipt" },
  { id: "billing", label: "Payment Webhook", icon: "plug" },
];

export const CUSTOMERS_SUB_TABS: NavItem<CustomersSubTab>[] = [
  { id: "customers", label: "Customers 360", icon: "users" },
  { id: "entitlements", label: "Entitlements & Mapping", icon: "shield" },
  { id: "metering", label: "Metering & Kredit", icon: "activity", badge: "BETA" },
  { id: "resellers", label: "Reseller & Seat", icon: "layers" },
];

export const LICENSE_SUB_TABS: NavItem<LicenseSubTab>[] = [
  { id: "keys", label: "Kunci & Perangkat", icon: "key" },
  { id: "airgap", label: "Air-Gap & Signing Key", icon: "shield" },
  { id: "policy", label: "Lease TTL Policy", icon: "sliders" },
];

export const DIST_SUB_TABS: NavItem<DistSubTab>[] = [
  { id: "proxy", label: "Package Proxy", icon: "layers" },
  { id: "releases", label: "Releases & Updater", icon: "terminal", badge: "BETA" },
  { id: "outbound", label: "Outbound Webhook", icon: "zap", badge: "BETA" },
];

export const SETTINGS_SUB_TABS: NavItem<SettingsSubTab>[] = [
  { id: "general", label: "Umum & Mode Produk", icon: "sliders" },
  { id: "import", label: "Impor / Migrator", icon: "refresh" },
  { id: "domains", label: "Custom Domain", icon: "globe" },
  { id: "audit", label: "Audit Log", icon: "terminal" },
  { id: "sso", label: "SAML & SCIM", icon: "shield", badge: "LAB" },
];

export const PLAN_LABEL_MAP: Record<string, string> = {
  free: "Free ($0)",
  starter: "Starter ($9)",
  indie_pro: "Indie Pro ($29)",
  scale: "Scale ($99)",
  enterprise: "Enterprise ($399)",
};
