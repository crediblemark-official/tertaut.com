<script setup lang="ts">
import { ref } from "vue";
import { apiJson, extractApiError } from "../../../lib/api";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";

const props = defineProps<{
  appId: string;
  wallets: any[];
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  reload: [];
}>();

const walletEmail = ref("");
const walletCredits = ref(100);
const walletBusy = ref(false);

async function adjustWallet(op: "topup" | "debit") {
  if (!walletEmail.value.trim() || walletCredits.value <= 0) return;
  walletBusy.value = true;
  try {
    const res = await apiJson<any>(`/v1/wallets/${op}`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: props.appId,
        customerEmail: walletEmail.value.trim(),
        credits: walletCredits.value,
      }),
    });
    emit("toast", `Saldo kredit diperbarui: ${res.balanceCredits}`);
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal memproses kredit"), "error");
  } finally {
    walletBusy.value = false;
  }
}
</script>

<template>
  <div class="grid divide-y divide-slate-200 bg-surface lg:grid-cols-12 lg:divide-x lg:divide-y-0">
    <div class="space-y-4 p-4 lg:col-span-5 lg:p-6">
      <div class="flex items-center justify-between gap-2">
        <div>
          <h3 class="text-sm font-bold text-slate-950">Top-up / Debit Kredit</h3>
          <p class="text-xs text-slate-600">Kelola saldo kredit prabayar pelanggan.</p>
        </div>
        <AppBadge tone="warning">BETA</AppBadge>
      </div>
      <AppInput
        id="wallet-email"
        v-model="walletEmail"
        type="email"
        label="Email Pelanggan"
        placeholder="pelanggan@email.com"
      />
      <AppInput
        id="wallet-credits"
        v-model="walletCredits"
        type="number"
        label="Jumlah Kredit"
        mono
      />
      <div class="grid grid-cols-2 gap-2.5">
        <AppButton :loading="walletBusy" @click="adjustWallet('topup')">+ Top-Up</AppButton>
        <AppButton variant="secondary" :loading="walletBusy" @click="adjustWallet('debit')"
          >- Debit</AppButton
        >
      </div>
    </div>

    <div class="space-y-4 p-4 lg:col-span-7 lg:p-6">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h3 class="text-sm font-bold text-slate-950">
            Saldo Kredit Pelanggan ({{ wallets.length }})
          </h3>
          <p class="text-xs text-slate-600">Saldo prabayar aktif untuk fitur AI atau kuota API.</p>
        </div>
        <AppBadge tone="warning">
          {{ wallets.reduce((sum, w) => sum + Number(w.balanceCredits || 0), 0) }} total credits
        </AppBadge>
      </div>

      <div
        v-if="wallets.length === 0"
        class="rounded-none border border-[1.5px] border-dashed border-slate-950 bg-slate-50 p-6 text-center text-xs text-slate-600"
      >
        Belum ada wallet kredit pelanggan.
      </div>
      <div v-else class="overflow-x-auto border-y border-slate-200">
        <table class="w-full text-left text-xs">
          <thead
            class="border-b border-slate-200 bg-slate-50 font-mono text-[11px] uppercase text-slate-600"
          >
            <tr>
              <th class="px-3.5 py-2.5">Email Pelanggan</th>
              <th class="px-3.5 py-2.5 text-right">Saldo Kredit</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-200">
            <tr v-for="w in wallets" :key="w.id" class="hover:bg-amber-50/40">
              <td class="px-3.5 py-2.5 font-medium text-slate-900">{{ w.customerEmail }}</td>
              <td class="px-3.5 py-2.5 text-right font-mono font-bold tabular-nums text-slate-950">
                {{ w.balanceCredits }} credits
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </div>
</template>
