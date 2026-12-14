<script setup lang="ts">
import { ref, watch } from "vue";
import { apiJson, extractApiError } from "../../lib/api";
import AppIcon from "../AppIcon.vue";
import AppBadge from "../common/AppBadge.vue";
import AppButton from "../common/AppButton.vue";
import AppInput from "../common/AppInput.vue";

const props = defineProps<{
  product: {
    id: string;
    name: string;
    slug: string;
    appType: string;
    priceCents: number;
    currency: string;
    useManagedPayment?: boolean;
  };
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  updated: [];
  deleted: [];
}>();

const name = ref(props.product.name);
const appType = ref(props.product.appType);
const priceCents = ref(props.product.priceCents ?? 299000);
const currency = ref(props.product.currency || "IDR");
const saving = ref(false);
const confirmDelete = ref(false);
const deleting = ref(false);

watch(
  () => props.product,
  (p) => {
    name.value = p.name;
    appType.value = p.appType;
    priceCents.value = p.priceCents ?? 299000;
    currency.value = p.currency || "IDR";
    confirmDelete.value = false;
  }
);

async function saveGeneral() {
  if (!name.value.trim()) return;
  saving.value = true;
  try {
    await apiJson(`/v1/products/${encodeURIComponent(props.product.id)}`, {
      method: "PATCH",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        name: name.value.trim(),
        appType: appType.value,
        priceCents: priceCents.value,
        currency: currency.value,
      }),
    });
    emit("toast", "Pengaturan produk diperbarui");
    emit("updated");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal memperbarui produk"), "error");
  } finally {
    saving.value = false;
  }
}

async function deleteProduct() {
  deleting.value = true;
  try {
    await apiJson(`/v1/products/${encodeURIComponent(props.product.id)}`, { method: "DELETE" });
    emit("toast", "Produk dihapus permanen");
    emit("deleted");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menghapus produk"), "error");
  } finally {
    deleting.value = false;
    confirmDelete.value = false;
  }
}
</script>

<template>
  <div class="grid grid-cols-1 gap-6 bg-slate-100/60 p-4 lg:grid-cols-12 lg:p-6">
    <form
      @submit.prevent="saveGeneral"
      class="space-y-4 border-2 border-slate-950 bg-surface p-5 wa-cta-offset lg:col-span-7"
    >
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h2 class="flex items-center gap-2 text-sm font-bold text-slate-950">
            <AppIcon name="settings" :size="15" />
            <span>Umum &amp; Harga Default</span>
          </h2>
          <p class="mt-0.5 font-mono text-xs text-slate-600">
            App ID: {{ product.id }} · Slug: {{ product.slug }}
          </p>
        </div>
        <AppBadge>{{ appType }}</AppBadge>
      </div>

      <AppInput id="gen-name" v-model="name" label="Nama Produk" required />

      <div class="space-y-1.5">
        <label
          for="gen-type"
          class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
          >Tipe Produk</label
        >
        <select
          id="gen-type"
          v-model="appType"
          class="min-h-[44px] w-full rounded-none border-[1.5px] border-slate-950 bg-surface pl-3 pr-8 text-sm text-slate-950 focus:bg-amber-50/40 focus:outline-none"
        >
          <option value="desktop_onprem">Desktop / Plugin / AI Lokal</option>
          <option value="saas_web">Web / SaaS / Self-Hosted</option>
        </select>
      </div>

      <div class="grid gap-3 sm:grid-cols-2">
        <AppInput id="gen-price" v-model="priceCents" type="number" label="Harga Default" mono />
        <div class="space-y-1.5">
          <label
            for="gen-cur"
            class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
            >Mata Uang</label
          >
          <select
            id="gen-cur"
            v-model="currency"
            class="min-h-[44px] w-full rounded-none border-[1.5px] border-slate-950 bg-surface pl-3 pr-8 text-sm text-slate-950 focus:bg-amber-50/40 focus:outline-none"
          >
            <option value="IDR">IDR</option>
            <option value="USD">USD (cents)</option>
          </select>
        </div>
      </div>

      <AppButton type="submit" :loading="saving">Simpan</AppButton>
    </form>

    <section class="space-y-4 border-2 border-slate-950 bg-rose-50 p-5 wa-cta-offset lg:col-span-5">
      <div>
        <h3 class="flex items-center gap-2 text-sm font-bold text-rose-900">
          <AppIcon name="alert" :size="15" />
          <span>Zona Bahaya</span>
        </h3>
        <p class="mt-0.5 text-xs text-rose-800">Tindakan destruktif dan tidak dapat dibatalkan.</p>
      </div>

      <p class="text-xs leading-relaxed text-slate-700">
        Menghapus produk <code class="font-mono font-bold text-slate-950">{{ product.name }}</code>
        akan menghapus workspace ini beserta harga, kupon, dan lisensi terkait secara permanen.
      </p>

      <div
        v-if="confirmDelete"
        class="flex flex-wrap items-center gap-2 rounded-none border border-rose-200 bg-rose-50 p-3"
      >
        <AppButton variant="danger" size="sm" :loading="deleting" @click="deleteProduct">
          Konfirmasi Hapus
        </AppButton>
        <AppButton variant="secondary" size="sm" @click="confirmDelete = false">Batal</AppButton>
      </div>
      <AppButton v-else variant="danger" block @click="confirmDelete = true">Hapus</AppButton>
    </section>
  </div>
</template>
