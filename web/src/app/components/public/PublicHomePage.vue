<script setup lang="ts">
import { useI18n } from "../../composables/useI18n";

const { locale } = useI18n();
</script>

<template>
  <!-- Hero -->
  <section class="wa-hero-grid w-full border-b-2 border-slate-950 px-0 sm:px-6 lg:px-8">
    <div
      class="wa-rail grid gap-8 px-4 py-12 sm:px-6 sm:py-16 lg:grid-cols-12 lg:items-center lg:gap-10"
    >
      <div class="wa-hero-enter min-w-0 lg:col-span-6">
        <div
          class="wa-badge-cut inline-flex items-center gap-2 border-2 border-slate-950 bg-amber-300/90 px-3 py-1 font-mono text-[11px] font-bold uppercase tracking-widest text-slate-950"
        >
          <span class="relative flex h-2 w-2">
            <span
              class="absolute inline-flex h-full w-full animate-ping rounded-full bg-emerald-600 opacity-75"
            />
            <span class="relative inline-flex h-2 w-2 rounded-full bg-emerald-600" />
          </span>
          <span>
            {{
              locale === "en"
                ? "2 Core Engines · Ed25519 + Managed Pay"
                : "2 Core Engine · Ed25519 + Managed Pay"
            }}
          </span>
        </div>

        <h1
          class="mt-5 text-3xl font-extrabold tracking-tight text-slate-950 sm:text-5xl sm:leading-[1.08]"
        >
          <template v-if="locale === 'en'">
            Licensing &amp; Payment Links in
            <span class="relative inline-block text-amber-600">
              One Infrastructure.
              <span
                aria-hidden="true"
                class="absolute -bottom-1 left-0 h-1 w-full bg-amber-400/70"
              />
            </span>
          </template>
          <template v-else>
            Lisensi &amp; Payment Link dalam
            <span class="relative inline-block text-amber-600">
              Satu Infrastruktur.
              <span
                aria-hidden="true"
                class="absolute -bottom-1 left-0 h-1 w-full bg-amber-400/70"
              />
            </span>
          </template>
        </h1>

        <p class="mt-5 max-w-xl text-sm leading-relaxed text-slate-600 sm:text-base">
          {{
            locale === "en"
              ? "Offline Ed25519 license verification (<1 ms), HWID binding, and Package Proxy—paired with Payment Links, HMAC webhooks, and local bank payouts."
              : "Verifikasi lisensi offline Ed25519 (<1 ms), HWID binding, dan Package Proxy, sekaligus terima pembayaran via Payment Link, webhook HMAC, dan pencairan bank lokal."
          }}
        </p>

        <div class="mt-8 flex flex-col gap-3 sm:flex-row sm:flex-wrap">
          <a
            href="/dashboard/"
            class="group inline-flex min-h-[44px] w-full items-center justify-center gap-2 rounded-none border-2 border-slate-950 bg-slate-950 px-5 py-2.5 text-sm font-bold text-white wa-btn-neo-dark transition hover:-translate-y-0.5 hover:bg-slate-900 sm:w-auto"
          >
            <span>{{ locale === "en" ? "Open Dashboard" : "Buka Dashboard" }}</span>
            <span aria-hidden="true" class="transition-transform group-hover:translate-x-1">→</span>
          </a>
          <a
            href="/docs/"
            class="inline-flex min-h-[44px] w-full items-center justify-center rounded-none border-2 border-slate-950 bg-surface px-5 py-2.5 text-sm font-bold text-slate-950 wa-btn-neo transition hover:-translate-y-0.5 hover:bg-amber-50 sm:w-auto"
          >
            {{ locale === "en" ? "Read Documentation" : "Baca Dokumentasi" }}
          </a>
        </div>
      </div>

      <div class="relative min-w-0 lg:col-span-6">
        <div
          aria-hidden="true"
          class="pointer-events-none absolute inset-6 rounded-full bg-amber-400/20 blur-3xl"
        />
        <img
          src="/hero-visual.png"
          :alt="
            locale === 'en'
              ? 'Tertaut visual illustration: 3D Tertaut key emblem interlocked with slate and amber modules'
              : 'Ilustrasi visual Tertaut: emblem kunci Tertaut 3D yang saling tertaut dengan modul slate dan amber'
          "
          width="694"
          height="714"
          loading="eager"
          decoding="async"
          class="wa-float relative mx-auto block h-auto w-full max-w-sm object-contain drop-shadow-[0_20px_30px_rgba(2,6,23,0.18)] lg:max-w-md"
        />
      </div>
    </div>

    <!-- Hero Metric Rail -->
    <div
      class="wa-rail grid grid-cols-2 divide-x-2 divide-y-2 divide-slate-950 border-t-2 border-slate-950 bg-surface sm:grid-cols-4 sm:divide-y-0"
    >
      <div class="group px-4 py-4 transition-colors hover:bg-amber-50/70 sm:px-6">
        <div
          class="font-mono text-lg font-extrabold text-slate-950 transition-colors group-hover:text-amber-700 sm:text-xl"
        >
          &lt;1 ms
        </div>
        <div class="mt-0.5 text-xs text-slate-600">
          {{ locale === "en" ? "Offline Ed25519 verification" : "Verifikasi Ed25519 offline" }}
        </div>
      </div>
      <div class="group px-4 py-4 transition-colors hover:bg-amber-50/70 sm:px-6">
        <div
          class="font-mono text-lg font-extrabold text-slate-950 transition-colors group-hover:text-amber-700 sm:text-xl"
        >
          250
        </div>
        <div class="mt-0.5 text-xs text-slate-600">
          {{ locale === "en" ? "Free production activations" : "Aktivasi gratis di produksi" }}
        </div>
      </div>
      <div class="group px-4 py-4 transition-colors hover:bg-amber-50/70 sm:px-6">
        <div
          class="font-mono text-lg font-extrabold text-slate-950 transition-colors group-hover:text-amber-700 sm:text-xl"
        >
          8 SDK
        </div>
        <div class="mt-0.5 text-xs text-slate-600">Rust, TS, Python, JVM, Go, C++, .NET, Swift</div>
      </div>
      <div class="group px-4 py-4 transition-colors hover:bg-amber-50/70 sm:px-6">
        <div
          class="font-mono text-lg font-extrabold text-slate-950 transition-colors group-hover:text-amber-700 sm:text-xl"
        >
          IDR + MoR
        </div>
        <div class="mt-0.5 text-xs text-slate-600">
          {{ locale === "en" ? "Payment Links + local payout" : "Payment Link + pencairan lokal" }}
        </div>
      </div>
    </div>
  </section>

  <!-- 2 Core Features (Hairline Split) -->
  <section class="w-full border-b-2 border-slate-950 bg-surface px-0 sm:px-6 lg:px-8">
    <div
      class="wa-rail grid divide-y-2 divide-slate-950 md:grid-cols-2 md:divide-x-2 md:divide-y-0"
    >
      <div
        class="group relative px-4 py-10 transition-colors hover:bg-slate-50/80 sm:px-8 sm:py-12"
      >
        <div class="flex items-center justify-between gap-2">
          <p class="font-mono text-xs font-bold uppercase tracking-widest text-amber-700">
            {{
              locale === "en"
                ? "CORE 01 / LICENSING & DISTRIBUTION"
                : "CORE 01 / LICENSING & DISTRIBUSI"
            }}
          </p>
          <span
            class="border border-slate-950 bg-slate-950 px-2 py-0.5 font-mono text-[10px] font-bold text-amber-300"
          >
            ED25519
          </span>
        </div>
        <h2 class="mt-3 text-2xl font-extrabold tracking-tight text-slate-950">
          Ed25519 Offline Licensing + Package Proxy
        </h2>
        <p class="mt-3 text-sm leading-relaxed text-slate-600">
          {{
            locale === "en"
              ? "Validate licenses without internet access via signed JSON/MessagePack leases, deterministic HWID, floating seats, air-gap tokens, and paid npm/Cargo/Docker distribution."
              : "Validasi lisensi tanpa koneksi internet dengan signed lease JSON/MessagePack, HWID deterministik, floating seats, air-gap token, dan distribusi npm/Cargo/Docker berbayar."
          }}
        </p>
        <ul class="mt-5 space-y-2 border-t border-slate-200 pt-4 font-mono text-xs text-slate-800">
          <li class="flex items-center gap-2">
            <span class="h-1.5 w-1.5 bg-amber-600" />Node-locked, Floating, Perpetual, &amp; Air-Gap
          </li>
          <li class="flex items-center gap-2">
            <span class="h-1.5 w-1.5 bg-amber-600" />Local-first usage metering &amp; entitlement
            gating
          </li>
          <li class="flex items-center gap-2">
            <span class="h-1.5 w-1.5 bg-amber-600" />
            <span>
              {{
                locale === "en"
                  ? "Customer portal for HWID release & release downloads"
                  : "Portal pelanggan untuk lepas HWID & unduh rilis"
              }}
            </span>
          </li>
        </ul>
      </div>

      <div
        class="group relative px-4 py-10 transition-colors hover:bg-amber-50/40 sm:px-8 sm:py-12"
      >
        <div class="flex items-center justify-between gap-2">
          <p class="font-mono text-xs font-bold uppercase tracking-widest text-amber-700">
            CORE 02 / MANAGED PAYMENT &amp; PAYOUT
          </p>
          <span
            class="border border-slate-950 bg-amber-300 px-2 py-0.5 font-mono text-[10px] font-bold text-slate-950"
          >
            T+1 PAYOUT
          </span>
        </div>
        <h2 class="mt-3 text-2xl font-extrabold tracking-tight text-slate-950">
          {{
            locale === "en"
              ? "Payment Links + Local Bank Payouts"
              : "Payment Link + Pencairan Bank Lokal"
          }}
        </h2>
        <p class="mt-3 text-sm leading-relaxed text-slate-600">
          {{
            locale === "en"
              ? "Create Payment Links via API or dashboard for SaaS, digital products, and client invoices. Includes Sandbox/Test mode, HMAC-SHA256 webhooks, and T+1 clearing to local bank accounts."
              : "Buat Payment Link via API atau dashboard untuk SaaS, produk digital, dan tagihan klien. Dilengkapi mode Sandbox/Test, webhook HMAC-SHA256, serta kliring T+1 ke rekening lokal."
          }}
        </p>
        <ul class="mt-5 space-y-2 border-t border-slate-200 pt-4 font-mono text-xs text-slate-800">
          <li class="flex items-center gap-2">
            <span class="h-1.5 w-1.5 bg-slate-950" />
            <span>
              {{
                locale === "en"
                  ? "QRIS, Virtual Account, E-Wallet, & Card channels"
                  : "Channel QRIS, Virtual Account, E-Wallet, & Kartu"
              }}
            </span>
          </li>
          <li class="flex items-center gap-2">
            <span class="h-1.5 w-1.5 bg-slate-950" />
            <span>
              {{ locale === "en" ? "Webhook verification via " : "Verifikasi webhook " }}
              <code class="border border-slate-300 bg-slate-100 px-1">x-tertaut-signature</code>
            </span>
          </li>
          <li class="flex items-center gap-2">
            <span class="h-1.5 w-1.5 bg-slate-950" />
            <span>
              {{
                locale === "en"
                  ? "Transaction history, CSV export, & buyer receipts"
                  : "Riwayat transaksi, export CSV, & struk pembeli"
              }}
            </span>
          </li>
        </ul>
      </div>
    </div>
  </section>

  <!-- Alur Kerja Produksi (3 Langkah) -->
  <section class="w-full border-b-2 border-slate-950 bg-amber-50/40 px-0 sm:px-6 lg:px-8">
    <div class="wa-rail px-4 py-12 sm:px-6 sm:py-14">
      <p class="font-mono text-xs font-bold uppercase tracking-widest text-amber-700">
        {{ locale === "en" ? "End-to-End Integration Flow" : "Alur Integrasi End-to-End" }}
      </p>
      <h2 class="mt-2 text-2xl font-extrabold tracking-tight text-slate-950">
        {{
          locale === "en"
            ? "From Payment to Device Verification"
            : "Dari Pembayaran hingga Verifikasi Perangkat"
        }}
      </h2>
      <div class="mt-8 grid gap-4 md:grid-cols-3">
        <div class="wa-card-interactive border-2 border-slate-950 bg-surface p-5">
          <div class="flex items-center justify-between">
            <span
              class="border border-slate-950 bg-amber-300 px-2 py-0.5 font-mono text-[11px] font-extrabold text-slate-950"
            >
              {{ locale === "en" ? "STEP 01" : "LANGKAH 01" }}
            </span>
            <span
              aria-hidden="true"
              class="hidden font-mono text-sm font-bold text-slate-400 md:inline"
              >→</span
            >
          </div>
          <h3 class="mt-3 text-sm font-extrabold text-slate-950">
            {{
              locale === "en"
                ? "Issue a Payment Link or License"
                : "Terbitkan Payment Link atau Lisensi"
            }}
          </h3>
          <p class="mt-1.5 text-xs leading-relaxed text-slate-600">
            <template v-if="locale === 'en'">
              Call <code class="font-mono text-slate-950">tertaut.payments.create()</code> or issue
              license keys from the dashboard for desktop, CLI, or SaaS apps.
            </template>
            <template v-else>
              Panggil <code class="font-mono text-slate-950">tertaut.payments.create()</code> atau
              terbitkan kunci lisensi dari dashboard untuk produk desktop, CLI, maupun SaaS.
            </template>
          </p>
        </div>

        <div class="wa-card-interactive border-2 border-slate-950 bg-surface p-5">
          <div class="flex items-center justify-between">
            <span
              class="border border-slate-950 bg-amber-300 px-2 py-0.5 font-mono text-[11px] font-extrabold text-slate-950"
            >
              {{ locale === "en" ? "STEP 02" : "LANGKAH 02" }}
            </span>
            <span
              aria-hidden="true"
              class="hidden font-mono text-sm font-bold text-slate-400 md:inline"
              >→</span
            >
          </div>
          <h3 class="mt-3 text-sm font-extrabold text-slate-950">
            {{
              locale === "en"
                ? "Verify HMAC & Offline Ed25519"
                : "Verifikasi HMAC & Ed25519 Offline"
            }}
          </h3>
          <p class="mt-1.5 text-xs leading-relaxed text-slate-600">
            <template v-if="locale === 'en'">
              Your server verifies
              <code class="font-mono text-slate-950">x-tertaut-signature</code>, while client apps
              check signed leases in &lt;1 ms without internet.
            </template>
            <template v-else>
              Server Anda memverifikasi
              <code class="font-mono text-slate-950">x-tertaut-signature</code>, sedangkan aplikasi
              klien mengecek signed lease dalam &lt;1 ms tanpa internet.
            </template>
          </p>
        </div>

        <div class="wa-card-interactive border-2 border-slate-950 bg-surface p-5">
          <div class="flex items-center justify-between">
            <span
              class="border border-slate-950 bg-slate-950 px-2 py-0.5 font-mono text-[11px] font-extrabold text-amber-300"
            >
              {{ locale === "en" ? "STEP 03" : "LANGKAH 03" }}
            </span>
            <span aria-hidden="true" class="font-mono text-xs font-bold text-emerald-700">✓</span>
          </div>
          <h3 class="mt-3 text-sm font-extrabold text-slate-950">
            {{
              locale === "en"
                ? "Self-Serve Portal & Fund Payouts"
                : "Portal Mandiri & Pencairan Dana"
            }}
          </h3>
          <p class="mt-1.5 text-xs leading-relaxed text-slate-600">
            <template v-if="locale === 'en'">
              Buyers download releases, view receipts, and unbind HWIDs at
              <code class="font-mono text-slate-950">/portal</code>; developers withdraw funds to
              local banks after T+1 clearing.
            </template>
            <template v-else>
              Pembeli mengunduh rilis, melihat struk, dan melepas HWID di
              <code class="font-mono text-slate-950">/portal</code>; developer menarik saldo ke bank
              lokal setelah kliring T+1.
            </template>
          </p>
        </div>
      </div>
    </div>
  </section>

  <!-- Kenapa Tertaut (Conversion & Value Comparison) -->
  <section class="w-full border-b-2 border-slate-950 px-0 sm:px-6 lg:px-8">
    <div class="wa-rail px-4 py-12 sm:px-6 sm:py-16">
      <div class="max-w-2xl">
        <p class="font-mono text-xs font-semibold uppercase tracking-widest text-amber-700">
          {{
            locale === "en" ? "Why Developers Choose Tertaut" : "Kenapa Developer Memilih Tertaut"
          }}
        </p>
        <h2 class="mt-2 text-2xl font-extrabold tracking-tight text-slate-950">
          {{
            locale === "en"
              ? "Focus on Your Product, Not Licensing & Billing Infrastructure"
              : "Fokus ke Produk Anda, Bukan Infrastruktur Lisensi & Billing"
          }}
        </h2>
      </div>
      <div
        class="mt-8 grid divide-y-2 divide-slate-950 border-2 border-slate-950 bg-surface sm:grid-cols-2 sm:divide-x-2 sm:divide-y-0"
      >
        <div
          class="border-b-2 border-slate-950 p-6 transition-colors hover:bg-amber-50/40 sm:border-b-2"
        >
          <div class="font-mono text-xs font-extrabold uppercase text-amber-700">
            {{ locale === "en" ? "No Per-API-Call Billing" : "Tanpa Tagihan Per API Call" }}
          </div>
          <p class="mt-2 text-sm leading-relaxed text-slate-600">
            {{
              locale === "en"
                ? "Offline Ed25519 validation runs locally on the user's device. Daily license checks never drain your server quota or monthly bill."
                : "Validasi offline Ed25519 berjalan lokal di perangkat pengguna. Trafik validasi harian tidak menguras kuota server atau tagihan bulanan."
            }}
          </p>
        </div>
        <div class="border-b-2 border-slate-950 p-6 transition-colors hover:bg-amber-50/40">
          <div class="font-mono text-xs font-extrabold uppercase text-amber-700">
            {{
              locale === "en"
                ? "One Panel for Licensing & Payments"
                : "Satu Panel untuk Lisensi & Pembayaran"
            }}
          </div>
          <p class="mt-2 text-sm leading-relaxed text-slate-600">
            {{
              locale === "en"
                ? "No need to stitch together separate licensing vendors and payment gateways. Issue keys, create Payment Links, and track balances from one dashboard."
                : "Tidak perlu menggabungkan vendor lisensi terpisah dengan payment gateway. Terbitkan kunci, buat Payment Link, dan pantau saldo dari satu dashboard."
            }}
          </p>
        </div>
        <div
          class="border-b-2 border-slate-950 p-6 transition-colors hover:bg-amber-50/40 sm:border-b-0"
        >
          <div class="font-mono text-xs font-extrabold uppercase text-amber-700">
            {{
              locale === "en"
                ? "Ready for Indonesia & Global Sales"
                : "Siap Jualan di Indonesia & Global"
            }}
          </div>
          <p class="mt-2 text-sm leading-relaxed text-slate-600">
            {{
              locale === "en"
                ? "Supports dual-currency pricing (IDR & USD), local payment channels, HMAC-SHA256 webhooks, and payouts to local bank accounts."
                : "Mendukung harga dual-currency (IDR & USD), kanal pembayaran lokal, webhook HMAC-SHA256, serta pencairan ke rekening bank lokal."
            }}
          </p>
        </div>
        <div class="p-6 transition-colors hover:bg-amber-50/40">
          <div class="font-mono text-xs font-extrabold uppercase text-amber-700">
            {{
              locale === "en"
                ? "Customer Portal Without Manual Support"
                : "Portal Pelanggan Tanpa Support Manual"
            }}
          </div>
          <p class="mt-2 text-sm leading-relaxed text-slate-600">
            <template v-if="locale === 'en'">
              Buyers sign in via magic link at
              <code class="font-mono text-slate-950">/portal</code> to unbind old HWIDs, download
              the latest releases, and grab receipts.
            </template>
            <template v-else>
              Pembeli masuk lewat magic-link di
              <code class="font-mono text-slate-950">/portal</code> untuk melepas HWID perangkat
              lama, mengunduh rilis terbaru, dan mengambil struk.
            </template>
          </p>
        </div>
      </div>
    </div>
  </section>

  <!-- 6 Sektor Target -->
  <section class="w-full border-b-2 border-slate-950 bg-surface px-0 sm:px-6 lg:px-8">
    <div class="wa-rail px-4 py-12 sm:px-6 sm:py-16">
      <p class="font-mono text-xs font-bold uppercase tracking-widest text-amber-700">
        {{ locale === "en" ? "6 Product & Industry Categories" : "6 Kategori Produk & Industri" }}
      </p>
      <h2 class="mt-2 text-2xl font-extrabold tracking-tight text-slate-950">
        {{
          locale === "en"
            ? "Built for Every Software Outside Cloud Vendors"
            : "Dibangun untuk Setiap Software di Luar Cloud Vendor"
        }}
      </h2>
      <div
        class="mt-8 -mx-4 flex snap-x snap-mandatory overflow-x-auto divide-x-2 divide-slate-950 border-y-2 border-slate-950 sm:mx-0 sm:grid sm:grid-cols-2 sm:gap-4 sm:divide-x-0 sm:border-y-0 sm:overflow-visible lg:grid-cols-3"
      >
        <div
          class="wa-card-interactive min-w-[78%] shrink-0 snap-start bg-surface px-4 py-5 sm:min-w-0 sm:border-2 sm:border-slate-950 sm:p-5"
        >
          <span class="font-mono text-[11px] font-extrabold text-amber-700">01</span>
          <h3 class="mt-1 text-sm font-bold text-slate-950">
            {{ locale === "en" ? "Modern Desktop Apps" : "Aplikasi Desktop Modern" }}
          </h3>
          <p class="mt-1.5 text-sm leading-relaxed text-slate-600">
            {{
              locale === "en"
                ? "Tauri, Rust, Electron, Swift, C#/.NET with 2–3 device node-locking & perpetual fallback."
                : "Tauri, Rust, Electron, Swift, C#/.NET dengan node-locked 2–3 device & perpetual fallback."
            }}
          </p>
        </div>
        <div
          class="wa-card-interactive min-w-[78%] shrink-0 snap-start bg-surface px-4 py-5 sm:min-w-0 sm:border-2 sm:border-slate-950 sm:p-5"
        >
          <span class="font-mono text-[11px] font-extrabold text-amber-700">02</span>
          <h3 class="mt-1 text-sm font-bold text-slate-950">
            {{ locale === "en" ? "Audio, Video & CAD/3D Plugins" : "Plugin Audio, Video & CAD/3D" }}
          </h3>
          <p class="mt-1.5 text-sm leading-relaxed text-slate-600">
            {{
              locale === "en"
                ? "VST3/AU/CLAP, Blender, Adobe, & CAD add-ins with strict offline validation & floating seats."
                : "VST3/AU/CLAP, Blender, Adobe, & add-in CAD dengan validasi offline ketat & floating seats."
            }}
          </p>
        </div>
        <div
          class="wa-card-interactive min-w-[78%] shrink-0 snap-start bg-surface px-4 py-5 sm:min-w-0 sm:border-2 sm:border-slate-950 sm:p-5"
        >
          <span class="font-mono text-[11px] font-extrabold text-amber-700">03</span>
          <h3 class="mt-1 text-sm font-bold text-slate-950">
            {{ locale === "en" ? "Local AI & On-Premise Agents" : "AI Lokal & Agen On-Premise" }}
          </h3>
          <p class="mt-1.5 text-sm leading-relaxed text-slate-600">
            {{
              locale === "en"
                ? "Local-first usage metering for inference tokens, GPU duration, and feature gating."
                : "Local-first usage metering untuk token inference, durasi GPU, dan feature gating."
            }}
          </p>
        </div>
        <div
          class="wa-card-interactive min-w-[78%] shrink-0 snap-start bg-surface px-4 py-5 sm:min-w-0 sm:border-2 sm:border-slate-950 sm:p-5"
        >
          <span class="font-mono text-[11px] font-extrabold text-amber-700">04</span>
          <h3 class="mt-1 text-sm font-bold text-slate-950">Enterprise &amp; Air-Gapped</h3>
          <p class="mt-1.5 text-sm leading-relaxed text-slate-600">
            {{
              locale === "en"
                ? "Internet-free challenge-response files/tokens, reseller API, SAML SSO & SCIM, & self-hosted Docker/Helm."
                : "Challenge-response file/token tanpa internet, reseller API, SAML SSO & SCIM, & Docker/Helm self-hosted."
            }}
          </p>
        </div>
        <div
          class="wa-card-interactive min-w-[78%] shrink-0 snap-start bg-surface px-4 py-5 sm:min-w-0 sm:border-2 sm:border-slate-950 sm:p-5"
        >
          <span class="font-mono text-[11px] font-extrabold text-amber-700">05</span>
          <h3 class="mt-1 text-sm font-bold text-slate-950">
            {{
              locale === "en" ? "Commercial CLIs, SDKs & UI Kits" : "CLI, SDK & UI Kit Komersial"
            }}
          </h3>
          <p class="mt-1.5 text-sm leading-relaxed text-slate-600">
            {{
              locale === "en"
                ? "License-Gated Package Proxy (npm, Cargo, Composer, Docker, GitHub) with auto-revoke on refund."
                : "License-Gated Package Proxy (npm, Cargo, Composer, Docker, GitHub) dengan auto-revoke saat refund."
            }}
          </p>
        </div>
        <div
          class="wa-card-interactive min-w-[78%] shrink-0 snap-start bg-surface px-4 py-5 sm:min-w-0 sm:border-2 sm:border-slate-950 sm:p-5"
        >
          <span class="font-mono text-[11px] font-extrabold text-amber-700">06</span>
          <h3 class="mt-1 text-sm font-bold text-slate-950">
            {{
              locale === "en" ? "B2B/POS Android & Embedded IoT" : "Android B2B/POS & Embedded IoT"
            }}
          </h3>
          <p class="mt-1.5 text-sm leading-relaxed text-slate-600">
            {{
              locale === "en"
                ? "Offline activation for kiosks/POS & feature-on-demand on ARM/Linux embedded hardware."
                : "Aktivasi offline untuk kiosk/POS & feature-on-demand pada perangkat keras ARM/Linux embedded."
            }}
          </p>
        </div>
      </div>
    </div>
  </section>

  <!-- Closing CTA Band -->
  <section class="wa-dark-grid w-full bg-slate-950 px-0 text-white sm:px-6 lg:px-8">
    <div
      class="wa-rail flex flex-col justify-between gap-6 px-4 py-12 sm:px-6 sm:py-16 md:flex-row md:items-center md:border-x md:border-slate-800"
    >
      <div class="max-w-xl">
        <p class="font-mono text-xs font-bold uppercase tracking-widest text-amber-400">
          {{ locale === "en" ? "Production Ready" : "Siap Dipakai di Produksi" }}
        </p>
        <h2 class="mt-2 text-2xl font-extrabold tracking-tight text-white sm:text-3xl">
          {{
            locale === "en"
              ? "Start with 250 free activations and 1 GB Package Proxy."
              : "Mulai dengan 250 aktivasi gratis dan 1 GB Package Proxy."
          }}
        </h2>
      </div>
      <div class="flex flex-col gap-3 sm:flex-row">
        <a
          href="/dashboard/"
          class="wa-btn-neo inline-flex min-h-[44px] items-center justify-center border-2 border-amber-300 bg-amber-300 px-5 py-2.5 text-sm font-extrabold text-slate-950 transition hover:-translate-y-0.5 hover:bg-amber-400"
        >
          {{ locale === "en" ? "Open Dashboard" : "Buka Dashboard" }}
        </a>
        <a
          href="/pricing/"
          class="inline-flex min-h-[44px] items-center justify-center border-2 border-slate-700 bg-slate-900 px-5 py-2.5 text-sm font-bold text-white transition hover:-translate-y-0.5 hover:border-slate-500"
        >
          {{ locale === "en" ? "View Pricing" : "Lihat Harga" }}
        </a>
      </div>
    </div>
  </section>
</template>
