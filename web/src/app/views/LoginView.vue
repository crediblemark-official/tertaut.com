<script setup lang="ts">
import BrandLogo from "../components/BrandLogo.vue";
import AppBadge from "../components/common/AppBadge.vue";
import AppButton from "../components/common/AppButton.vue";
import AppInput from "../components/common/AppInput.vue";
import { useAuthForm } from "../composables/useAuthForm";
import { useI18n } from "../composables/useI18n";

const { t } = useI18n();

const {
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
} = useAuthForm();
</script>

<template>
  <div
    class="flex min-h-screen flex-col items-center justify-start bg-surface sm:justify-center sm:bg-canvas sm:px-4 sm:py-10"
  >
    <div
      class="w-full max-w-md border-b-2 border-slate-950 bg-surface p-5 sm:border-2 sm:p-7 sm:wa-dialog-offset"
    >
      <div class="mb-5 flex items-center justify-between border-b-2 border-slate-950 pb-4">
        <a href="/" class="flex items-center transition-opacity hover:opacity-85">
          <BrandLogo :size="28" />
        </a>
        <AppBadge tone="warning">{{ t("login.consoleBadge") }}</AppBadge>
      </div>

      <!-- Mode Tabs -->
      <div
        v-if="mode === 'signin' || mode === 'signup'"
        class="grid grid-cols-2 border-2 border-slate-950 bg-slate-100 p-0.5 text-xs font-bold"
      >
        <button
          type="button"
          @click="switchMode('signin')"
          :class="[
            'min-h-[44px] transition-colors sm:min-h-[38px]',
            mode === 'signin' ? 'bg-slate-950 text-white' : 'text-slate-600 hover:text-slate-950',
          ]"
        >
          {{ t("login.signInTab") }}
        </button>
        <button
          type="button"
          @click="switchMode('signup')"
          :class="[
            'min-h-[44px] transition-colors sm:min-h-[38px]',
            mode === 'signup' ? 'bg-slate-950 text-white' : 'text-slate-600 hover:text-slate-950',
          ]"
        >
          {{ t("login.signUpTab") }}
        </button>
      </div>

      <div class="mt-5">
        <h1 class="text-xl font-extrabold tracking-tight text-slate-950">
          {{
            mode === "signin"
              ? t("login.titleSignin")
              : mode === "signup"
                ? t("login.titleSignup")
                : mode === "forgot"
                  ? t("login.titleForgot")
                  : mode === "sso"
                    ? t("login.titleSso")
                    : t("login.titleReset")
          }}
        </h1>
        <p class="mt-1 text-xs text-slate-600">
          {{
            mode === "signin"
              ? t("login.subSignin")
              : mode === "signup"
                ? t("login.subSignup")
                : mode === "forgot"
                  ? t("login.subForgot")
                  : mode === "sso"
                    ? t("login.subSso")
                    : t("login.subReset")
          }}
        </p>
      </div>

      <div role="alert" aria-live="polite">
        <div
          v-if="error"
          class="mt-4 rounded-none border-2 border-slate-950 bg-rose-50 p-3 text-xs font-medium text-rose-700"
        >
          {{ error }}
        </div>
        <div
          v-if="successMsg"
          class="mt-4 rounded-none border-2 border-slate-950 bg-emerald-50 p-3 text-xs font-medium text-emerald-700"
        >
          {{ successMsg }}
        </div>
      </div>

      <div v-if="googleEnabled && (mode === 'signin' || mode === 'signup')" class="mt-5">
        <AppButton
          variant="secondary"
          block
          :loading="googleLoading"
          :disabled="loading || checkingSession"
          @click="signInWithGoogle"
        >
          <svg class="h-4 w-4 shrink-0" viewBox="0 0 24 24" aria-hidden="true">
            <path
              fill="#4285F4"
              d="M23.745 12.27c0-.7-.06-1.4-.19-2.07H12v4.51h6.6c-.29 1.52-1.14 2.82-2.4 3.68v3.05h3.88c2.27-2.09 3.665-5.17 3.665-9.17Z"
            />
            <path
              fill="#34A853"
              d="M12 24c3.24 0 5.95-1.08 7.93-2.91l-3.88-3.05c-1.08.72-2.45 1.16-4.05 1.16-3.12 0-5.77-2.11-6.72-4.96H1.29v3.14C3.26 21.3 7.31 24 12 24Z"
            />
            <path
              fill="#FBBC05"
              d="M5.28 14.24c-.24-.72-.38-1.49-.38-2.24s.14-1.52.38-2.24V6.62H1.29C.47 8.24 0 10.06 0 12s.47 3.76 1.29 5.38l3.99-3.14Z"
            />
            <path
              fill="#EA4335"
              d="M12 4.75c1.77 0 3.35.61 4.6 1.8l3.42-3.42C17.95 1.19 15.24 0 12 0 7.31 0 3.26 2.7 1.29 6.62l3.99 3.14c.95-2.85 3.6-4.96 6.72-4.96Z"
            />
          </svg>
          <span>{{ googleLoading ? t("login.redirecting") : t("login.continueGoogle") }}</span>
        </AppButton>

        <div class="my-5 flex items-center gap-3">
          <div class="h-px flex-1 bg-slate-200"></div>
          <span class="font-mono text-[10px] font-semibold uppercase tracking-wider text-slate-600">
            {{ t("login.orEmail") }}
          </span>
          <div class="h-px flex-1 bg-slate-200"></div>
        </div>
      </div>

      <form @submit.prevent="submit" class="mt-4 space-y-4">
        <AppInput
          v-if="mode === 'signup'"
          id="login-name"
          v-model="name"
          :label="t('login.nameLabel')"
          :placeholder="t('login.namePlaceholder')"
          autocomplete="name"
          required
        />
        <AppInput
          v-if="mode !== 'reset'"
          id="login-email"
          v-model="email"
          type="email"
          :label="t('login.emailLabel')"
          placeholder="nama@studio.com"
          autocomplete="email"
          required
        />
        <div v-if="mode !== 'forgot' && mode !== 'sso'" class="space-y-1.5">
          <div class="flex items-center justify-between">
            <label for="login-password" class="block text-xs font-semibold text-slate-700">
              {{ mode === "reset" ? t("login.newPassword") : t("login.password") }}
            </label>
            <button
              v-if="mode === 'signin'"
              type="button"
              @click="switchMode('forgot')"
              class="inline-flex min-h-[44px] items-center text-xs font-semibold text-amber-700 hover:underline sm:min-h-0"
            >
              {{ t("login.forgotPassword") }}
            </button>
          </div>
          <div class="relative">
            <input
              id="login-password"
              v-model="password"
              :type="showPassword ? 'text' : 'password'"
              required
              placeholder="••••••••"
              :minlength="mode === 'signup' || mode === 'reset' ? 8 : undefined"
              :autocomplete="mode === 'signin' ? 'current-password' : 'new-password'"
              class="min-h-[44px] w-full rounded-none border-2 border-slate-950 bg-surface px-3.5 py-2 pr-16 text-sm text-slate-950 placeholder:text-slate-400 focus:border-amber-600 focus:outline-none focus-visible:outline-2 focus-visible:outline-amber-600"
            />
            <button
              type="button"
              :aria-label="showPassword ? t('login.hidePass') : t('login.showPass')"
              @click="showPassword = !showPassword"
              class="absolute inset-y-0 right-0 flex min-w-[44px] items-center justify-center px-3 font-mono text-xs font-semibold text-slate-600 hover:text-slate-950"
            >
              {{ showPassword ? t("login.closePass") : t("login.viewPass") }}
            </button>
          </div>
          <p v-if="mode === 'signup' || mode === 'reset'" class="text-xs text-slate-600">
            {{ t("login.minChars") }}
          </p>
        </div>

        <AppButton
          type="submit"
          block
          :loading="loading"
          :disabled="googleLoading || checkingSession"
        >
          {{
            mode === "signin"
              ? t("login.submitSignin")
              : mode === "signup"
                ? t("login.submitSignup")
                : mode === "forgot"
                  ? t("login.submitForgot")
                  : mode === "sso"
                    ? t("login.submitSso")
                    : t("login.submitReset")
          }}
        </AppButton>

        <AppButton
          v-if="mode === 'signin'"
          variant="ghost"
          size="sm"
          block
          @click="switchMode('sso')"
        >
          {{ t("login.ssoBtn") }}
        </AppButton>
        <AppButton
          v-if="mode === 'forgot' || mode === 'reset' || mode === 'sso'"
          variant="ghost"
          size="sm"
          block
          @click="switchMode('signin')"
        >
          {{ t("login.backToSignin") }}
        </AppButton>
      </form>

      <div
        class="mt-6 flex items-center justify-between border-t-2 border-slate-950 pt-4 text-xs font-medium text-slate-600"
      >
        <a
          href="/"
          class="min-h-[44px] inline-flex items-center hover:text-slate-950 hover:underline"
        >
          {{ t("login.home") }}
        </a>
        <a
          href="/portal/"
          class="min-h-[44px] inline-flex items-center hover:text-slate-950 hover:underline"
        >
          {{ t("login.customerPortal") }}
        </a>
      </div>
    </div>
  </div>
</template>
