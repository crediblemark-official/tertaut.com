import { computed, ref } from "vue";
import en from "../i18n/en.json";
import id from "../i18n/id.json";

export type Locale = "id" | "en";

const STORAGE_KEY = "tertaut_locale";

function readInitialLocale(): Locale {
  if (typeof window === "undefined") return "id";
  const stored = window.localStorage.getItem(STORAGE_KEY);
  return stored === "en" ? "en" : "id";
}

const currentLocale = ref<Locale>(readInitialLocale());

if (typeof document !== "undefined") {
  document.documentElement.lang = currentLocale.value;
}

const DICTIONARIES = { id, en } as const;

function resolvePath(obj: Record<string, unknown>, path: string): string {
  const parts = path.split(".");
  let cursor: unknown = obj;
  for (const part of parts) {
    if (cursor && typeof cursor === "object" && part in cursor) {
      cursor = (cursor as Record<string, unknown>)[part];
    } else {
      return path;
    }
  }
  return typeof cursor === "string" ? cursor : path;
}

export function useI18n() {
  const locale = computed(() => currentLocale.value);

  function setLocale(next: Locale) {
    currentLocale.value = next;
    if (typeof window !== "undefined") {
      window.localStorage.setItem(STORAGE_KEY, next);
    }
    if (typeof document !== "undefined") {
      document.documentElement.lang = next;
    }
  }

  function toggleLocale() {
    setLocale(currentLocale.value === "id" ? "en" : "id");
  }

  function t(key: string, vars?: Record<string, string | number>): string {
    const dict = DICTIONARIES[currentLocale.value] as unknown as Record<string, unknown>;
    let text = resolvePath(dict, key);
    if (vars) {
      for (const [k, v] of Object.entries(vars)) {
        text = text.replaceAll(`{{${k}}}`, String(v));
      }
    }
    return text;
  }

  return {
    locale,
    setLocale,
    toggleLocale,
    t,
  };
}
