<script setup lang="ts">
import { ref } from "vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";
import BottomSheet from "../../common/BottomSheet.vue";

defineProps<{
  open: boolean;
  creating: boolean;
}>();

const emit = defineEmits<{
  close: [];
  submit: [
    payload: {
      name: string;
      slug: string;
      appType: string;
      productMode: string;
      billingTrack: string;
      startWith: "empty" | "import";
      priceCents: number;
      currency: string;
    },
  ];
}>();

const name = ref("");
const slug = ref("");
const appType = ref("desktop_onprem");
const productMode = ref("hybrid");
const billingTrack = ref("managed_mor");
const startWith = ref<"empty" | "import">("empty");
const priceCents = ref(299000);
const currency = ref("IDR");

function onSubmit() {
  emit("submit", {
    name: name.value,
    slug: slug.value,
    appType: appType.value,
    productMode: productMode.value,
    billingTrack: billingTrack.value,
    startWith: startWith.value,
    priceCents: priceCents.value,
    currency: currency.value,
  });
  name.value = "";
  slug.value = "";
}
</script>

<template>
  <BottomSheet :open="open" title="Buat Produk Baru" maxWidth="lg" @close="emit('close')">
    <form @submit.prevent="onSubmit" class="space-y-4 p-5 text-sm">
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <AppInput
          id="np-name"
          v-model="name"
          label="Nama Produk / Aplikasi"
          placeholder="Contoh: Studio Audio Pro"
          required
        />
        <AppInput
          id="np-slug"
          v-model="slug"
          label="Slug (Opsional)"
          placeholder="studio-audio-pro"
          mono
        />
      </div>
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <AppInput id="np-price" v-model="priceCents" type="number" label="Harga Default" mono />
        <div class="space-y-1.5">
          <label
            for="np-cur"
            class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
            >Mata Uang</label
          >
          <select
            id="np-cur"
            v-model="currency"
            class="h-[44px] w-full rounded-none border-2 border-slate-950 bg-surface px-3 text-xs font-medium text-slate-950 focus:bg-amber-50/40 focus:outline-none"
          >
            <option value="IDR">IDR</option>
            <option value="USD">USD (cents)</option>
          </select>
        </div>
      </div>
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <div class="space-y-1.5">
          <label
            for="np-type"
            class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
            >Tipe Produk</label
          >
          <select
            id="np-type"
            v-model="appType"
            class="h-[44px] w-full rounded-none border-2 border-slate-950 bg-surface px-3 text-xs font-medium text-slate-950 focus:bg-amber-50/40 focus:outline-none"
          >
            <option value="desktop_onprem">Desktop / Plugin / AI Lokal</option>
            <option value="saas_web">Web / SaaS / Self-Hosted</option>
          </select>
        </div>
        <div class="space-y-1.5">
          <label
            for="np-mode"
            class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
            >Model Akses</label
          >
          <select
            id="np-mode"
            v-model="productMode"
            class="h-[44px] w-full rounded-none border-2 border-slate-950 bg-surface px-3 text-xs font-medium text-slate-950 focus:bg-amber-50/40 focus:outline-none"
          >
            <option value="hybrid">Hibrida (Akses + Lisensi)</option>
            <option value="saas_entitlement">SaaS (Hak Akses Saja)</option>
            <option value="desktop_licensing">Desktop (Lisensi Offline)</option>
          </select>
        </div>
      </div>
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <div class="space-y-1.5">
          <label
            for="np-track"
            class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
            >Jalur Pembayaran</label
          >
          <select
            id="np-track"
            v-model="billingTrack"
            class="h-[44px] w-full rounded-none border-2 border-slate-950 bg-surface px-3 text-xs font-medium text-slate-950 focus:bg-amber-50/40 focus:outline-none"
          >
            <option value="managed_mor">Tertaut MoR (/pay & Cairkan)</option>
            <option value="byo_gateway">Kait Web Sendiri (Midtrans/Mayar)</option>
          </select>
        </div>
        <div class="space-y-1.5">
          <span
            class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
            >Mulai Dengan</span
          >
          <div class="grid grid-cols-2 gap-2">
            <label
              class="flex h-[44px] cursor-pointer items-center gap-2 border-2 border-slate-950 bg-surface px-2.5 text-xs font-semibold"
            >
              <input v-model="startWith" type="radio" value="empty" />
              <span>Kosong</span>
            </label>
            <label
              class="flex h-[44px] cursor-pointer items-center gap-2 border-2 border-slate-950 bg-surface px-2.5 text-xs font-semibold"
            >
              <input v-model="startWith" type="radio" value="import" />
              <span>Impor</span>
            </label>
          </div>
        </div>
      </div>
      <div class="flex justify-end gap-2 pt-2">
        <AppButton variant="secondary" @click="emit('close')">Batal</AppButton>
        <AppButton type="submit" :loading="creating">Buat</AppButton>
      </div>
    </form>
  </BottomSheet>
</template>
