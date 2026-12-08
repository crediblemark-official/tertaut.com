import { defineConfig } from "vitepress";

export default defineConfig({
  title: "tertaut.com Docs",
  description:
    "Panduan resmi tertaut.com — Solusi Monetisasi & Universal Licensing untuk Developer",
  lang: "id-ID",
  base: "/docs/",
  lastUpdated: false,
  head: [
    ["link", { rel: "icon", type: "image/svg+xml", href: "/docs/favicon.svg?v=3" }],
    ["link", { rel: "alternate icon", type: "image/x-icon", href: "/docs/favicon.ico?v=3" }],
    ["link", { rel: "apple-touch-icon", href: "/docs/favicon.png?v=3" }],
  ],
  themeConfig: {
    siteTitle: false,
    logo: {
      light: "/docs/logo-full.svg",
      dark: "/docs/logo-full-dark.svg",
      alt: "Tertaut",
    },
    nav: [
      { text: "Beranda", link: "/" },
      { text: "Panduan Developer", link: "/guide/developer-guide" },
      { text: "Mulai Cepat", link: "/guide/getting-started" },
      { text: "SDK Klien", link: "/api/sdk" },
      { text: "API Backend (S2S)", link: "/api/server-to-server" },
    ],
    sidebar: [
      {
        text: "Panduan Utama v3",
        items: [
          { text: "Panduan Fitur & Integrasi", link: "/guide/developer-guide" },
          { text: "Pengenalan", link: "/" },
          { text: "Panduan Mulai Cepat", link: "/guide/getting-started" },
          { text: "Konfigurasi .env Klien", link: "/guide/environment" },
        ],
      },
      {
        text: "Panduan Integrasi",
        items: [
          { text: "Resep Integrasi per Platform", link: "/guide/integration-recipes" },
          { text: "SDK Frontend (@tertaut/sdk)", link: "/api/sdk" },
          { text: "API Server-ke-Server (S2S)", link: "/api/server-to-server" },
        ],
      },
      {
        text: "Contoh & Referensi",
        items: [{ text: "Simulasi Demo Checkout", link: "/reference/demo-checkout" }],
      },
      {
        text: "Legalitas & Kepatuhan",
        items: [{ text: "Kepatuhan Hukum Indonesia", link: "/legal/compliance" }],
      },
      {
        text: "Spesifikasi AI & LLM",
        items: [
          { text: "llms.txt (Docs Index)", link: "/docs/llms.txt", target: "_blank" },
          {
            text: "llms-full.txt (Full Engine Spec)",
            link: "/docs/llms-full.txt",
            target: "_blank",
          },
        ],
      },
    ],
    outline: {
      label: "Di Halaman Ini",
    },
    docFooter: {
      prev: "Halaman Sebelumnya",
      next: "Halaman Selanjutnya",
    },
    darkModeSwitchLabel: "Tampilan",
    lightModeSwitchTitle: "Ganti ke mode terang",
    darkModeSwitchTitle: "Ganti ke mode gelap",
    sidebarMenuLabel: "Menu Dokumentasi",
    returnToTopLabel: "Kembali ke Atas",
    footer: {
      message: "Dibuat untuk memudahkan developer membangun bisnis software.",
      copyright: `© ${new Date().getFullYear()} tertaut.com`,
    },
  },
});
