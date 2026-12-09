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
    heading: "Mulai Cepat",
    items: [
      { slug: "", title: "Pengenalan", href: "/docs/" },
      {
        slug: "guide/getting-started",
        title: "Quickstart & .env",
        href: "/docs/guide/getting-started/",
      },
    ],
  },
  {
    heading: "Panduan Integrasi",
    items: [
      {
        slug: "guide/saas-entitlements",
        title: "SaaS & Entitlements",
        href: "/docs/guide/saas-entitlements/",
      },
      {
        slug: "guide/licensing-ed25519",
        title: "Licensing & Ed25519",
        href: "/docs/guide/licensing-ed25519/",
      },
      {
        slug: "guide/checkout-and-billing",
        title: "Checkout, Kupon & Test/Live",
        href: "/docs/guide/checkout-and-billing/",
      },
      {
        slug: "guide/integration-recipes",
        title: "Resep Integrasi",
        href: "/docs/guide/integration-recipes/",
      },
    ],
  },
  {
    heading: "Referensi Teknis",
    items: [
      {
        slug: "api-reference",
        title: "API Reference (RapiDoc)",
        href: "/docs/api-reference/",
        external: true,
      },
      {
        slug: "api/server-to-server",
        title: "Autentikasi & Webhook",
        href: "/docs/api/server-to-server/",
      },
      {
        slug: "api/sdk",
        title: "SDK Multi-Bahasa",
        href: "/docs/api/sdk/",
      },
    ],
  },
  {
    heading: "Legal & AI",
    items: [
      {
        slug: "legal/compliance",
        title: "Kepatuhan Hukum Indonesia",
        href: "/docs/legal/compliance/",
      },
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
