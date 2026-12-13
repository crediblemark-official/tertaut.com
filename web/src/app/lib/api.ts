export function getApiBaseOrigin(): string {
  if (
    typeof window !== "undefined" &&
    (window.location.hostname === "localhost" || window.location.hostname === "127.0.0.1")
  ) {
    return window.location.origin;
  }
  return import.meta.env.PUBLIC_API_BASE_URL || "https://api.tertaut.com";
}

export function getWebOrigin(): string {
  if (
    typeof window !== "undefined" &&
    (window.location.hostname === "localhost" || window.location.hostname === "127.0.0.1")
  ) {
    return window.location.origin;
  }
  return "https://tertaut.com";
}

export function getDocsOrigin(): string {
  if (
    typeof window !== "undefined" &&
    (window.location.hostname === "localhost" || window.location.hostname === "127.0.0.1")
  ) {
    return `${window.location.origin}/docs`;
  }
  return "https://docs.tertaut.com";
}

export function extractApiError(data: unknown, fallback = "Permintaan gagal"): string {
  if (!data) return fallback;
  if (typeof data === "string") {
    const trimmed = data.trim();
    if (trimmed.startsWith("{")) {
      try {
        return extractApiError(JSON.parse(trimmed), fallback);
      } catch {
        return trimmed || fallback;
      }
    }
    return trimmed || fallback;
  }
  if (typeof data === "object") {
    const obj = data as Record<string, any>;
    if (typeof obj.message === "string" && obj.message.trim()) return obj.message;
    if (typeof obj.error === "string" && obj.error.trim()) return obj.error;
    if (obj.error && typeof obj.error === "object") {
      if (typeof obj.error.message === "string" && obj.error.message.trim()) {
        return obj.error.message;
      }
      if (typeof obj.error.code === "string" && obj.error.code.trim()) {
        return obj.error.code;
      }
    }
  }
  return fallback;
}

// NOTE (Split-Origin Migration): When moving frontend to a separate CDN and API to
// https://api.tertaut.com, prefix relative `/v1/*` URLs with `import.meta.env.PUBLIC_API_BASE_URL`
// and pass `credentials: "include"` so cross-origin session cookies are sent.
export async function apiJson<T = any>(url: string, init?: RequestInit): Promise<T> {
  const res = await fetch(url, init);
  const text = await res.text();
  let parsed: any = null;
  if (text) {
    try {
      parsed = JSON.parse(text);
    } catch {
      parsed = text;
    }
  }
  if (!res.ok) {
    const err = new Error(extractApiError(parsed, `HTTP ${res.status}`)) as Error & {
      status?: number;
    };
    err.status = res.status;
    throw err;
  }
  return parsed as T;
}

export function formatCurrency(amountCents: number, currency = "IDR"): string {
  const cur = (currency || "IDR").toUpperCase();
  if (cur === "IDR") {
    return new Intl.NumberFormat("id-ID", {
      style: "currency",
      currency: "IDR",
      maximumFractionDigits: 0,
    }).format(amountCents);
  }
  if (cur === "USDC") {
    const val = (amountCents / 100).toLocaleString("en-US", {
      minimumFractionDigits: 2,
      maximumFractionDigits: 2,
    });
    return `${val} USDC`;
  }
  return new Intl.NumberFormat("en-US", {
    style: "currency",
    currency: cur,
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  }).format(amountCents / 100);
}

export async function copyText(text: string): Promise<boolean> {
  try {
    if (navigator.clipboard && window.isSecureContext) {
      await navigator.clipboard.writeText(text);
      return true;
    }
    const ta = document.createElement("textarea");
    ta.value = text;
    ta.style.position = "fixed";
    ta.style.opacity = "0";
    document.body.appendChild(ta);
    ta.select();
    const ok = document.execCommand("copy");
    document.body.removeChild(ta);
    return ok;
  } catch {
    return false;
  }
}

export function formatTableDate(raw?: string | null): string {
  if (!raw) return "-";
  const d = new Date(raw);
  return Number.isNaN(d.getTime())
    ? "-"
    : d.toLocaleString("id-ID", { dateStyle: "medium", timeStyle: "short" });
}
