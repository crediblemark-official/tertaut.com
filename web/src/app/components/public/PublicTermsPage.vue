<script setup lang="ts">
import { useI18n } from "../../composables/useI18n";

const { locale } = useI18n();
</script>

<template>
  <section class="w-full border-b-2 border-slate-950 px-0 sm:px-6 lg:px-8">
    <div class="wa-rail px-4 py-12 sm:px-6 sm:py-16">
      <div class="max-w-3xl">
        <p class="font-mono text-xs font-semibold uppercase tracking-widest text-amber-700">
          {{ locale === "en" ? "Terms of Service" : "Syarat & Ketentuan · Terms of Service" }}
        </p>
        <h1 class="mt-2 text-3xl font-extrabold tracking-tight text-slate-950 sm:text-4xl">
          {{ locale === "en" ? "Tertaut Terms of Service" : "Ketentuan Layanan Tertaut" }}
        </h1>
        <p class="mt-3 font-mono text-xs text-slate-600">
          {{
            locale === "en"
              ? "Operator: PT Retas Lintas Batas · Last updated: December 2026"
              : "Pengelola: PT Retas Lintas Batas · Terakhir diperbarui: Desember 2026"
          }}
        </p>
      </div>
    </div>
  </section>

  <section class="w-full border-b-2 border-slate-950 bg-surface px-0 sm:px-6 lg:px-8">
    <div class="wa-rail divide-y-2 divide-slate-950">
      <article class="px-4 py-8 sm:px-8">
        <h2 class="text-lg font-extrabold text-slate-950">
          {{ locale === "en" ? "1. Scope of Service" : "1. Ruang Lingkup Layanan" }}
        </h2>
        <p class="mt-3 text-sm leading-relaxed text-slate-700">
          {{
            locale === "en"
              ? "By registering or using tertaut.com, you agree to these terms with PT Retas Lintas Batas. Tertaut provides Ed25519 software licensing infrastructure, Package Proxy distribution, and Managed Payment (Payment Links and local payouts) for lawful digital products."
              : "Dengan mendaftar atau menggunakan layanan tertaut.com, Anda menyetujui ketentuan ini dengan PT Retas Lintas Batas. Tertaut menyediakan infrastruktur manajemen lisensi perangkat lunak berbasis Ed25519, Package Proxy, serta layanan Managed Payment (Payment Link dan pencairan dana) untuk penjualan produk digital yang sah."
          }}
        </p>
      </article>

      <article class="px-4 py-8 sm:px-8">
        <h2 class="text-lg font-extrabold text-slate-950">
          {{
            locale === "en"
              ? "2. Accounts, API Keys & Vendor Obligations"
              : "2. Akun, API Key, & Kewajiban Vendor"
          }}
        </h2>
        <ul class="mt-3 list-disc space-y-2 pl-5 text-sm leading-relaxed text-slate-700">
          <li>
            {{
              locale === "en"
                ? "You are responsible for safeguarding your account credentials, API keys (tt_secret_*, mp_*), and webhook secrets."
                : "Anda bertanggung jawab menjaga kerahasiaan kredensial akun, API key (tt_secret_*, mp_*), dan webhook secret milik produk Anda."
            }}
          </li>
          <li>
            {{
              locale === "en"
                ? "You warrant that software or packages distributed through Tertaut do not contain malware, infringe third-party IP, or violate Indonesian law."
                : "Anda menjamin perangkat lunak atau paket yang didistribusikan melalui Tertaut tidak mengandung malware, tidak melanggar hak cipta pihak lain, dan tidak melanggar hukum di Indonesia."
            }}
          </li>
          <li>
            {{
              locale === "en"
                ? "Activation quotas and Package Proxy bandwidth follow your active subscription plan limits."
                : "Penggunaan kuota aktivasi dan bandwidth Package Proxy mengikuti batas paket langganan yang aktif pada akun Anda."
            }}
          </li>
        </ul>
      </article>

      <article class="px-4 py-8 sm:px-8">
        <h2 class="text-lg font-extrabold text-slate-950">
          {{
            locale === "en"
              ? "3. Managed Payment, Fees & Payouts"
              : "3. Managed Payment, Biaya, & Pencairan"
          }}
        </h2>
        <ul class="mt-3 list-disc space-y-2 pl-5 text-sm leading-relaxed text-slate-700">
          <li>
            {{
              locale === "en"
                ? "Payments are processed through our Bank Indonesia-licensed Payment Gateway partner (Xendit). Net vendor proceeds reflect channel fees (MDR/processing fee and applicable VAT) and platform fees per your plan."
                : "Transaksi pembayaran diproses melalui mitra Payment Gateway berizin Bank Indonesia (Xendit). Nilai bersih yang masuk ke saldo vendor sudah memperhitungkan biaya channel pembayaran (MDR/processing fee dan PPN terkait) serta biaya platform sesuai paket Anda."
            }}
          </li>
          <li>
            {{
              locale === "en"
                ? "Funds are subject to standard clearing/settlement windows before becoming eligible for payout to your registered local bank account or e-wallet."
                : "Dana transaksi tunduk pada masa kliring/settlement sebelum berstatus siap dicairkan ke rekening bank atau e-wallet lokal terdaftar."
            }}
          </li>
          <li>
            {{
              locale === "en"
                ? "Tertaut may temporarily hold or review transactions flagged for fraud, chargebacks, or payment abuse."
                : "Tertaut berhak menahan sementara atau meninjau transaksi yang terindikasi penipuan, chargeback, atau penyalahgunaan sistem pembayaran."
            }}
          </li>
        </ul>
      </article>

      <article class="px-4 py-8 sm:px-8">
        <h2 class="text-lg font-extrabold text-slate-950">
          {{
            locale === "en"
              ? "4. Termination & Governing Law"
              : "4. Penghentian Layanan & Hukum Berlaku"
          }}
        </h2>
        <p class="mt-3 text-sm leading-relaxed text-slate-700">
          {{
            locale === "en"
              ? "Tertaut may suspend or terminate accounts that violate these terms or payment partner rules. These terms are governed by the laws of the Republic of Indonesia. Legal inquiries may be sent via our "
              : "Tertaut dapat menangguhkan atau menutup akses akun yang terbukti melanggar ketentuan ini atau ketentuan mitra sistem pembayaran. Ketentuan ini diatur dan ditafsirkan berdasarkan hukum Negara Kesatuan Republik Indonesia. Pertanyaan hukum dapat dikirim melalui halaman "
          }}
          <a href="/contact/" class="font-bold text-amber-700 underline">
            {{ locale === "en" ? "Contact page" : "Kontak" }}
          </a>
          {{ locale === "en" ? " or " : " atau " }}
          <a
            href="mailto:legal@tertaut.com"
            class="font-mono font-semibold text-slate-950 underline"
          >
            legal@tertaut.com </a
          >.
        </p>
      </article>
    </div>
  </section>
</template>
