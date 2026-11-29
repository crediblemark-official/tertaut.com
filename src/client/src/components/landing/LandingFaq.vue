<script setup lang="ts">
import { ref } from "vue";
import { ChevronDown } from "lucide-vue-next";

const faqs = [
  {
    q: "Apakah saya harus memiliki PT atau CV untuk mulai berjualan?",
    a: "Tidak perlu. Tertaut menyediakan sistem Managed Payment terpadu. Anda dapat mendaftar sebagai developer individual cukup dengan KTP dan nomor rekening bank lokal. Kami menangani seluruh infrastruktur payment gateway dan penerbitan E-Receipt resmi.",
  },
  {
    q: "Jenis software apa saja yang bisa saya monetisasi dengan Tertaut?",
    a: "Hampir semua jenis produk perangkat lunak: aplikasi desktop (Windows, macOS, Linux via Tauri, Electron, Flutter, C#), web SaaS, extension browser, skrip otomasi, plugin, hingga akses API.",
  },
  {
    q: "Bagaimana cara kerja lisensi jika pengguna tidak memiliki internet konstan?",
    a: "SDK Tertaut dilengkapi cryptographic offline licensing berbasis Ed25519 token. Saat pertama kali aktivasi, perangkat menerima token terenkripsi yang memungkinkan aplikasi tetap berjalan normal secara offline hingga 30 hari tanpa perlu koneksi internet berulang.",
  },
  {
    q: "Bagaimana sistem pembayaran dan pencairan dana (payout)?",
    a: "Pembeli Anda dapat membayar instan melalui QRIS (GoPay, OVO, ShopeePay, BCA Mobile, Dana, dsb) atau Virtual Account bank utama. Setelah transaksi berhasil, 95% dana bersih langsung masuk ke saldo Anda dan dapat dicairkan kapan saja ke rekening bank Anda.",
  },
  {
    q: "Apakah saya perlu membuat halaman pembayaran dan sistem kupon sendiri?",
    a: "Tidak perlu. Tertaut menyediakan halaman checkout siap pakai (hosted pay link) dan mesin kupon diskon persentase/potongan harga yang bisa langsung Anda bagikan ke pembeli.",
  },
  {
    q: "Bagaimana kebijakan pengembalian dana (refund) dan pembatalan lisensi?",
    a: "Tertaut menyediakan garansi pengembalian dana 7 hari sesuai ketentuan layanan. Pengajuan refund diproses dan diverifikasi melalui Panel Admin ke payment gateway; saat refund selesai, lisensi perangkat otomatis dicabut (REVOKED) dan token offline langsung dimasukkan ke denylist.",
  },
];

const openFaqIndex = ref<number | null>(0);

function toggleFaq(index: number) {
  openFaqIndex.value = openFaqIndex.value === index ? null : index;
}
</script>

<template>
  <section
    id="faq"
    class="py-10 sm:py-16 md:py-24 max-w-4xl mx-auto px-3.5 sm:px-6 space-y-8 sm:space-y-12"
  >
    <div class="text-center space-y-2.5 sm:space-y-3">
      <h2 class="text-xs font-bold uppercase tracking-widest text-forest font-mono">
        Pertanyaan Umum
      </h2>
      <h3
        class="text-xl sm:text-2xl md:text-3xl font-extrabold text-jetblack tracking-tight leading-snug"
      >
        Semua yang Perlu Anda Ketahui
      </h3>
      <p class="text-xs sm:text-sm text-jetblack/65">
        Punya pertanyaan sebelum mulai? Temukan jawabannya di bawah ini.
      </p>
    </div>

    <div class="space-y-2.5 sm:space-y-3">
      <div
        v-for="(faq, idx) in faqs"
        :key="idx"
        class="luxury-card rounded-xl border border-jetblack/10 overflow-hidden transition"
      >
        <button
          @click="toggleFaq(idx)"
          class="w-full px-4 sm:px-5 py-3.5 sm:py-4 text-left flex items-center justify-between gap-3 sm:gap-4 cursor-pointer hover:bg-jetblack/5 active:bg-jetblack/10 transition"
        >
          <span class="text-xs sm:text-sm font-bold text-jetblack leading-snug">{{ faq.q }}</span>
          <span
            :class="[
              'w-6 h-6 rounded-full flex items-center justify-center border text-xs font-bold transition-all duration-200 shrink-0',
              openFaqIndex === idx
                ? 'bg-jetblack text-white border-jetblack rotate-180'
                : 'bg-white text-jetblack/60 border-jetblack/20',
            ]"
          >
            <ChevronDown class="w-3.5 h-3.5" />
          </span>
        </button>
        <div
          v-if="openFaqIndex === idx"
          class="px-4 sm:px-5 pb-4 sm:pb-5 text-xs sm:text-[13px] text-slate-600 leading-relaxed border-t border-jetblack/5 pt-3 animate-fadeIn"
        >
          {{ faq.a }}
        </div>
      </div>
    </div>
  </section>
</template>
