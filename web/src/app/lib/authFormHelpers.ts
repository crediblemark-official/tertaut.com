export function sanitizeRedirect(raw: unknown): string {
  if (typeof raw !== "string") return "/dashboard/products";
  const trimmed = raw.trim();
  if (!trimmed.startsWith("/") || trimmed.startsWith("//") || trimmed.startsWith("/\\")) {
    return "/dashboard/products";
  }
  return trimmed;
}

export function mapAuthError(rawMsg: string | undefined, fallback: string): string {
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
