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
  { id: "keys", label: "Kunci & Perangkat" },
  { id: "airgap", label: "Air-Gap & Signing Key" },
  { id: "metering", label: "Metering & Kredit", badge: "BETA" },
  { id: "resellers", label: "Reseller & Seat" },
];

export const DIST_SUB_TABS: NavItem<DistSubTab>[] = [
  { id: "billing", label: "Payment Webhook" },
  { id: "outbound", label: "Outbound Webhook", badge: "BETA" },
  { id: "proxy", label: "Package Proxy" },
  { id: "releases", label: "Releases & Updater", badge: "BETA" },
];

export const SETTINGS_SUB_TABS: NavItem<SettingsSubTab>[] = [
  { id: "general", label: "Umum & Harga Default" },
  { id: "import", label: "Impor / Migrator" },
  { id: "domains", label: "Custom Domain" },
  { id: "audit", label: "Audit Log" },
  { id: "sso", label: "SAML & SCIM", badge: "LAB" },
];

export const PLAN_LABEL_MAP: Record<string, string> = {
  free: "Free ($0)",
  indie_pro: "Indie Pro ($29)",
  scale: "Scale ($99)",
  enterprise: "Enterprise ($399)",
};
