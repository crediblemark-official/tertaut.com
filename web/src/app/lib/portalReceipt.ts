import { formatCurrency } from "./api";
import type { PortalInvoice } from "./portalTypes";

function escapeHtml(raw: string): string {
  return raw
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

export interface ReceiptLabels {
  title: string;
  id: string;
  item: string;
  reference: string;
  customer: string;
  provider: string;
  status: string;
  date: string;
  printBtn: string;
}

export function downloadPortalReceipt(
  inv: PortalInvoice,
  opts: {
    locale: string;
    brandName?: string | null;
    email?: string;
    labels: ReceiptLabels;
  }
): void {
  const issuer = escapeHtml(opts.brandName || "Tertaut");
  const title = escapeHtml(opts.labels.title);
  const lang = opts.locale === "en" ? "en" : "id";
  const dateText = escapeHtml(
    new Date(inv.createdAt).toLocaleString(lang === "en" ? "en-US" : "id-ID")
  );

  const rows = [
    [opts.labels.id, inv.id],
    [opts.labels.item, inv.title],
    [opts.labels.reference, inv.reference || "-"],
    [opts.labels.customer, opts.email || "-"],
    [opts.labels.provider, inv.provider],
    [opts.labels.status, inv.status.toUpperCase()],
    [opts.labels.date, dateText],
  ]
    .map(
      ([label, val]) => `<tr><th>${escapeHtml(label)}</th><td>${escapeHtml(String(val))}</td></tr>`
    )
    .join("");

  const html = `<!doctype html>
<html lang="${lang}">
<head>
  <meta charset="utf-8" />
  <title>${title} — ${escapeHtml(inv.id)}</title>
  <style>
    * { box-sizing: border-box; }
    body { margin: 0; padding: 32px 16px; background: #f8f9fb; color: #020617; font-family: ui-sans-serif, system-ui, -apple-system, sans-serif; }
    .card { max-width: 620px; margin: 0 auto; background: #ffffff; border: 2px solid #020617; box-shadow: 4px 4px 0 #020617; }
    .head { display: flex; justify-content: space-between; align-items: center; gap: 16px; padding: 20px 24px; border-bottom: 2px solid #020617; background: #fef3c7; }
    .brand { font-family: ui-monospace, monospace; font-size: 12px; font-weight: 800; letter-spacing: 0.08em; text-transform: uppercase; color: #b45309; }
    h1 { margin: 4px 0 0; font-size: 20px; font-weight: 800; }
    .amount { text-align: right; font-family: ui-monospace, monospace; font-size: 20px; font-weight: 800; }
    table { width: 100%; border-collapse: collapse; }
    th, td { padding: 12px 24px; border-bottom: 1px solid #e2e8f0; text-align: left; font-size: 13px; }
    th { width: 40%; color: #475569; font-weight: 600; }
    td { font-family: ui-monospace, monospace; color: #020617; word-break: break-word; }
    .foot { display: flex; justify-content: space-between; align-items: center; padding: 16px 24px; background: #f8fafc; font-size: 12px; color: #64748b; }
    .btn { border: 2px solid #020617; background: #020617; color: #ffffff; padding: 8px 14px; font-size: 12px; font-weight: 700; cursor: pointer; }
    @media print { body { background: #fff; padding: 0; } .card { box-shadow: none; } .btn { display: none; } }
  </style>
</head>
<body>
  <div class="card">
    <div class="head">
      <div>
        <div class="brand">${issuer}</div>
        <h1>${title}</h1>
      </div>
      <div class="amount">${escapeHtml(formatCurrency(inv.amount, inv.currency))}</div>
    </div>
    <table>${rows}</table>
    <div class="foot">
      <span>${issuer} · Self-Service Portal</span>
      <button class="btn" onclick="window.print()">${escapeHtml(opts.labels.printBtn)}</button>
    </div>
  </div>
</body>
</html>`;

  const blob = new Blob([html], { type: "text/html;charset=utf-8" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = `receipt-${inv.id}.html`;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  URL.revokeObjectURL(url);
}
