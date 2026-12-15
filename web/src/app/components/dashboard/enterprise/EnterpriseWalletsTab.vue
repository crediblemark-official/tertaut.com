<script setup lang="ts">
import { ref } from "vue";
import { apiJson, extractApiError, formatTableDate } from "../../../lib/api";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";
import { useI18n } from "../../../composables/useI18n";

const { t } = useI18n();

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
    emit("toast", t("enterpriseSub.wallets.updatedToast", { balance: res.balanceCredits }));
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("enterpriseSub.wallets.adjustError")), "error");
  } finally {
    walletBusy.value = false;
  }
}
</script>

<template>
  <div class="grid grid-cols-1 gap-6 bg-slate-100/60 p-4 lg:grid-cols-12 lg:p-6">
    <div class="space-y-4 border-2 border-slate-950 bg-surface p-5 wa-cta-offset lg:col-span-5">
      <div class="flex items-center justify-between gap-2">
        <h3 class="text-sm font-bold text-slate-950">
          {{ t("enterpriseSub.wallets.adjustTitle") }}
        </h3>
      </div>
      <AppInput
        id="wallet-email"
        v-model="walletEmail"
        type="email"
        :label="t('enterpriseSub.wallets.emailLabel')"
        :placeholder="t('enterpriseSub.wallets.emailPlaceholder')"
      />
      <AppInput
        id="wallet-credits"
        v-model="walletCredits"
        type="number"
        :label="t('enterpriseSub.wallets.creditsLabel')"
        mono
      />
      <div class="grid grid-cols-2 gap-2.5">
        <AppButton :loading="walletBusy" @click="adjustWallet('topup')">{{
          t("enterpriseSub.wallets.topupBtn")
        }}</AppButton>
        <AppButton variant="secondary" :loading="walletBusy" @click="adjustWallet('debit')">{{
          t("enterpriseSub.wallets.debitBtn")
        }}</AppButton>
      </div>
    </div>

    <div class="space-y-4 border-2 border-slate-950 bg-surface p-5 wa-cta-offset lg:col-span-7">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <h3 class="text-sm font-bold text-slate-950">
          {{ t("enterpriseSub.wallets.listTitle", { n: wallets.length }) }}
        </h3>
        <AppBadge tone="warning">
          {{
            t("enterpriseSub.wallets.totalBadge", {
              total: wallets.reduce((sum, w) => sum + Number(w.balanceCredits || 0), 0),
            })
          }}
        </AppBadge>
      </div>

      <div
        v-if="wallets.length === 0"
        class="rounded-none border border-[1.5px] border-dashed border-slate-950 bg-slate-50 p-6 text-center text-xs text-slate-600"
      >
        {{ t("enterpriseSub.wallets.empty") }}
      </div>
      <div v-else class="overflow-x-auto border-y border-slate-200">
        <table class="w-full text-left text-xs">
          <thead
            class="border-b border-slate-200 bg-slate-50 font-mono text-[11px] uppercase text-slate-600"
          >
            <tr>
              <th class="px-3.5 py-2.5">{{ t("enterpriseSub.wallets.colEmail") }}</th>
              <th class="px-3.5 py-2.5">{{ t("enterpriseSub.wallets.colDate") }}</th>
              <th class="px-3.5 py-2.5 text-right">{{ t("enterpriseSub.wallets.colBalance") }}</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-200">
            <tr v-for="w in wallets" :key="w.id" class="hover:bg-amber-50/40">
              <td class="px-3.5 py-2.5 font-medium text-slate-900">{{ w.customerEmail }}</td>
              <td class="px-3.5 py-2.5 font-mono text-[11px] whitespace-nowrap text-slate-600">
                {{ formatTableDate(w.updatedAt || w.createdAt) }}
              </td>
              <td class="px-3.5 py-2.5 text-right font-mono font-bold tabular-nums text-slate-950">
                {{ t("enterpriseSub.wallets.creditsUnit", { n: w.balanceCredits }) }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </div>
</template>
