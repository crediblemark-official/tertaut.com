<script setup lang="ts">
import { useI18n } from "../../../composables/useI18n";

const { locale } = useI18n();
</script>

<template>
  <!-- Siklus Permintaan Teknis -->
  <section class="w-full border-b-2 border-slate-950 bg-amber-50/40 px-0 sm:px-6 lg:px-8">
    <div class="wa-rail px-4 py-12 sm:px-6 sm:py-14">
      <p class="font-mono text-xs font-bold uppercase tracking-widest text-amber-700">
        {{ locale === "en" ? "Request Lifecycle" : "Siklus Permintaan API & SDK" }}
      </p>
      <h2 class="mt-2 text-2xl font-extrabold tracking-tight text-slate-950">
        {{
          locale === "en"
            ? "From checkout API call to offline device check"
            : "Dari panggilan API checkout hingga cek perangkat offline"
        }}
      </h2>
      <div class="mt-8 grid gap-4 md:grid-cols-3">
        <div class="wa-card-interactive border-2 border-slate-950 bg-surface p-5">
          <div class="flex items-center justify-between">
            <span
              class="border border-slate-950 bg-amber-300 px-2 py-0.5 font-mono text-[11px] font-extrabold text-slate-950"
            >
              POST /v1/payments/links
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
                ? "Create a Payment Link or license"
                : "Buat Payment Link atau lisensi"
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
              HMAC + Ed25519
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
                ? "Verify webhook and offline lease"
                : "Verifikasi webhook dan lease offline"
            }}
          </h3>
          <p class="mt-1.5 text-xs leading-relaxed text-slate-600">
            <template v-if="locale === 'en'">
              Your server checks <code class="font-mono text-slate-950">x-tertaut-signature</code>,
              and client apps verify signed leases in &lt;1 ms without internet.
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
              /portal + T+1
            </span>
            <span aria-hidden="true" class="font-mono text-xs font-bold text-emerald-700">✓</span>
          </div>
          <h3 class="mt-3 text-sm font-extrabold text-slate-950">
            {{
              locale === "en"
                ? "Self-serve portal and bank payout"
                : "Portal mandiri dan pencairan dana"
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

  <!-- Kenapa Tertaut -->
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
              ? "Local license checks and local bank payouts in one dashboard."
              : "Satu infrastruktur untuk validasi lisensi lokal dan pencairan pembayaran."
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
            {{ locale === "en" ? "No per-API-call billing" : "Tanpa tagihan per API call" }}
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
                ? "One panel for licensing and payments"
                : "Satu panel untuk lisensi dan pembayaran"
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
                ? "Ready for Indonesia and global sales"
                : "Siap jualan di Indonesia dan global"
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
                ? "Customer portal without manual support"
                : "Portal pelanggan tanpa support manual"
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
</template>
