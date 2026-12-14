<script setup lang="ts">
import { useI18n } from "../../composables/useI18n";

const { locale } = useI18n();
</script>

<template>
  <section class="w-full border-b-2 border-slate-950 px-0 sm:px-6 lg:px-8">
    <div class="wa-rail px-4 py-12 sm:px-6 sm:py-16">
      <div class="max-w-3xl">
        <p class="font-mono text-xs font-semibold uppercase tracking-widest text-amber-700">
          {{ locale === "en" ? "About Tertaut" : "Tentang Tertaut" }}
        </p>
        <h1 class="mt-2 text-3xl font-extrabold tracking-tight text-slate-950 sm:text-4xl">
          {{
            locale === "en"
              ? "Licensing & Payment Infrastructure in One Platform."
              : "Infrastruktur Lisensi & Pembayaran dalam Satu Platform."
          }}
        </h1>
        <p class="mt-4 text-sm leading-relaxed text-slate-600 sm:text-base">
          {{
            locale === "en"
              ? "Tertaut is built for software developers, indie hackers, and product teams who want to sell desktop apps, CLIs, web plugins, or SaaS without building cryptographic licensing and payment gateways from scratch."
              : "Tertaut dibangun untuk developer, indie hacker, dan tim software yang ingin menjual aplikasi desktop, CLI, plugin web, maupun layanan SaaS tanpa harus merakit sistem lisensi kriptografis dan payment gateway dari nol."
          }}
        </p>
      </div>
    </div>

    <div
      class="wa-rail grid grid-cols-2 divide-x-2 divide-y-2 divide-slate-950 border-t-2 border-slate-950 bg-surface sm:grid-cols-4 sm:divide-y-0"
    >
      <div class="px-4 py-4 sm:px-6">
        <div class="font-mono text-lg font-extrabold text-slate-950 sm:text-xl">&lt;1 ms</div>
        <div class="mt-0.5 text-xs text-slate-600">
          {{ locale === "en" ? "Ed25519 offline verification" : "Verifikasi offline Ed25519" }}
        </div>
      </div>
      <div class="px-4 py-4 sm:px-6">
        <div class="font-mono text-lg font-extrabold text-slate-950 sm:text-xl">
          {{ locale === "en" ? "6 Models" : "6 Model" }}
        </div>
        <div class="mt-0.5 text-xs text-slate-600">
          {{ locale === "en" ? "Node-locked to Air-gap" : "Node-locked hingga Air-gap" }}
        </div>
      </div>
      <div class="px-4 py-4 sm:px-6">
        <div class="font-mono text-lg font-extrabold text-slate-950 sm:text-xl">8 SDK</div>
        <div class="mt-0.5 text-xs text-slate-600">Rust, TS, Python, Go, JVM, C++, .NET, Swift</div>
      </div>
      <div class="px-4 py-4 sm:px-6">
        <div class="font-mono text-lg font-extrabold text-slate-950 sm:text-xl">
          {{ locale === "en" ? "Local MoR" : "MoR Lokal" }}
        </div>
        <div class="mt-0.5 text-xs text-slate-600">
          {{
            locale === "en"
              ? "QRIS, VA, E-Wallet & IDR payouts"
              : "QRIS, VA, E-Wallet & pencairan IDR"
          }}
        </div>
      </div>
    </div>
  </section>

  <section class="w-full border-b-2 border-slate-950 bg-surface px-0 sm:px-6 lg:px-8">
    <div
      class="wa-rail grid divide-y-2 divide-slate-950 md:grid-cols-2 md:divide-x-2 md:divide-y-0"
    >
      <div class="px-4 py-10 sm:px-8 sm:py-12">
        <p class="font-mono text-xs font-bold uppercase tracking-widest text-amber-700">
          {{ locale === "en" ? "Two Core Engines" : "Dua Core Engine" }}
        </p>
        <h2 class="mt-2 text-xl font-extrabold tracking-tight text-slate-950 sm:text-2xl">
          Ed25519 Licensing &amp; Managed Payment
        </h2>
        <p class="mt-3 text-sm leading-relaxed text-slate-600">
          {{
            locale === "en"
              ? "Our first core handles license key issuance, offline Ed25519 signed leases, deterministic HWID binding, and a paid Package Proxy for npm, Cargo, and Docker distribution."
              : "Core pertama menangani penerbitan kunci lisensi, signed lease Ed25519 untuk validasi tanpa internet, pengikatan HWID, serta Package Proxy untuk distribusi paket npm, Cargo, dan Docker berbayar."
          }}
        </p>
        <p class="mt-3 text-sm leading-relaxed text-slate-600">
          {{
            locale === "en"
              ? "Our second core provides ready-to-use Payment Links (QRIS, Virtual Account, E-Wallet), HMAC-SHA256 webhooks, automated ledger accounting, and payouts to local bank accounts."
              : "Core kedua menyediakan Payment Link siap pakai (QRIS, Virtual Account, E-Wallet), webhook HMAC-SHA256, pencatatan ledger otomatis, dan pencairan dana ke rekening bank lokal."
          }}
        </p>
      </div>

      <div class="px-4 py-10 sm:px-8 sm:py-12">
        <p class="font-mono text-xs font-bold uppercase tracking-widest text-amber-700">
          {{ locale === "en" ? "Operating Entity" : "Entitas Pengelola" }}
        </p>
        <h2 class="mt-2 text-xl font-extrabold tracking-tight text-slate-950 sm:text-2xl">
          PT Retas Lintas Batas
        </h2>
        <p class="mt-3 text-sm leading-relaxed text-slate-600">
          {{
            locale === "en"
              ? "tertaut.com is operated by PT Retas Lintas Batas, a registered Indonesian legal entity (Perseroan Perorangan, KBLI 63122 & 62019) governed by the laws of the Republic of Indonesia."
              : "Platform tertaut.com dikelola oleh PT Retas Lintas Batas, badan hukum resmi di Indonesia (Perseroan Perorangan, KBLI 63122 & 62019) yang beroperasi di bawah hukum Negara Kesatuan Republik Indonesia."
          }}
        </p>
        <p class="mt-3 text-sm leading-relaxed text-slate-600">
          {{
            locale === "en"
              ? "Electronic payments are processed in partnership with Bank Indonesia-licensed payment gateways to ensure transaction security and compliant settlement."
              : "Pemrosesan pembayaran elektronik dijalankan bekerja sama dengan penyelenggara payment gateway berizin Bank Indonesia sehingga keamanan transaksi dan penyelesaian dana terjaga."
          }}
        </p>
        <div class="mt-6 flex flex-wrap gap-3">
          <a
            href="/docs/"
            class="inline-flex min-h-[44px] items-center justify-center rounded-none border-2 border-slate-950 bg-slate-950 px-4 py-2 text-xs font-bold text-white wa-btn-neo-dark transition hover:bg-slate-900"
          >
            {{ locale === "en" ? "Read Documentation" : "Baca Dokumentasi" }}
          </a>
          <a
            href="/contact/"
            class="inline-flex min-h-[44px] items-center justify-center rounded-none border-2 border-slate-950 bg-surface px-4 py-2 text-xs font-bold text-slate-950 wa-btn-neo transition hover:bg-slate-50"
          >
            {{ locale === "en" ? "Contact Us" : "Hubungi Kami" }}
          </a>
        </div>
      </div>
    </div>
  </section>
</template>
