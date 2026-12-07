<script setup lang="ts">
import { ref, watch } from "vue";
import { apiJson, extractApiError } from "../../lib/api";

const props = defineProps<{
  product: {
    id: string;
    name: string;
    slug: string;
    appType: string;
    priceCents: number;
    currency: string;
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
    await apiJson(`/v1/products/${encodeURIComponent(props.product.id)}`, {
      method: "DELETE",
    });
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
  <div class="max-w-2xl space-y-8">
    <form @submit.prevent="saveGeneral" class="brutal-card space-y-4 p-5">
      <div class="border-b border-zinc-900/15 pb-3">
        <h2 class="text-sm font-bold text-zinc-950">Umum &amp; Harga Default Produk</h2>
        <p class="mt-0.5 font-mono text-xs text-zinc-500">
          App ID: {{ product.id }} · Slug: {{ product.slug }}
        </p>
      </div>

      <div>
        <label for="gen-name" class="mb-1 block text-xs font-semibold text-zinc-800">
          Nama Produk
        </label>
        <input id="gen-name" v-model="name" required class="brutal-input" />
      </div>

      <div class="grid gap-3 sm:grid-cols-3">
        <div>
          <label for="gen-type" class="mb-1 block text-xs font-semibold text-zinc-800">
            Tipe Produk
          </label>
          <select id="gen-type" v-model="appType" class="brutal-input">
            <option value="desktop_onprem">Desktop / Plugin / AI Lokal</option>
            <option value="saas_web">Web / SaaS / Self-Hosted</option>
          </select>
        </div>
        <div>
          <label for="gen-price" class="mb-1 block text-xs font-semibold text-zinc-800">
            Harga Default
          </label>
          <input
            id="gen-price"
            v-model.number="priceCents"
            type="number"
            min="0"
            class="brutal-input font-mono"
          />
        </div>
        <div>
          <label for="gen-cur" class="mb-1 block text-xs font-semibold text-zinc-800">
            Mata Uang
          </label>
          <select id="gen-cur" v-model="currency" class="brutal-input">
            <option value="IDR">IDR</option>
            <option value="USD">USD (cents)</option>
          </select>
        </div>
      </div>

      <button type="submit" :disabled="saving" class="brutal-btn">
        {{ saving ? "Menyimpan..." : "Simpan Perubahan" }}
      </button>
    </form>

    <div class="border-2 border-rose-600 bg-rose-50/70 p-5 text-xs">
      <h3 class="font-bold text-rose-900">Zona Bahaya</h3>
      <p class="mt-1 text-rose-800">
        Menghapus produk akan menghapus workspace ini beserta konfigurasi terkait secara permanen.
      </p>
      <div v-if="confirmDelete" class="mt-4 flex items-center gap-2">
        <button
          type="button"
          :disabled="deleting"
          @click="deleteProduct"
          class="min-h-[40px] border-2 border-zinc-950 bg-rose-600 px-3.5 font-bold text-white shadow-[2px_2px_0_#09090b]"
        >
          {{ deleting ? "Menghapus..." : "Konfirmasi Hapus Permanen" }}
        </button>
        <button type="button" @click="confirmDelete = false" class="brutal-btn-secondary">
          Batal
        </button>
      </div>
      <button
        v-else
        type="button"
        @click="confirmDelete = true"
        class="mt-4 min-h-[40px] border-2 border-rose-700 bg-white px-3.5 font-bold text-rose-700 hover:bg-rose-100"
      >
        Hapus Produk
      </button>
    </div>
  </div>
</template>
