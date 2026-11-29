<script setup lang="ts">
import { computed } from "vue";
import type { PlatformSettingsFormData } from "../../../types/panel";
import { Save, Sliders, DollarSign, Wallet, Calculator, Landmark } from "lucide-vue-next";

const props = defineProps<{
  form: PlatformSettingsFormData;
  saving: boolean;
}>();

const emit = defineEmits<{
  (e: "save"): void;
}>();

// Perhitungan simulasi real-time berdasarkan persentase form
const simulationGMV = 100000;
const feePercent = computed(() => {
  const p = parseFloat(props.form.platform_fee_percent);
  return isNaN(p) ? 5 : Math.max(0, Math.min(50, p));
});

const feeCutAmount = computed(() => {
  const fixed = Math.max(0, Number(props.form.platform_fixed_fee_idr) || 0);
  return Math.round((simulationGMV * feePercent.value) / 100) + fixed;
});
const builderNetAmount = computed(() => Math.max(0, simulationGMV - feeCutAmount.value));
const procFeeRaw = computed(() => Math.max(0, Number(props.form.xendit_processing_fee_idr) || 0));
const isBuilderPaysGateway = computed(() => props.form.pass_gateway_fee_to_builder !== "false");
const channelMargins = computed(() => {
  const proc = procFeeRaw.value;
  const qrisCost = Math.round((simulationGMV * 0.007 + proc) * 1.11);
  const vaCost = Math.round((9000 + proc) * 1.11);
  const retailCost = Math.round((9000 + proc) * 1.11);
  return [
    {
      name: "QRIS",
      cost: qrisCost,
      margin: isBuilderPaysGateway.value ? feeCutAmount.value : feeCutAmount.value - qrisCost,
      builderNet: isBuilderPaysGateway.value
        ? Math.max(0, simulationGMV - feeCutAmount.value - qrisCost)
        : builderNetAmount.value,
    },
    {
      name: "Virtual Account",
      cost: vaCost,
      margin: isBuilderPaysGateway.value ? feeCutAmount.value : feeCutAmount.value - vaCost,
      builderNet: isBuilderPaysGateway.value
        ? Math.max(0, simulationGMV - feeCutAmount.value - vaCost)
        : builderNetAmount.value,
    },
    {
      name: "Retail (Alfamart/Indomaret)",
      cost: retailCost,
      margin: isBuilderPaysGateway.value ? feeCutAmount.value : feeCutAmount.value - retailCost,
      builderNet: isBuilderPaysGateway.value
        ? Math.max(0, simulationGMV - feeCutAmount.value - retailCost)
        : builderNetAmount.value,
    },
  ];
});
</script>

