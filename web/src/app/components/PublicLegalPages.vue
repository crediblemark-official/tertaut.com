<script setup lang="ts">
import { ref } from "vue";
import { useI18n } from "../composables/useI18n";

defineProps<{
  page: "about" | "privacy" | "terms" | "contact";
}>();

const { locale } = useI18n();
const contactName = ref("");
const contactTopic = ref("SDK & Licensing");
const contactMsg = ref("");

function submitContact() {
  const isLegal =
    contactTopic.value === "Privacy & Legal" || contactTopic.value === "Privasi & Legal";
  const to = isLegal ? "legal@tertaut.com" : "support@tertaut.com";
  const subject = encodeURIComponent(`[${contactTopic.value}] ${contactName.value.trim()}`);
  const body = encodeURIComponent(
    `${contactMsg.value.trim()}\n\n--\n${locale.value === "en" ? "Sender" : "Pengirim"}: ${contactName.value.trim()}`
  );
  window.location.href = `mailto:${to}?subject=${subject}&body=${body}`;
}
</script>

<template>
  <!-- ABOUT -->
  <template v-if="page === 'about'">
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
          <div class="mt-0.5 text-xs text-slate-600">
            Rust, TS, Python, Go, JVM, C++, .NET, Swift
          </div>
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

  <!-- PRIVACY -->
  <template v-else-if="page === 'privacy'">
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

  <!-- TERMS -->
  <template v-else-if="page === 'terms'">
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

  <!-- CONTACT -->
  <template v-else>
    <section class="w-full border-b-2 border-slate-950 px-0 sm:px-6 lg:px-8">
      <div class="wa-rail px-4 py-12 sm:px-6 sm:py-16">
        <div class="max-w-3xl">
          <p class="font-mono text-xs font-semibold uppercase tracking-widest text-amber-700">
            {{ locale === "en" ? "Contact Us" : "Hubungi Kami · Contact" }}
          </p>
          <h1 class="mt-2 text-3xl font-extrabold tracking-tight text-slate-950 sm:text-4xl">
            {{ locale === "en" ? "Contact & Support" : "Kontak & Dukungan Tertaut" }}
          </h1>
          <p class="mt-3 text-sm leading-relaxed text-slate-600 sm:text-base">
            {{
              locale === "en"
                ? "Need help with SDK integration, Managed Payment payouts, or enterprise & compliance inquiries? Reach our official channels below."
                : "Butuh bantuan integrasi SDK, kendala pencairan Managed Payment, atau pertanyaan kepatuhan dan enterprise? Hubungi kanal resmi kami di bawah ini."
            }}
          </p>
        </div>
      </div>
    </section>

    <section class="w-full border-b-2 border-slate-950 bg-surface px-0 sm:px-6 lg:px-8">
      <div
        class="wa-rail grid divide-y-2 divide-slate-950 md:grid-cols-12 md:divide-x-2 md:divide-y-0"
      >
        <div class="space-y-6 px-4 py-10 sm:px-8 md:col-span-5">
          <div>
            <p class="font-mono text-xs font-bold uppercase tracking-widest text-amber-700">
              {{ locale === "en" ? "Official Channels" : "Kanal Resmi" }}
            </p>
            <h2 class="mt-2 text-lg font-extrabold text-slate-950">PT Retas Lintas Batas</h2>
            <p class="mt-1 text-xs text-slate-600">
              {{
                locale === "en"
                  ? "Support hours: Monday–Friday, 09:00–17:00 WIB (UTC+7)."
                  : "Jam operasional dukungan: Senin–Jumat, 09.00–17.00 WIB."
              }}
            </p>
          </div>

          <div class="space-y-3 border-2 border-slate-950 bg-slate-50 p-4 text-xs">
            <div>
              <div class="font-mono font-bold uppercase text-slate-500">
                {{ locale === "en" ? "Technical & SDK Support" : "Dukungan Teknis & SDK" }}
              </div>
              <a
                href="mailto:support@tertaut.com"
                class="mt-0.5 inline-block font-mono text-sm font-bold text-slate-950 underline"
              >
                support@tertaut.com
              </a>
            </div>
            <div class="border-t border-slate-300 pt-3">
              <div class="font-mono font-bold uppercase text-slate-500">
                {{ locale === "en" ? "Legal, Privacy & Compliance" : "Legal, Privasi & Kepatuhan" }}
              </div>
              <a
                href="mailto:legal@tertaut.com"
                class="mt-0.5 inline-block font-mono text-sm font-bold text-slate-950 underline"
              >
                legal@tertaut.com
              </a>
            </div>
            <div class="border-t border-slate-300 pt-3">
              <div class="font-mono font-bold uppercase text-slate-500">
                {{ locale === "en" ? "Quick Links" : "Tautan Cepat" }}
              </div>
              <div class="mt-1.5 flex flex-wrap gap-3 font-semibold">
                <a href="/docs/" class="text-amber-700 underline">
                  {{ locale === "en" ? "Docs" : "Dokumentasi" }}
                </a>
                <a href="/portal/" class="text-amber-700 underline">
                  {{ locale === "en" ? "Customer Portal" : "Portal Pelanggan" }}
                </a>
                <a href="/pricing/" class="text-amber-700 underline">
                  {{ locale === "en" ? "Pricing" : "Harga" }}
                </a>
              </div>
            </div>
          </div>
        </div>

        <div class="px-4 py-10 sm:px-8 md:col-span-7">
          <p class="font-mono text-xs font-bold uppercase tracking-widest text-amber-700">
            {{ locale === "en" ? "Quick Message" : "Kirim Pesan Cepat" }}
          </p>
          <h2 class="mt-2 text-lg font-extrabold text-slate-950">
            {{ locale === "en" ? "Tell Us What You Need" : "Tulis Kebutuhan Anda" }}
          </h2>
          <form @submit.prevent="submitContact" class="mt-4 space-y-4">
            <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
              <div class="space-y-1.5">
                <label
                  for="ct-name"
                  class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
                >
                  {{ locale === "en" ? "Name / Company" : "Nama / Perusahaan" }}
                </label>
                <input
                  id="ct-name"
                  v-model="contactName"
                  type="text"
                  required
                  :placeholder="locale === 'en' ? 'Alex · Acme Studio' : 'Budi · Studio Karya'"
                  class="min-h-[44px] w-full rounded-none border-[1.5px] border-slate-950 bg-surface px-3 text-sm text-slate-950 focus:bg-amber-50/40 focus:outline-none"
                />
              </div>
              <div class="space-y-1.5">
                <label
                  for="ct-topic"
                  class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
                >
                  {{ locale === "en" ? "Topic" : "Topik" }}
                </label>
                <select
                  id="ct-topic"
                  v-model="contactTopic"
                  class="min-h-[44px] w-full rounded-none border-[1.5px] border-slate-950 bg-surface px-3 text-sm text-slate-950 focus:bg-amber-50/40 focus:outline-none"
                >
                  <option value="SDK & Licensing">
                    {{
                      locale === "en" ? "SDK & Licensing Integration" : "Integrasi SDK & Lisensi"
                    }}
                  </option>
                  <option value="Managed Payment & Payout">Managed Payment &amp; Payout</option>
                  <option value="Enterprise / Self-Hosted">Enterprise / Self-Hosted</option>
                  <option value="Privacy & Legal">
                    {{ locale === "en" ? "Privacy & Legal" : "Privasi & Legal" }}
                  </option>
                </select>
              </div>
            </div>

            <div class="space-y-1.5">
              <label
                for="ct-msg"
                class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
              >
                {{ locale === "en" ? "Message" : "Pesan" }}
              </label>
              <textarea
                id="ct-msg"
                v-model="contactMsg"
                rows="4"
                required
                :placeholder="
                  locale === 'en'
                    ? 'Describe your issue, App ID (if any), or question...'
                    : 'Jelaskan kendala, App ID (jika ada), atau pertanyaan Anda...'
                "
                class="w-full rounded-none border-[1.5px] border-slate-950 bg-surface p-3 text-sm text-slate-950 focus:bg-amber-50/40 focus:outline-none"
              ></textarea>
            </div>

            <button
              type="submit"
              class="inline-flex min-h-[44px] items-center justify-center rounded-none border-2 border-slate-950 bg-amber-400 px-5 py-2.5 text-xs font-extrabold text-slate-950 wa-btn-neo transition hover:bg-amber-300"
            >
              {{ locale === "en" ? "Open in Email App" : "Buka di Aplikasi Email" }}
            </button>
          </form>
        </div>
      </div>
    </section>
  </template>
</template>
