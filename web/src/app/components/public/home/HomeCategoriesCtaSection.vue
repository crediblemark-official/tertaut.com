<script setup lang="ts">
import { useI18n } from "../../../composables/useI18n";

const { locale } = useI18n();
</script>

<template>
  <!-- 6 Sektor Target -->
  <section class="w-full border-b-2 border-slate-950 bg-surface px-0 sm:px-6 lg:px-8">
    <div class="wa-rail px-4 py-12 sm:px-6 sm:py-16">
      <p class="font-mono text-xs font-bold uppercase tracking-widest text-amber-700">
        {{ locale === "en" ? "6 Product & Industry Categories" : "6 Kategori Produk & Industri" }}
      </p>
      <h2 class="mt-2 text-2xl font-extrabold tracking-tight text-slate-950">
        {{
          locale === "en"
            ? "6 software categories built for Tertaut"
            : "6 kategori produk yang menggunakan Tertaut"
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
            {{ locale === "en" ? "Modern desktop apps" : "Aplikasi desktop modern" }}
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
            {{ locale === "en" ? "Audio, video & CAD/3D plugins" : "Plugin audio, video & CAD/3D" }}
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
            {{ locale === "en" ? "Local AI & on-premise agents" : "AI lokal & agen on-premise" }}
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
          <h3 class="mt-1 text-sm font-bold text-slate-950">
            {{ locale === "en" ? "Enterprise & air-gapped" : "Enterprise & air-gapped" }}
          </h3>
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
              locale === "en" ? "Commercial CLIs, SDKs & UI kits" : "CLI, SDK & UI kit komersial"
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
              locale === "en" ? "B2B/POS Android & embedded IoT" : "Android B2B/POS & embedded IoT"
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
