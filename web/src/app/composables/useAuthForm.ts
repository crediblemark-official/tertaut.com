import { onMounted, ref } from "vue";
import { useRoute, useRouter } from "vue-router";
import { authClient } from "../lib/auth";

export type AuthMode = "signin" | "signup" | "forgot" | "reset";

function sanitizeRedirect(raw: unknown): string {
  if (typeof raw !== "string") return "/dashboard/products";
  const trimmed = raw.trim();
  if (!trimmed.startsWith("/") || trimmed.startsWith("//") || trimmed.startsWith("/\\")) {
    return "/dashboard/products";
  }
  return trimmed;
}

function mapAuthError(rawMsg: string | undefined, fallback: string): string {
  if (!rawMsg) return fallback;
  const lower = rawMsg.toLowerCase();
  if (lower.includes("invalid") && (lower.includes("password") || lower.includes("credential"))) {
    return "Email atau password tidak sesuai. Periksa kembali lalu coba lagi.";
  }
  if (lower.includes("already exists") || lower.includes("duplicate")) {
    return "Email ini sudah terdaftar. Silakan masuk atau gunakan Google.";
  }
  if (lower.includes("access_denied") || lower.includes("canceled")) {
    return "Login dengan Google dibatalkan.";
  }
  return rawMsg;
}

export function useAuthForm() {
  const router = useRouter();
  const route = useRoute();
  const mode = ref<AuthMode>("signin");
  const name = ref("");
  const email = ref("");
  const password = ref("");
  const resetToken = ref("");
  const showPassword = ref(false);
  const loading = ref(false);
  const googleLoading = ref(false);
  const googleEnabled = ref(true);
  const checkingSession = ref(true);
  const error = ref("");
  const successMsg = ref("");

  function switchMode(next: AuthMode) {
    mode.value = next;
    error.value = "";
    successMsg.value = "";
  }

  onMounted(async () => {
    const qToken = route.query.token;
    if (typeof qToken === "string" && qToken.trim()) {
      resetToken.value = qToken.trim();
      mode.value = "reset";
    }
    const qErr = route.query.error;
    if (typeof qErr === "string" && qErr.trim()) {
      error.value = mapAuthError(qErr.trim(), "Autentikasi gagal.");
    }
    try {
      const [sessRes, provRes] = await Promise.all([
        authClient.getSession().catch(() => null),
        fetch("/v1/auth/providers")
          .then((r) => (r.ok ? r.json() : null))
          .catch(() => null),
      ]);
      if (provRes && typeof provRes.google === "boolean") {
        googleEnabled.value = provRes.google;
      }
      if (sessRes?.data?.user) {
        await router.replace(sanitizeRedirect(route.query.redirect));
      }
    } finally {
      checkingSession.value = false;
    }
  });

  async function signInWithGoogle() {
    error.value = "";
    googleLoading.value = true;
    try {
      const res = await authClient.signIn.social({
        provider: "google",
        callbackURL: sanitizeRedirect(route.query.redirect),
      });
      if (res?.error) throw new Error(res.error.message || "Gagal memulai login Google");
    } catch (e: any) {
      error.value = mapAuthError(e?.message, "Gagal terhubung ke Google OAuth.");
      googleLoading.value = false;
    }
  }

  async function submit() {
    error.value = "";
    successMsg.value = "";

    if (mode.value === "forgot") {
      const cleanEmail = email.value.trim();
      if (!cleanEmail || !cleanEmail.includes("@")) {
        error.value = "Masukkan alamat email yang valid.";
        return;
      }
      loading.value = true;
      try {
        const redirectTo =
          typeof window !== "undefined" ? `${window.location.origin}/login/` : "/login/";
        const { error: err } = await authClient.requestPasswordReset({
          email: cleanEmail,
          redirectTo,
        });
        if (err) throw new Error(err.message || "Gagal mengirim email reset password");
        successMsg.value =
          "Jika email terdaftar, tautan reset password telah dikirim ke kotak masuk Anda.";
      } catch (e: any) {
        error.value = mapAuthError(e?.message, "Gagal mengirim permintaan reset password.");
      } finally {
        loading.value = false;
      }
      return;
    }

    if (mode.value === "reset") {
      if (password.value.length < 8) {
        error.value = "Password baru minimal 8 karakter.";
        return;
      }
      loading.value = true;
      try {
        const { error: err } = await authClient.resetPassword({
          newPassword: password.value,
          token: resetToken.value,
        });
        if (err) throw new Error(err.message || "Token reset tidak valid atau kedaluwarsa");
        password.value = "";
        resetToken.value = "";
        mode.value = "signin";
        successMsg.value = "Password berhasil diperbarui. Silakan masuk dengan password baru.";
      } catch (e: any) {
        error.value = mapAuthError(e?.message, "Gagal memperbarui password.");
      } finally {
        loading.value = false;
      }
      return;
    }

    const cleanEmail = email.value.trim();
    if (!cleanEmail || !cleanEmail.includes("@")) {
      error.value = "Masukkan alamat email yang valid.";
      return;
    }
    if (mode.value === "signup") {
      if (name.value.trim().length < 2) {
        error.value = "Nama lengkap atau studio minimal 2 karakter.";
        return;
      }
      if (password.value.length < 8) {
        error.value = "Password minimal 8 karakter.";
        return;
      }
    }

    loading.value = true;
    try {
      if (mode.value === "signin") {
        const { error: err } = await authClient.signIn.email({
          email: cleanEmail,
          password: password.value,
        });
        if (err) throw new Error(err.message || "Email atau password salah");
      } else {
        const { error: err } = await authClient.signUp.email({
          name: name.value.trim(),
          email: cleanEmail,
          password: password.value,
        });
        if (err) throw new Error(err.message || "Gagal mendaftar akun");
      }
      await router.push(sanitizeRedirect(route.query.redirect));
    } catch (e: any) {
      error.value = mapAuthError(e?.message, "Gagal memproses autentikasi.");
    } finally {
      loading.value = false;
    }
  }

  return {
    mode,
    name,
    email,
    password,
    showPassword,
    loading,
    googleLoading,
    googleEnabled,
    checkingSession,
    error,
    successMsg,
    switchMode,
    signInWithGoogle,
    submit,
  };
}
