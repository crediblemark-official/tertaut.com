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
const showPassword = ref(false);
const loading = ref(false);
const error = ref("");

function sanitizeRedirect(raw: unknown): string {
  if (typeof raw !== "string") return "/dashboard/products";
  const trimmed = raw.trim();
  if (!trimmed.startsWith("/") || trimmed.startsWith("//") || trimmed.startsWith("/\\")) {
    return "/dashboard/products";
  }
  return trimmed;
}

async function submit() {
  error.value = "";
  if (mode.value === "signup" && password.value.length < 8) {
    error.value = "Password minimal 8 karakter.";
    return;
  }
  loading.value = true;
  try {
    if (mode.value === "signin") {
      const { error: err } = await authClient.signIn.email({
        email: email.value.trim(),
        password: password.value,
      });
      if (err) throw new Error(err.message || "Email atau password salah");
    } else {
      const { error: err } = await authClient.signUp.email({
        name: name.value.trim(),
        email: email.value.trim(),
        password: password.value,
      });
      if (err) throw new Error(err.message || "Gagal mendaftar akun");
    }
    await router.push(sanitizeRedirect(route.query.redirect));
  } catch (e: any) {
    error.value = e?.message || "Gagal memproses autentikasi";
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <div class="flex min-h-screen items-center justify-center bg-[#FAF8F5] px-4 py-10">
    <div class="brutal-card w-full max-w-sm p-6">
      <div class="mb-6 flex items-center justify-between border-b border-zinc-900/15 pb-4">
        <a href="/" class="flex items-center gap-2 font-semibold text-zinc-950">
          <span
            class="flex h-7 w-7 items-center justify-center border-2 border-zinc-950 bg-amber-300 text-xs font-bold text-zinc-950 shadow-[2px_2px_0_#09090b]"
            >T</span
          >
          <span>Tertaut</span>
        </a>
        <span class="brutal-badge-beta">CONSOLE</span>
      </div>

      <h1 class="text-xl font-bold tracking-tight text-zinc-950">
        {{ mode === "signin" ? "Masuk ke Console" : "Buat Akun Vendor" }}
      </h1>
      <p class="mt-1 text-xs text-zinc-600">
        {{
          mode === "signin"
            ? "Kelola produk, lisensi Ed25519, dan payout MoR Anda."
            : "Mulai gratis — tidak perlu kartu kredit."
        }}
      </p>

      <div role="alert" aria-live="polite">
        <div
          v-if="error"
          class="mt-4 border-2 border-rose-600 bg-rose-50 p-3 text-xs font-medium text-rose-800"
        >
          {{ error }}
        </div>
      </div>

      <form @submit.prevent="submit" class="mt-5 space-y-4">
        <div v-if="mode === 'signup'">
          <label for="login-name" class="mb-1 block text-xs font-semibold text-zinc-800">
            Nama Lengkap / Studio
          </label>
          <input
            id="login-name"
            v-model="name"
            type="text"
            required
            autocomplete="name"
            class="brutal-input min-h-[44px] text-sm"
          />
        </div>
        <div>
          <label for="login-email" class="mb-1 block text-xs font-semibold text-zinc-800">
            Email
          </label>
          <input
            id="login-email"
            v-model="email"
            type="email"
            required
            autocomplete="email"
            class="brutal-input min-h-[44px] text-sm"
          />
        </div>
        <div>
          <label for="login-password" class="mb-1 block text-xs font-semibold text-zinc-800">
            Password
          </label>
          <div class="relative">
            <input
              id="login-password"
              v-model="password"
              :type="showPassword ? 'text' : 'password'"
              required
              :minlength="mode === 'signup' ? 8 : undefined"
              :autocomplete="mode === 'signin' ? 'current-password' : 'new-password'"
              class="brutal-input min-h-[44px] pr-16 text-sm"
            />
            <button
              type="button"
              @click="showPassword = !showPassword"
              class="absolute inset-y-0 right-0 flex items-center px-3 font-mono text-[11px] font-semibold text-zinc-600 hover:text-zinc-950"
            >
              {{ showPassword ? "Tutup" : "Lihat" }}
            </button>
          </div>
          <p v-if="mode === 'signup'" class="mt-1 text-[11px] text-zinc-500">Minimal 8 karakter.</p>
        </div>
        <button type="submit" :disabled="loading" class="brutal-btn min-h-[44px] w-full text-sm">
          {{ loading ? "Memproses..." : mode === "signin" ? "Masuk ke Console" : "Daftar Akun" }}
        </button>
      </form>

      <div class="mt-5 border-t border-zinc-900/15 pt-4 text-center">
        <button
          type="button"
          @click="
            mode = mode === 'signin' ? 'signup' : 'signin';
            error = '';
          "
          class="min-h-[44px] w-full text-xs font-medium text-zinc-700 underline hover:text-zinc-950"
        >
          {{ mode === "signin" ? "Belum punya akun? Daftar gratis" : "Sudah punya akun? Masuk" }}
        </button>
      </div>
    </div>
  </div>
</template>
