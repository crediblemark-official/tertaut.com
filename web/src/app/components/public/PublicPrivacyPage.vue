<script setup lang="ts">
import { useI18n } from "../../composables/useI18n";

const { locale } = useI18n();
</script>

<template>
  <section class="w-full border-b-2 border-slate-950 px-0 sm:px-6 lg:px-8">
    <div class="wa-rail px-4 py-12 sm:px-6 sm:py-16">
      <div class="max-w-3xl">
        <p class="font-mono text-xs font-semibold uppercase tracking-widest text-amber-700">
          {{ locale === "en" ? "Privacy Policy" : "Kebijakan Privasi · Privacy Policy" }}
        </p>
        <h1 class="mt-2 text-3xl font-extrabold tracking-tight text-slate-950 sm:text-4xl">
          {{ locale === "en" ? "Tertaut Privacy Policy" : "Kebijakan Privasi Tertaut" }}
        </h1>
        <p class="mt-3 font-mono text-xs text-slate-600">
          {{
            locale === "en"
              ? "Controller: PT Retas Lintas Batas · Last updated: December 2026"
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
          {{ locale === "en" ? "1. Information We Collect" : "1. Data yang Kami Kumpulkan" }}
        </h2>
        <ul class="mt-3 list-disc space-y-2 pl-5 text-sm leading-relaxed text-slate-700">
          <li>
            <strong>{{ locale === "en" ? "Vendor Account Data:" : "Data Akun Vendor:" }}</strong>
            {{
              locale === "en"
                ? "name, email address, authentication credentials, product settings, and payout bank details."
                : "nama, alamat email, kredensial autentikasi, serta pengaturan produk dan rekening tujuan pencairan."
            }}
          </li>
          <li>
            <strong>{{
              locale === "en" ? "Customer & License Data:" : "Data Pelanggan & Lisensi:"
            }}</strong>
            {{
              locale === "en"
                ? "buyer email, license keys, activation status, expiration dates, and vendor-defined plan metadata."
                : "email pembeli, kunci lisensi, status aktivasi, tanggal kedaluwarsa, serta metadata paket yang diterbitkan vendor."
            }}
          </li>
          <li>
            <strong>{{
              locale === "en" ? "Device Fingerprint (HWID):" : "Sidik Jari Perangkat (HWID):"
            }}</strong>
            {{
              locale === "en"
                ? "sent as a cryptographic hash (SHA-256 hwid_<32 hex>), never raw machine identifiers."
                : "dikirim ke server dalam bentuk hash kriptografis (SHA-256 format hwid_<32 hex>), bukan data identitas mesin mentah."
            }}
          </li>
          <li>
            <strong>{{
              locale === "en" ? "Payment Transaction Data:" : "Data Transaksi Pembayaran:"
            }}</strong>
            {{
              locale === "en"
                ? "order ID, amount, payment channel (QRIS, VA, E-Wallet), and settlement status from our licensed Payment Gateway partner (Xendit). Tertaut never stores credit card numbers or banking PINs."
                : "ID pesanan, nominal, metode pembayaran (QRIS, VA, E-Wallet), dan status settlement dari mitra Payment Gateway berizin (Xendit). Tertaut tidak menyimpan nomor kartu kredit atau kredensial perbankan pembeli."
            }}
          </li>
          <li>
            <strong>{{
              locale === "en" ? "Security & Audit Logs:" : "Log Keamanan & Audit:"
            }}</strong>
            {{
              locale === "en"
                ? "IP addresses, API timestamps, and hash-chained audit records for abuse prevention and system integrity."
                : "alamat IP, stempel waktu permintaan API, dan rekaman audit untuk pencegahan penyalahgunaan serta integritas sistem."
            }}
          </li>
        </ul>
      </article>

      <article class="px-4 py-8 sm:px-8">
        <h2 class="text-lg font-extrabold text-slate-950">
          {{ locale === "en" ? "2. How We Use Data" : "2. Tujuan Penggunaan Data" }}
        </h2>
        <p class="mt-3 text-sm leading-relaxed text-slate-700">
          {{
            locale === "en"
              ? "Data is used solely to operate Ed25519 licensing, enforce seat limits, process Payment Links and vendor payouts, deliver customer portal emails or transaction notifications, and comply with legal obligations and fraud prevention. We never sell or rent personal data to third parties."
              : "Data digunakan semata-mata untuk mengoperasikan layanan lisensi Ed25519, memverifikasi batas perangkat/seat, memproses Payment Link dan pencairan saldo vendor, mengirim email portal pelanggan atau notifikasi transaksi, serta memenuhi kewajiban hukum dan pencegahan penipuan. Kami tidak menjual atau menyewakan data pribadi kepada pihak ketiga."
          }}
        </p>
      </article>

      <article class="px-4 py-8 sm:px-8">
        <h2 class="text-lg font-extrabold text-slate-950">
          {{ locale === "en" ? "3. Security & Retention" : "3. Keamanan & Penyimpanan Data" }}
        </h2>
        <p class="mt-3 text-sm leading-relaxed text-slate-700">
          {{
            locale === "en"
              ? "API traffic is encrypted via TLS. License signing uses asymmetric Ed25519 keys, and webhooks are signed with HMAC-SHA256. Data is retained while your account is active or as required for financial reconciliation and Indonesian law."
              : "Komunikasi API dilindungi enkripsi TLS. Kunci penandatanganan lisensi menggunakan skema asimetris Ed25519, dan notifikasi webhook ditandatangani dengan HMAC-SHA256. Data disimpan selama akun aktif atau selama diperlukan untuk rekonsiliasi keuangan dan kepatuhan hukum yang berlaku di Indonesia."
          }}
        </p>
      </article>

      <article class="px-4 py-8 sm:px-8">
        <h2 class="text-lg font-extrabold text-slate-950">
          {{
            locale === "en"
              ? "4. Your Rights & Privacy Contact"
              : "4. Hak Pengguna & Kontak Privasi"
          }}
        </h2>
        <p class="mt-3 text-sm leading-relaxed text-slate-700">
          {{
            locale === "en"
              ? "You may request access, correction, or deletion of your personal data under Indonesia's Personal Data Protection Law (UU PDP). Contact us via our "
              : "Anda berhak meminta akses, pembaruan, atau penghapusan data pribadi Anda sesuai ketentuan UU Perlindungan Data Pribadi (UU PDP) di Indonesia. Hubungi kami melalui halaman "
          }}
          <a href="/contact/" class="font-bold text-amber-700 underline">
            {{ locale === "en" ? "Contact page" : "Kontak" }}
          </a>
          {{ locale === "en" ? " or email " : " atau email ke " }}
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
