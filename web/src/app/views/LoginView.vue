<script setup lang="ts">
import { ref } from "vue";
import { useRoute, useRouter } from "vue-router";
import { authClient } from "../lib/auth";

const router = useRouter();
const route = useRoute();
const mode = ref<"signin" | "signup">("signin");
const name = ref("");
const email = ref("");
const password = ref("");
const loading = ref(false);
const error = ref("");

async function submit() {
  loading.value = true;
  error.value = "";
  try {
    if (mode.value === "signin") {
      const { error: err } = await authClient.signIn.email({
        email: email.value,
        password: password.value,
      });
      if (err) throw new Error(err.message || "Gagal masuk");
    } else {
      const { error: err } = await authClient.signUp.email({
        name: name.value,
        email: email.value,
        password: password.value,
      });
      if (err) throw new Error(err.message || "Gagal mendaftar");
    }
    const redirectTo =
      typeof route.query.redirect === "string" ? route.query.redirect : "/dashboard/";
    await router.push(redirectTo);
  } catch (e: any) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <div class="flex min-h-screen items-center justify-center sm:px-4">
    <div class="w-full max-w-sm border-y border-slate-200 bg-white p-6 sm:rounded-xl sm:border">
      <div class="mb-6 flex items-center justify-between">
        <a href="/" class="flex items-center gap-2 font-semibold text-slate-900">
          <span
            class="flex h-6 w-6 items-center justify-center rounded bg-slate-900 text-xs font-bold text-amber-400"
            >T</span
          >
          <span>Tertaut</span>
        </a>
        <span class="font-mono text-[11px] text-slate-500">better-auth.rs</span>
      </div>

      <h1 class="text-xl font-bold text-slate-900">
        {{ mode === "signin" ? "Masuk ke Dashboard" : "Buat Akun Vendor" }}
      </h1>

      <div role="alert" aria-live="polite">
        <div
          v-if="error"
          class="mt-4 rounded-lg border border-red-200 bg-red-50 p-2.5 text-xs text-red-700"
        >
          {{ error }}
        </div>
      </div>

      <form @submit.prevent="submit" class="mt-5 space-y-4">
        <label v-if="mode === 'signup'" class="block text-xs font-medium text-slate-700">
          Nama
          <input
            v-model="name"
            type="text"
            required
            class="mt-1 min-h-[44px] w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
          />
        </label>
        <label class="block text-xs font-medium text-slate-700">
          Email
          <input
            v-model="email"
            type="email"
            required
            class="mt-1 min-h-[44px] w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
          />
        </label>
        <label class="block text-xs font-medium text-slate-700">
          Password
          <input
            v-model="password"
            type="password"
            required
            class="mt-1 min-h-[44px] w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
          />
        </label>
        <button
          type="submit"
          :disabled="loading"
          class="min-h-[44px] w-full rounded-lg bg-slate-900 px-4 py-2.5 text-sm font-semibold text-white hover:bg-slate-800 disabled:opacity-50"
        >
          {{ loading ? "Memproses..." : mode === "signin" ? "Masuk" : "Daftar" }}
        </button>
      </form>

      <button
        type="button"
        @click="mode = mode === 'signin' ? 'signup' : 'signin'"
        class="mt-4 min-h-[44px] w-full text-center text-xs text-slate-600 underline"
      >
        {{ mode === "signin" ? "Belum punya akun? Daftar" : "Sudah punya akun? Masuk" }}
      </button>
    </div>
  </div>
</template>
