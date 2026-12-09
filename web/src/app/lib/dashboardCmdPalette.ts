import type { Ref } from "vue";
import type { GlobalTab, NavItem, WsTab } from "./dashboardNav";

export function buildGlobalNavItems(licensesCount: number): NavItem<GlobalTab>[] {
  return [
    { id: "products", label: "Produk", labelKey: "nav.products", icon: "layers" },
    {
      id: "customers",
      label: "Pelanggan & Pesanan",
      labelKey: "nav.customers",
      icon: "users",
      badge: licensesCount,
    },
    { id: "payout", label: "Penarikan & Pajak", labelKey: "nav.payout", icon: "landmark" },
    { id: "gateways", label: "Gerbang Pembayaran", labelKey: "nav.gateways", icon: "plug" },
    { id: "account", label: "Akun & Tagihan", labelKey: "nav.account", icon: "sliders" },
  ];
}

export interface CmdPaletteItem {
  label: string;
  sub: string;
  action: () => void;
}

export function buildDashboardCmdItems(
  products: any[],
  query: string,
  openWorkspace: (pid: string, tab?: WsTab) => void,
  switchGlobal: (tab: GlobalTab) => void
): CmdPaletteItem[] {
  const q = query.toLowerCase();
  const base: CmdPaletteItem[] = [
    ...products.map((p) => ({
      label: `Workspace: ${p.name}`,
      sub: p.id,
      action: () => openWorkspace(p.id),
    })),
    { label: "Menu: Produk", sub: "Daftar semua produk", action: () => switchGlobal("products") },
    {
      label: "Menu: Customers & Pesanan",
      sub: "Transaksi & lisensi",
      action: () => switchGlobal("customers"),
    },
    {
      label: "Menu: Payout & Tax",
      sub: "Saldo MoR & settlement",
      action: () => switchGlobal("payout"),
    },
    {
      label: "Menu: Payment Gateways",
      sub: "Konektor gateway global",
      action: () => switchGlobal("gateways"),
    },
    { label: "Menu: Akun & Billing", sub: "Paket & sesi", action: () => switchGlobal("account") },
  ];
  return base.filter((x) => x.label.toLowerCase().includes(q) || x.sub.toLowerCase().includes(q));
}

export function handleDashboardKeydown(
  e: KeyboardEvent,
  refs: {
    showCmdModal: Ref<boolean>;
    cmdQuery: Ref<string>;
    cmdActiveIdx: Ref<number>;
    showNewProductModal: Ref<boolean>;
    mobileSidebarOpen: Ref<boolean>;
  },
  items: CmdPaletteItem[]
) {
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
    e.preventDefault();
    refs.showCmdModal.value = !refs.showCmdModal.value;
    refs.cmdQuery.value = "";
    refs.cmdActiveIdx.value = 0;
    return;
  }
  if (e.key === "Escape") {
    refs.showCmdModal.value = false;
    refs.showNewProductModal.value = false;
    refs.mobileSidebarOpen.value = false;
    return;
  }
  if (!refs.showCmdModal.value || items.length === 0) return;
  if (e.key === "ArrowDown") {
    e.preventDefault();
    refs.cmdActiveIdx.value = (refs.cmdActiveIdx.value + 1) % items.length;
  } else if (e.key === "ArrowUp") {
    e.preventDefault();
    refs.cmdActiveIdx.value = (refs.cmdActiveIdx.value - 1 + items.length) % items.length;
  } else if (e.key === "Enter" && items[refs.cmdActiveIdx.value]) {
    e.preventDefault();
    const target = items[refs.cmdActiveIdx.value];
    refs.showCmdModal.value = false;
    target.action();
  }
}
