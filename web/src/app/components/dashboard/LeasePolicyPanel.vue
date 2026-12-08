<script setup lang="ts">
import { ref, watch } from "vue";
import { apiJson, extractApiError } from "../../lib/api";
import AppButton from "../common/AppButton.vue";
import AppInput from "../common/AppInput.vue";

const props = defineProps<{
  product: any;
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  refresh: [];
}>();

const leaseTtlPolicy = ref(props.product?.leaseTtlPolicy || "sync_subscription");
const leaseMaxDays = ref(Number(props.product?.leaseMaxDays || 7));
const saving = ref(false);

watch(
  () => props.product,
  (p) => {
    if (!p) return;
    leaseTtlPolicy.value = p.leaseTtlPolicy || "sync_subscription";
    leaseMaxDays.value = Number(p.leaseMaxDays || 7);
  }
);

async function savePolicy() {
  saving.value = true;
  try {
    await apiJson(`/v1/products/${encodeURIComponent(props.product.id)}`, {
      method: "PATCH",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        leaseTtlPolicy: leaseTtlPolicy.value,
        leaseMaxDays: Number(leaseMaxDays.value) || 7,
      }),
    });
    emit("toast", "Kebijakan Offline Lease TTL disimpan", "success");
    emit("refresh");
  } catch (err) {
    emit("toast", extractApiError(err, "Gagal menyimpan kebijakan lease"), "error");
  } finally {
    saving.value = false;
  }
}
</script>

<template>
  <form @submit.prevent="savePolicy" class="max-w-2xl space-y-5 p-4 lg:p-6">
    <div>
      <h2 class="text-sm font-bold text-slate-950">Lease TTL & Subscription Sync Policy</h2>
      <p class="mt-0.5 text-xs text-slate-500">
        Mengatur durasi <code class="font-mono">SignedLicenseLease</code> Ed25519 agar selaras
        dengan siklus tagihan MoR / Payment Gateway.
      </p>
    </div>

    <div class="space-y-3 border-2 border-slate-950 bg-surface p-4 text-xs wa-cta-offset">
      <label class="flex items-start gap-2.5">
        <input v-model="leaseTtlPolicy" type="radio" value="sync_subscription" class="mt-0.5" />
        <div>
          <p class="font-bold text-slate-950">Ikuti Siklus Langganan (Direkomendasikan)</p>
          <p class="text-slate-500">
            TTL lease otomatis dibatasi menjadi
            <code class="font-mono">min(max_days, next_billing_at + grace_period)</code>. Mencegah
            penggunaan offline berlebih saat terjadi refund atau gagal bayar.
          </p>
        </div>
      </label>

      <label class="flex items-start gap-2.5">
        <input v-model="leaseTtlPolicy" type="radio" value="static" class="mt-0.5" />
        <div>
          <p class="font-bold text-slate-950">Statis (Khusus Lifetime / Air-Gap)</p>
          <p class="text-slate-500">
            Lease mengikuti <code class="font-mono">expires_at</code> lisensi secara langsung tanpa
            batas refresh mingguan.
          </p>
        </div>
      </label>
    </div>

    <AppInput
      v-if="leaseTtlPolicy === 'sync_subscription'"
      id="lease-max-days"
      v-model="leaseMaxDays"
      type="number"
      label="Batas Maksimal Offline Lease (Hari)"
      mono
    />

    <AppButton type="submit" variant="accent" size="sm" :loading="saving">
      Simpan Kebijakan Lease
    </AppButton>
  </form>
</template>
