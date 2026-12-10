<script setup lang="ts">
import { onMounted, ref } from "vue";
import { apiJson, extractApiError } from "../../../lib/api";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";

const loading = ref(false);
const saving = ref(false);
const feedback = ref<{ msg: string; err?: boolean } | null>(null);

const name = ref("");
const businessName = ref("");
const supportEmail = ref("");
const websiteUrl = ref("");
const invoiceFooter = ref("");
const billingAddress = ref("");
const taxId = ref("");
const logoUrl = ref("");
const brandColor = ref("");
const checkoutSuccessUrl = ref("");
const notifyOnSale = ref(true);
const notifyOnWebhookFail = ref(true);

async function loadProfile() {
  loading.value = true;
  try {
    const res = await apiJson<{ profile: any }>("/v1/account/profile");
    const p = res.profile || {};
    name.value = p.name || "";
    businessName.value = p.businessName || "";
    supportEmail.value = p.supportEmail || "";
    websiteUrl.value = p.websiteUrl || "";
    invoiceFooter.value = p.invoiceFooter || "";
    billingAddress.value = p.billingAddress || "";
    taxId.value = p.taxId || "";
    logoUrl.value = p.logoUrl || "";
    brandColor.value = p.brandColor || "";
    checkoutSuccessUrl.value = p.checkoutSuccessUrl || "";
    notifyOnSale.value = p.notifyOnSale ?? true;
    notifyOnWebhookFail.value = p.notifyOnWebhookFail ?? true;
  } catch {
    // Abaikan jika profil belum terbentuk saat sesi awal
  } finally {
    loading.value = false;
  }
}

async function saveProfile() {
  saving.value = true;
  feedback.value = null;
  try {
    await apiJson("/v1/account/profile", {
      method: "PATCH",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        name: name.value,
        businessName: businessName.value,
        supportEmail: supportEmail.value,
        websiteUrl: websiteUrl.value,
        invoiceFooter: invoiceFooter.value,
        billingAddress: billingAddress.value,
        taxId: taxId.value,
        logoUrl: logoUrl.value,
        brandColor: brandColor.value,
        checkoutSuccessUrl: checkoutSuccessUrl.value,
        notifyOnSale: notifyOnSale.value,
        notifyOnWebhookFail: notifyOnWebhookFail.value,
      }),
    });
    feedback.value = { msg: "Profil bisnis & preferensi tersimpan." };
  } catch (e: any) {
    feedback.value = { msg: extractApiError(e?.message, "Gagal menyimpan profil"), err: true };
  } finally {
    saving.value = false;
  }
}

onMounted(loadProfile);
</script>

<template>
  <form
    @submit.prevent="saveProfile"
    class="space-y-4 border-2 border-slate-950 bg-surface p-4 text-xs wa-cta-offset lg:p-6"
  >
    <div class="flex flex-wrap items-center justify-between gap-2 border-b-2 border-slate-950 pb-3">
      <div>
        <h3 class="font-mono text-xs font-extrabold uppercase tracking-wider text-slate-950">
          Profil Bisnis &amp; Branding Checkout
        </h3>
        <p class="mt-0.5 text-slate-600">
          Opsional (tanpa KTP). Tampil di halaman checkout /pay/ dan catatan invoice pembeli.
        </p>
      </div>
      <span v-if="loading" class="font-mono text-[11px] text-slate-500">Memuat...</span>
    </div>

    <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
      <AppInput id="prof-name" v-model="name" label="Nama Pemilik / PIC" placeholder="Rasyiqi" />
      <AppInput
        id="prof-biz"
        v-model="businessName"
        label="Nama Bisnis / Studio (Tampil di /pay/)"
        placeholder="Studio Audio Nusantara"
      />
      <AppInput
        id="prof-sup"
        v-model="supportEmail"
        type="email"
        label="Email Support Pembeli"
        placeholder="support@studio.id"
      />
      <AppInput
        id="prof-web"
        v-model="websiteUrl"
        label="Website Resmi"
        placeholder="https://studio.id"
        mono
      />
      <AppInput
        id="prof-tax"
        v-model="taxId"
        label="NPWP / Tax ID (Opsional B2B)"
        placeholder="09.254.294.3-407.000"
        mono
      />
      <AppInput
        id="prof-addr"
        v-model="billingAddress"
        label="Alamat Penagihan (Opsional)"
        placeholder="Jl. Sudirman No. 1, Jakarta"
      />
      <AppInput
        id="prof-logo"
        v-model="logoUrl"
        label="Logo URL (Tampil di /pay/)"
        placeholder="https://studio.id/logo.png"
        mono
      />
      <AppInput
        id="prof-color"
        v-model="brandColor"
        label="Warna Brand Hex (Opsional)"
        placeholder="#0f172a"
        mono
      />
    </div>

    <AppInput
      id="prof-success-url"
      v-model="checkoutSuccessUrl"
      label="URL Redirect Setelah Bayar (Kosongkan untuk /portal/)"
      placeholder="https://studio.id/terima-kasih"
      mono
    />

    <AppInput
      id="prof-footer"
      v-model="invoiceFooter"
      label="Catatan Invoice / Footer Checkout"
      placeholder="Terima kasih telah menggunakan produk kami. Garansi refund 14 hari."
    />

    <div class="grid grid-cols-1 gap-2 pt-1 sm:grid-cols-2">
      <label
        class="flex cursor-pointer items-center justify-between gap-2 border-2 border-slate-950 bg-slate-50 px-3 py-2.5 font-bold text-slate-950"
      >
        <span>Email notifikasi setiap transaksi sukses</span>
        <input v-model="notifyOnSale" type="checkbox" class="h-4 w-4 accent-slate-950" />
      </label>
      <label
        class="flex cursor-pointer items-center justify-between gap-2 border-2 border-slate-950 bg-slate-50 px-3 py-2.5 font-bold text-slate-950"
      >
        <span>Email peringatan jika webhook gagal</span>
        <input v-model="notifyOnWebhookFail" type="checkbox" class="h-4 w-4 accent-slate-950" />
      </label>
    </div>

    <div class="flex flex-wrap items-center justify-between gap-3 pt-1">
      <span
        v-if="feedback"
        :class="feedback.err ? 'text-rose-700' : 'text-emerald-700'"
        class="font-mono text-[11px] font-bold"
      >
        {{ feedback.msg }}
      </span>
      <span v-else></span>
      <AppButton type="submit" variant="accent" size="sm" :loading="saving">
        Simpan Profil Bisnis
      </AppButton>
    </div>
  </form>
</template>
