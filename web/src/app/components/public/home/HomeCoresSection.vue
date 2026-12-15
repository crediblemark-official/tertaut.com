<script setup lang="ts">
import { useI18n } from "../../../composables/useI18n";

const { locale } = useI18n();
</script>

<template>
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
</template>
