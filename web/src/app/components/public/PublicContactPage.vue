<script setup lang="ts">
import { ref } from "vue";
import { useI18n } from "../../composables/useI18n";
import AppSelect from "../common/AppSelect.vue";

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
                class="min-h-[44px] w-full rounded-none border-2 border-slate-950 bg-surface px-3 text-sm text-slate-950 focus:bg-amber-50/40 focus:outline-none"
              />
            </div>
            <AppSelect
              id="ct-topic"
              v-model="contactTopic"
              :label="locale === 'en' ? 'Topic' : 'Topik'"
            >
              <option value="SDK & Licensing">
                {{ locale === "en" ? "SDK & Licensing Integration" : "Integrasi SDK & Lisensi" }}
              </option>
              <option value="Managed Payment & Payout">Managed Payment &amp; Payout</option>
              <option value="Enterprise / Self-Hosted">Enterprise / Self-Hosted</option>
              <option value="Privacy & Legal">
                {{ locale === "en" ? "Privacy & Legal" : "Privasi & Legal" }}
              </option>
            </AppSelect>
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
              class="w-full rounded-none border-2 border-slate-950 bg-surface p-3 text-sm text-slate-950 focus:bg-amber-50/40 focus:outline-none"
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
