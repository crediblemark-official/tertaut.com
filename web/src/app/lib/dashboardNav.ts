export type GlobalTab = "products" | "orders" | "payout" | "account";
export type WsTab = "overview" | "licenses" | "pricing" | "distribution" | "settings";
export type LicenseSubTab = "keys" | "airgap" | "metering" | "resellers";
export type DistSubTab = "billing" | "outbound" | "proxy" | "releases";
export type SettingsSubTab = "general" | "import" | "domains" | "audit" | "sso";

export interface NavItem<T extends string> {
  id: T;
  label: string;
  icon?: string;
  badge?: string | number;
}

export const WS_NAV_ITEMS: NavItem<WsTab>[] = [
  { id: "overview", label: "Ringkasan", icon: "activity" },
  { id: "licenses", label: "Lisensi", icon: "key" },
  { id: "pricing", label: "Harga & Kupon", icon: "receipt" },
  { id: "distribution", label: "Distribusi & Webhook", icon: "plug", badge: "BETA" },
  { id: "settings", label: "Pengaturan", icon: "settings" },
];

export const LICENSE_SUB_TABS: NavItem<LicenseSubTab>[] = [
  { id: "keys", label: "Kunci & Perangkat", icon: "key" },
  { id: "airgap", label: "Air-Gap & Signing Key", icon: "shield" },
  { id: "metering", label: "Metering & Kredit", icon: "activity", badge: "BETA" },
  { id: "resellers", label: "Reseller & Seat", icon: "users" },
];

export const DIST_SUB_TABS: NavItem<DistSubTab>[] = [
  { id: "billing", label: "Payment Webhook", icon: "receipt" },
  { id: "outbound", label: "Outbound Webhook", icon: "zap", badge: "BETA" },
  { id: "proxy", label: "Package Proxy", icon: "layers" },
  { id: "releases", label: "Releases & Updater", icon: "terminal", badge: "BETA" },
];

export const SETTINGS_SUB_TABS: NavItem<SettingsSubTab>[] = [
  { id: "general", label: "Umum & Harga Default", icon: "sliders" },
  { id: "import", label: "Impor / Migrator", icon: "refresh" },
  { id: "domains", label: "Custom Domain", icon: "globe" },
  { id: "audit", label: "Audit Log", icon: "terminal" },
  { id: "sso", label: "SAML & SCIM", icon: "shield", badge: "LAB" },
];

export const PLAN_LABEL_MAP: Record<string, string> = {
  free: "Free ($0)",
  indie_pro: "Indie Pro ($29)",
  scale: "Scale ($99)",
  enterprise: "Enterprise ($399)",
};