<template>
  <div
    class="-mx-3.5 sm:-mx-4 md:-mx-6 divide-y divide-jetblack/10 border-b border-jetblack/10 animate-fadeIn"
  >
    <!-- SECTION 1: PARAMETER FINANSIAL & BAGI HASIL -->
    <section class="divide-y divide-jetblack/10">
      <div
        class="px-3.5 sm:px-4 md:px-6 py-4 flex flex-col sm:flex-row sm:items-center justify-between gap-2"
      >
        <div>
          <h2
            class="text-xs font-bold uppercase tracking-wider text-jetblack flex items-center gap-2"
          >
            <Sliders class="w-3.5 h-3.5 text-gold" />
            <span>Parameter Finansial &amp; Bagi Hasil</span>
          </h2>
          <p class="text-[11px] text-jetblack/60 mt-0.5">
            Atur persentase bagi hasil pemotongan platform dari setiap transaksi builder dan ambang
            batas minimum penarikan dana builder.
          </p>
        </div>
        <span class="text-[11px] font-bold text-forest font-mono uppercase shrink-0">
          Fee Platform: {{ form.platform_fee_percent }}%
        </span>
      </div>

      <!-- Parameter Inputs (Hairline 3-Col Split) -->
      <div
        class="grid grid-cols-1 sm:grid-cols-3 divide-y sm:divide-y-0 sm:divide-x divide-jetblack/10"
      >
        <!-- 1. Komisi Platform -->
        <div class="px-3.5 sm:px-4 md:px-6 py-4 space-y-1.5">
          <div class="flex items-center justify-between">
            <label class="text-xs font-bold text-jetblack flex items-center gap-1.5">
              <DollarSign class="w-3.5 h-3.5 text-gold" />
              <span>Komisi Platform (%)</span>
            </label>
            <span class="text-[10px] font-mono text-jetblack/50">Min: 0% &bull; Max: 50%</span>
          </div>
          <div class="relative">
            <input
              v-model="form.platform_fee_percent"
              type="number"
              min="0"
              max="50"
              step="0.5"
              placeholder="5"
              class="w-full h-9 px-3 pr-8 rounded-md border border-jetblack/20 bg-white text-xs font-mono font-bold text-jetblack focus:border-gold focus:outline-none"
            />
            <span class="absolute right-3 top-2.5 text-xs font-bold text-jetblack/40">%</span>
          </div>
          <p class="text-[11px] text-jetblack/60 leading-relaxed">
            Dipotong otomatis dari total nilai transaksi (GMV) untuk setiap pembelian lisensi
            software builder yang berhasil dibayar pembeli.
          </p>
        </div>

        <!-- 2. Min. Pencairan -->
        <div class="px-3.5 sm:px-4 md:px-6 py-4 space-y-1.5">
          <div class="flex items-center justify-between">
            <label class="text-xs font-bold text-jetblack flex items-center gap-1.5">
              <Wallet class="w-3.5 h-3.5 text-forest" />
              <span>Min. Pencairan (Rp)</span>
            </label>
            <span class="text-[10px] font-mono text-jetblack/50">Kelipatan Rp 5.000</span>
          </div>
          <div class="relative">
            <span class="absolute left-3 top-2.5 text-xs font-bold text-jetblack/40">Rp</span>
            <input
              v-model="form.min_payout_threshold"
              type="number"
              min="10000"
              step="5000"
              placeholder="50000"
              class="w-full h-9 pl-9 pr-3 rounded-md border border-jetblack/20 bg-white text-xs font-mono font-bold text-jetblack focus:border-gold focus:outline-none"
            />
          </div>
          <p class="text-[11px] text-jetblack/60 leading-relaxed">
            Saldo tertahan builder harus mencapai nominal ini sebelum dapat mengajukan atau diproses
            dalam batch pencairan otomatis (Payout).
          </p>
        </div>

        <!-- 3. Masa Tahan Settlement -->
        <div class="px-3.5 sm:px-4 md:px-6 py-4 space-y-1.5">
          <div class="flex items-center justify-between">
            <label class="text-xs font-bold text-jetblack flex items-center gap-1.5">
              <Landmark class="w-3.5 h-3.5 text-gold" />
              <span>Settlement Hold (Hari)</span>
            </label>
            <span class="text-[10px] font-mono text-jetblack/50">0 – 30 hari</span>
          </div>
          <div class="relative">
            <input
              v-model="form.payout_hold_days"
              type="number"
              min="0"
              max="30"
              step="1"
              placeholder="0"
              class="w-full h-9 px-3 pr-12 rounded-md border border-jetblack/20 bg-white text-xs font-mono font-bold text-jetblack focus:border-gold focus:outline-none"
            />
            <span class="absolute right-3 top-2.5 text-[11px] font-bold text-jetblack/40"
              >hari</span
            >
          </div>
          <p class="text-[11px] text-jetblack/60 leading-relaxed">
            Masa tahan sebelum dana siap tarik (rekomendasi: 7 hari sesuai jendela garansi refund
            konsumen MoR).
          </p>
        </div>
      </div>

      <!-- Auto-Payout Berkala Controls -->
      <div
        class="px-3.5 sm:px-4 md:px-6 py-4 grid grid-cols-1 sm:grid-cols-2 gap-4 bg-jetblack/[0.015]"
      >
        <div class="flex items-center justify-between gap-3">
          <div>
            <div class="text-xs font-bold text-jetblack">Auto-Payout Berkala</div>
            <p class="text-[11px] text-jetblack/60">
              Cairkan saldo matang secara otomatis bila mencapai minimum &amp; rekening cocok
              profil.
            </p>
          </div>
          <select
            v-model="form.auto_payout_enabled"
            class="h-9 px-3 rounded-md border border-jetblack/20 bg-white text-xs font-bold text-jetblack focus:border-gold focus:outline-none"
          >
            <option value="true">Aktif</option>
            <option value="false">Nonaktif</option>
          </select>
        </div>
        <div class="flex items-center justify-between gap-3">
          <div>
            <div class="text-xs font-bold text-jetblack">Interval Auto-Payout (Jam)</div>
            <p class="text-[11px] text-jetblack/60">
              Jarak minimum antar eksekusi batch (1–168 jam).
            </p>
          </div>
          <input
            v-model="form.auto_payout_interval_hours"
            type="number"
            min="1"
            max="168"
            class="w-24 h-9 px-3 rounded-md border border-jetblack/20 bg-white text-xs font-mono font-bold text-jetblack focus:border-gold focus:outline-none"
          />
        </div>
      </div>
    </section>

    <!-- SECTION 2: SIMULASI BAGI HASIL REALTIME -->
    <section class="divide-y divide-jetblack/10">
      <div class="px-3.5 sm:px-4 md:px-6 py-3.5 flex items-center justify-between">
        <div class="flex items-center gap-2">
          <Calculator class="w-3.5 h-3.5 text-gold" />
          <h3 class="text-xs font-bold uppercase tracking-wider text-jetblack">
            Simulasi Perhitungan Bagi Hasil Transaksi
          </h3>
        </div>
        <span class="text-[10px] font-mono font-bold text-jetblack/50 uppercase">
          Contoh GMV: Rp {{ simulationGMV.toLocaleString("id-ID") }}
        </span>
      </div>

      <!-- 3-Column Breakdown with Hairline Dividers -->
      <div
        class="grid grid-cols-1 sm:grid-cols-3 divide-y sm:divide-y-0 sm:divide-x divide-jetblack/10"
      >
        <div class="px-3.5 sm:px-4 md:px-6 py-3.5 space-y-1">
          <span class="text-[10px] font-bold text-jetblack/50 uppercase tracking-wider block">
            1. Total Bayar Pembeli (GMV)
          </span>
          <div class="text-sm font-bold font-mono text-jetblack">
            Rp {{ simulationGMV.toLocaleString("id-ID") }}
          </div>
          <span class="text-[10px] text-jetblack/50 block">Nilai lisensi dibayar pelanggan</span>
        </div>

        <div class="px-3.5 sm:px-4 md:px-6 py-3.5 space-y-1">
          <div class="flex items-center justify-between">
            <span class="text-[10px] font-bold text-[#8a6d1f] uppercase tracking-wider block">
              2. Fee Platform ({{ feePercent }}%)
            </span>
            <span class="text-[10px] font-bold text-[#8a6d1f] font-mono">Otomatis</span>
          </div>
          <div class="text-sm font-bold font-mono text-[#8a6d1f]">
            Rp {{ feeCutAmount.toLocaleString("id-ID") }}
          </div>
          <span class="text-[10px] text-jetblack/50 block">Pendapatan operasional Tertaut</span>
        </div>

        <div class="px-3.5 sm:px-4 md:px-6 py-3.5 space-y-1">
          <div class="flex items-center justify-between">
            <span class="text-[10px] font-bold text-forest uppercase tracking-wider block">
              3. Bersih Diterima Builder
            </span>
            <span class="text-[10px] font-bold text-forest font-mono">
              {{ 100 - feePercent }}% Bersih
            </span>
          </div>
          <div class="text-sm font-bold font-mono text-forest">
            Rp {{ builderNetAmount.toLocaleString("id-ID") }}
          </div>
          <span class="text-[10px] text-jetblack/50 block">Masuk ke saldo builder siap payout</span>
        </div>
      </div>

      <!-- Anti-Boncos Gateway Parameter Inputs & Margin Check -->
      <div
        class="px-3.5 sm:px-4 md:px-6 py-4 grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-5 gap-3 bg-jetblack/[0.015]"
      >
        <div>
          <label class="text-[11px] font-bold text-jetblack block mb-1"
            >Penanggung Biaya Xendit</label
          >
          <select
            v-model="form.pass_gateway_fee_to_builder"
            class="w-full h-8 px-2 rounded border border-jetblack/20 bg-white text-xs font-bold text-jetblack"
          >
            <option value="true">Builder (Tertaut 5% Bersih)</option>
            <option value="false">Tertaut (Potong dari 5%)</option>
          </select>
          <span class="text-[10px] text-jetblack/50">Biaya gateway + payout Xendit</span>
        </div>
        <div>
          <label class="text-[11px] font-bold text-jetblack block mb-1"
            >Fixed Fee Platform (Rp)</label
          >
          <input
            v-model="form.platform_fixed_fee_idr"
            type="number"
            min="0"
            max="25000"
            class="w-full h-8 px-2.5 rounded border border-jetblack/20 bg-white text-xs font-mono font-bold text-jetblack"
          />
          <span class="text-[10px] text-jetblack/50">Opsional: Hybrid fee mis. Rp 2.500–4.500</span>
        </div>
        <div>
          <label class="text-[11px] font-bold text-jetblack block mb-1"
            >Xendit Processing Fee (Rp)</label
          >
          <input
            v-model="form.xendit_processing_fee_idr"
            type="number"
            min="0"
            max="10000"
            class="w-full h-8 px-2.5 rounded border border-jetblack/20 bg-white text-xs font-mono font-bold text-jetblack"
          />
          <span class="text-[10px] text-jetblack/50">Isi 4000 jika akun Xendit kena fee 4rb</span>
        </div>
        <div>
          <label class="text-[11px] font-bold text-jetblack block mb-1"
            >Min. Checkout Berbayar (Rp)</label
          >
          <input
            v-model="form.min_paid_checkout_amount"
            type="number"
            min="5000"
            max="100000"
            class="w-full h-8 px-2.5 rounded border border-jetblack/20 bg-white text-xs font-mono font-bold text-jetblack"
          />
          <span class="text-[10px] text-jetblack/50">Tolak micro-tx di bawah batas ini</span>
        </div>
        <div>
          <label class="text-[11px] font-bold text-jetblack block mb-1"
            >Biaya Transfer Payout (Rp)</label
          >
          <input
            v-model="form.payout_fee_idr"
            type="number"
            min="0"
            max="25000"
            class="w-full h-8 px-2.5 rounded border border-jetblack/20 bg-white text-xs font-mono font-bold text-jetblack"
          />
          <span class="text-[10px] text-jetblack/50"
            >Gratis jika tarik ≥ Rp
            {{ Number(form.payout_fee_waive_above_idr || 500000).toLocaleString("id-ID") }}</span
          >
        </div>
      </div>

      <div class="px-3.5 sm:px-4 md:px-6 py-3 grid grid-cols-1 sm:grid-cols-3 gap-2.5">
        <div
          v-for="ch in channelMargins"
          :key="ch.name"
          :class="[
            'p-2.5 rounded-lg border text-xs',
            ch.margin > 0 ? 'bg-emerald-50/70 border-emerald-200' : 'bg-red-50 border-red-200',
          ]"
        >
          <div class="flex items-center justify-between font-bold">
            <span class="text-jetblack">{{ ch.name }}</span>
            <span :class="ch.margin > 0 ? 'text-emerald-700' : 'text-red-700'">
              {{ ch.margin > 0 ? "UNTUNG" : "BONCOS / DIBLOKIR" }}
            </span>
          </div>
          <div class="text-[11px] text-jetblack/70 mt-1 font-mono">
            Biaya Xendit: Rp {{ ch.cost.toLocaleString("id-ID") }} • Margin Tertaut: Rp
            {{ ch.margin.toLocaleString("id-ID") }} • Net Builder: Rp
            {{ ch.builderNet.toLocaleString("id-ID") }}
          </div>
        </div>
      </div>
    </section>

    <!-- SECTION 3: JADWAL & PROSEDUR PENCAIRAN -->
    <div class="px-3.5 sm:px-4 md:px-6 py-4 space-y-1.5">
      <div class="flex items-center gap-2">
        <Landmark class="w-4 h-4 text-forest" />
        <h3 class="text-xs font-bold text-jetblack">Kebijakan &amp; Eksekusi Batch Payout</h3>
      </div>
      <p class="text-[11px] text-jetblack/70 leading-relaxed">
        Pencairan saldo massal builder dieksekusi berkala setiap hari Jumat pukul 17:00 WIB melalui
        menu <strong>Ringkasan Ekosistem</strong>. Seluruh builder dengan rekening bank
        terverifikasi dan saldo memenuhi ambang batas minimum di atas akan diproses otomatis ke
        rekening masing-masing.
      </p>
    </div>

    <!-- SECTION 4: SAVE ACTION BOTTOM BAR -->
    <div
      class="px-3.5 sm:px-4 md:px-6 py-4 bg-jetblack/[0.015] flex items-center justify-between gap-4"
    >
      <div class="text-xs text-jetblack/60 hidden sm:block">
        Perubahan fee berlaku seketika untuk transaksi pembelian baru berikutnya.
      </div>
      <button
        type="button"
        @click="emit('save')"
        :disabled="saving"
        class="h-9 px-5 rounded-lg btn-gold text-xs font-bold transition inline-flex items-center gap-2 cursor-pointer disabled:opacity-50 active:scale-95 shrink-0 ml-auto sm:ml-0"
      >
        <span
          v-if="saving"
          class="w-3.5 h-3.5 border-2 border-black/30 border-t-black rounded-full animate-spin"
        ></span>
        <Save v-else class="w-3.5 h-3.5 stroke-[2.5]" />
        <span>Simpan</span>
      </button>
    </div>
  </div>
</template>
