<script setup lang="ts">
import { useI18n } from "../../../composables/useI18n";

const { locale } = useI18n();
</script>

<template>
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
              ? "Validate Ed25519 licenses offline on the user's device in <1 ms, while accepting QRIS, Virtual Accounts, and local bank payouts from one API."
              : "Validasi lisensi offline Ed25519 di perangkat pengguna dalam <1 ms, sambil menerima QRIS, Virtual Account, dan pencairan bank lokal lewat satu API."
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
          src="/hero-visual.webp"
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
</template>
