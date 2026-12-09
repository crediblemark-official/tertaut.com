import type { WsTab } from "./dashboardNav";

export interface SidebarEntry {
  id: string;
  labelKey: string;
  icon: string;
  badge?: string | number;
  active: boolean;
  onClick: () => void;
}

export function buildProductSidebarGroups(
  opts: {
    productMode?: string;
    activeWsTab: WsTab;
    activeMonetizationSubTab?: string;
    activeDistSubTab?: string;
  },
  handlers: {
    switchWs: (tab: WsTab) => void;
    switchCoupons: () => void;
    switchTransactions: () => void;
    selectCustomers: () => void;
    switchReleases: () => void;
    switchWebhooks: () => void;
  }
): { titleKey: string; items: SidebarEntry[] }[] {
  const mode = opts.productMode || "hybrid";
  const isDesktop = mode === "desktop_licensing" || mode === "hybrid";

  const operational: SidebarEntry[] = [
    {
      id: "overview",
      labelKey: "nav.overview",
      icon: "activity",
      active: opts.activeWsTab === "overview",
      onClick: () => handlers.switchWs("overview"),
    },
    {
      id: "monetization",
      labelKey: "nav.monetization",
      icon: "receipt",
      active:
        opts.activeWsTab === "monetization" &&
        opts.activeMonetizationSubTab !== "coupons" &&
        opts.activeMonetizationSubTab !== "transactions",
      onClick: () => handlers.switchWs("monetization"),
    },
    {
      id: "coupons",
      labelKey: "nav.coupons",
      icon: "tag",
      active: opts.activeWsTab === "monetization" && opts.activeMonetizationSubTab === "coupons",
      onClick: handlers.switchCoupons,
    },
    {
      id: "transactions",
      labelKey: "nav.transactions",
      icon: "layers",
      active:
        opts.activeWsTab === "monetization" && opts.activeMonetizationSubTab === "transactions",
      onClick: handlers.switchTransactions,
    },
    {
      id: "customers",
      labelKey: "nav.customers360",
      icon: "users",
      active: opts.activeWsTab === "customers",
      onClick: handlers.selectCustomers,
    },
  ];

  if (isDesktop) {
    operational.push(
      {
        id: "licensing",
        labelKey: "nav.licensing",
        icon: "key",
        active: opts.activeWsTab === "licensing",
        onClick: () => handlers.switchWs("licensing"),
      },
      {
        id: "releases",
        labelKey: "nav.releasesUpdater",
        icon: "terminal",
        active: opts.activeWsTab === "distribution" && opts.activeDistSubTab === "releases",
        onClick: handlers.switchReleases,
      }
    );
  }

  return [
    { titleKey: "nav.groupOperational", items: operational },
    {
      titleKey: "nav.groupIntegration",
      items: [
        {
          id: "webhooks",
          labelKey: "nav.webhooks",
          icon: "plug",
          active: opts.activeWsTab === "distribution" && opts.activeDistSubTab === "outbound",
          onClick: handlers.switchWebhooks,
        },
        {
          id: "settings",
          labelKey: "nav.settings",
          icon: "settings",
          active: opts.activeWsTab === "settings",
          onClick: () => handlers.switchWs("settings"),
        },
      ],
    },
  ];
}
