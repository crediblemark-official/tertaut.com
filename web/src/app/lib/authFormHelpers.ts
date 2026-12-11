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

export async function startSamlSsoLogin(email: string, redirectTarget: string): Promise<void> {
  const res = await fetch(
    `/v1/enterprise/saml/login?email=${encodeURIComponent(email)}&redirect=${encodeURIComponent(redirectTarget)}&format=json`
  );
  const body = await res.json().catch(() => ({}));
  if (!res.ok) {
    throw new Error(
      body?.message || body?.error || "Konfigurasi SAML SSO untuk domain tersebut tidak ditemukan"
    );
  }
  const form = document.createElement("form");
  form.method = "POST";
  form.action = body.idpSsoUrl;
  const samlInput = document.createElement("input");
  samlInput.type = "hidden";
  samlInput.name = "SAMLRequest";
  samlInput.value = body.samlRequest;
  form.appendChild(samlInput);
  if (body.relayState) {
    const relayInput = document.createElement("input");
    relayInput.type = "hidden";
    relayInput.name = "RelayState";
    relayInput.value = body.relayState;
    form.appendChild(relayInput);
  }
  document.body.appendChild(form);
  form.submit();
}
