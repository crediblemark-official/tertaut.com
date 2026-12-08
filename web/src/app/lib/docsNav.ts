export interface DocNavItem {
  slug: string;
  title: string;
  href: string;
  external?: boolean;
}

export interface DocNavGroup {
  heading: string;
  items: DocNavItem[];
}

export const DOCS_NAV_GROUPS: DocNavGroup[] = [
  {
    heading: "Panduan Utama v3",
    items: [
      { slug: "", title: "Pengenalan", href: "/docs/" },
      {
        slug: "guide/developer-guide",
        title: "Panduan Fitur & Integrasi",
        href: "/docs/guide/developer-guide/",
      },
      {
        slug: "guide/getting-started",
        title: "Panduan Mulai Cepat",
        href: "/docs/guide/getting-started/",
      },
      {
        slug: "guide/environment",
        title: "Konfigurasi .env Klien",
        href: "/docs/guide/environment/",
      },
    ],
  },
  {
    heading: "Panduan Integrasi",
    items: [
      {
        slug: "guide/integration-recipes",
        title: "Resep Integrasi per Platform",
        href: "/docs/guide/integration-recipes/",
      },
      { slug: "api/sdk", title: "SDK Frontend (@tertaut/sdk)", href: "/docs/api/sdk/" },
      {
        slug: "api/server-to-server",
        title: "API Server-ke-Server (S2S)",
        href: "/docs/api/server-to-server/",
      },
    ],
  },
  {
    heading: "Contoh & Legalitas",
    items: [
      {
        slug: "reference/demo-checkout",
        title: "Simulasi Demo Checkout",
        href: "/docs/reference/demo-checkout/",
      },
      {
        slug: "legal/compliance",
        title: "Kepatuhan Hukum Indonesia",
        href: "/docs/legal/compliance/",
      },
    ],
  },
  {
    heading: "Spesifikasi AI & LLM",
    items: [
      { slug: "llms.txt", title: "llms.txt (Docs Index)", href: "/docs/llms.txt", external: true },
      {
        slug: "llms-full.txt",
        title: "llms-full.txt (Full Spec)",
        href: "/docs/llms-full.txt",
        external: true,
      },
    ],
  },
];

export const DOCS_FLAT_PAGES: DocNavItem[] = DOCS_NAV_GROUPS.flatMap((g) =>
  g.items.filter((i) => !i.external)
);

export function getPrevNext(currentSlug: string) {
  const idx = DOCS_FLAT_PAGES.findIndex((p) => p.slug === currentSlug);
  return {
    prev: idx > 0 ? DOCS_FLAT_PAGES[idx - 1] : null,
    next: idx >= 0 && idx < DOCS_FLAT_PAGES.length - 1 ? DOCS_FLAT_PAGES[idx + 1] : null,
  };
}
