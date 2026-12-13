import { Tertaut } from "../../packages/sdk/src/index";

const processedEvents = new Set<string>();
const eventLog: Array<{
  eventType: string;
  paymentId: string;
  status: string;
  receivedAt: string;
}> = [];

function requireEnv(name: string): string {
  const val = process.env[name]?.trim();
  if (!val) {
    throw new Error(`[managed-payment-bun] Missing required env var: ${name}`);
  }
  return val;
}

export async function handleWebhookRequest(
  rawBody: string,
  signature: string,
  secret: string,
  webhookTokenHeader?: string,
  expectedWebhookToken?: string
): Promise<{ ok: boolean; status: number; eventType?: string }> {
  if (!signature || !(await Tertaut.verifyWebhookSignature(rawBody, signature, secret))) {
    return { ok: false, status: 401 };
  }
  if (expectedWebhookToken && webhookTokenHeader !== expectedWebhookToken) {
    return { ok: false, status: 401 };
  }
  const payload = JSON.parse(rawBody) as {
    event_type?: string;
    data?: { payment_id?: string; order_id?: string; status?: string };
  };
  const eventKey = `${payload.event_type || ""}:${payload.data?.payment_id || ""}`;
  if (!processedEvents.has(eventKey)) {
    processedEvents.add(eventKey);
    eventLog.unshift({
      eventType: payload.event_type || "unknown",
      paymentId: payload.data?.payment_id || "-",
      status: payload.data?.status || "-",
      receivedAt: new Date().toISOString(),
    });
    if (eventLog.length > 20) eventLog.pop();
  }
  return { ok: true, status: 200, eventType: payload.event_type };
}

function renderUiHtml(envName: string, baseUrl: string): string {
  return `<!doctype html>
<html lang="id">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width,initial-scale=1" />
  <title>Tertaut Managed Payment — Example UI</title>
  <style>
    :root { color-scheme: light; }
    * { box-sizing: border-box; }
    body { margin: 0; font-family: ui-sans-serif, system-ui, sans-serif; background: #f8fafc; color: #020617; }
    .mono { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; }
    .wrap { max-width: 960px; margin: 0 auto; padding: 24px 16px; }
    .head { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 12px; border-bottom: 2px solid #020617; padding-bottom: 16px; }
    .badge { border: 2px solid #020617; background: #fcd34d; padding: 4px 10px; font-size: 11px; font-weight: 800; text-transform: uppercase; }
    .grid { display: grid; grid-template-columns: 1fr; gap: 20px; margin-top: 20px; }
    @media (min-width: 768px) { .grid { grid-template-columns: 1fr 1fr; } }
    .panel { border: 2px solid #020617; background: #fff; padding: 20px; }
    label { display: block; font-size: 11px; font-weight: 800; text-transform: uppercase; margin: 12px 0 6px; }
    input, select { width: 100%; height: 42px; border: 2px solid #020617; padding: 0 12px; font-size: 13px; background: #fff; }
    .btn { margin-top: 16px; height: 42px; padding: 0 16px; border: 2px solid #020617; background: #fcd34d; font-weight: 800; font-size: 12px; cursor: pointer; }
    .btn-sec { background: #fff; }
    .box { margin-top: 14px; border: 2px solid #020617; background: #f1f5f9; padding: 12px; font-size: 12px; word-break: break-all; }
    .err { background: #fff1f2; color: #9f1239; }
    .ok { background: #ecfdf5; color: #065f46; }
    ul { list-style: none; padding: 0; margin: 12px 0 0; border-top: 1px solid #cbd5e1; }
    li { display: flex; justify-content: space-between; gap: 8px; padding: 10px 0; border-bottom: 1px solid #e2e8f0; font-size: 12px; }
  </style>
</head>
<body>
  <div class="wrap">
    <header class="head">
      <div>
        <div class="mono" style="font-size:11px;font-weight:700;color:#b45309">TERTAUT SDK EXAMPLE</div>
        <h1 style="margin:4px 0 0;font-size:22px;font-weight:800">Managed Payment Integration</h1>
      </div>
      <div style="display:flex;gap:8px;align-items:center">
        <span class="badge mono">${envName}</span>
        <span class="mono" style="font-size:11px;color:#475569">Target: ${baseUrl}</span>
      </div>
    </header>

    <div class="grid">
      <section class="panel">
        <h2 style="margin:0;font-size:14px;font-weight:800;text-transform:uppercase">Buat Payment Link</h2>
        <form id="checkout-form">
          <label class="mono" for="orderId">Order ID</label>
          <input id="orderId" class="mono" value="ORD-${Date.now()}" />
          <label class="mono" for="amount">Nominal (IDR)</label>
          <input id="amount" type="number" class="mono" value="50000" min="10000" />
          <label class="mono" for="method">Channel Pembayaran</label>
          <select id="method" class="mono">
            <option value="qris">QRIS</option>
            <option value="va">Virtual Account</option>
            <option value="ewallet">E-Wallet</option>
          </select>
          <label class="mono" for="email">Email Pelanggan (Opsional)</label>
          <input id="email" type="email" placeholder="buyer@example.com" />
          <button class="btn mono" type="submit">Buat Payment Link</button>
        </form>
        <div id="checkout-out" class="box mono" style="display:none"></div>
      </section>

      <section class="panel">
        <div style="display:flex;justify-content:space-between;align-items:center;gap:8px">
          <h2 style="margin:0;font-size:14px;font-weight:800;text-transform:uppercase">Webhook Listener Log</h2>
          <button id="sim-wh" class="btn btn-sec mono" style="margin-top:0;height:34px" type="button">Test Webhook Lokal</button>
        </div>
        <p style="margin:8px 0 0;font-size:12px;color:#475569">
          Endpoint <code class="mono">POST /webhook/tertaut</code> memverifikasi HMAC <code class="mono">x-tertaut-signature</code> dan <code class="mono">x-webhook-token</code>.
        </p>
        <ul id="events-list"></ul>
      </section>
    </div>
  </div>
  <script>
    const out = document.getElementById("checkout-out");
    const list = document.getElementById("events-list");
    async function refreshEvents() {
      const res = await fetch("/events");
      const data = await res.json();
      list.innerHTML = data.events.length
        ? data.events.map(e => '<li><span class="mono"><strong>' + e.eventType + '</strong> · ' + e.paymentId + '</span><span class="mono">' + e.status + '</span></li>').join("")
        : '<li style="color:#64748b">Belum ada webhook diterima.</li>';
    }
    document.getElementById("checkout-form").addEventListener("submit", async (e) => {
      e.preventDefault();
      out.style.display = "block";
      out.className = "box mono";
      out.textContent = "Membuat payment link...";
      try {
        const res = await fetch("/checkout", {
          method: "POST",
          headers: { "content-type": "application/json" },
          body: JSON.stringify({
            orderId: document.getElementById("orderId").value,
            amount: Number(document.getElementById("amount").value),
            paymentMethod: document.getElementById("method").value,
            customerEmail: document.getElementById("email").value || undefined,
          }),
        });
        const data = await res.json();
        if (!res.ok) throw new Error(data.error || JSON.stringify(data));
        out.className = "box mono ok";
        out.innerHTML = 'Link siap: <a href="' + data.payment_link_url + '" target="_blank" rel="noopener noreferrer">' + data.payment_link_url + '</a>';
      } catch (err) {
        out.className = "box mono err";
        out.textContent = "Gagal: " + (err.message || err);
      }
    });
    document.getElementById("sim-wh").addEventListener("click", async () => {
      await fetch("/simulate-local-webhook", { method: "POST" });
      await refreshEvents();
    });
    refreshEvents();
  </script>
</body>
</html>`;
}

if (import.meta.main) {
  const apiKey = requireEnv("TERTAUT_MP_API_KEY");
  const baseUrl = requireEnv("TERTAUT_BASE_URL");
  const webhookSecret = requireEnv("TERTAUT_WEBHOOK_SECRET");
  const webhookToken = process.env.TERTAUT_WEBHOOK_TOKEN?.trim() || undefined;
  const port = Number(process.env.EXAMPLE_PORT || 4010);

  const tertaut = new Tertaut({ apiKey, baseUrl });

  Bun.serve({
    port,
    async fetch(req) {
      const url = new URL(req.url);

      if (req.method === "GET" && url.pathname === "/") {
        return new Response(renderUiHtml(tertaut.environment, baseUrl), {
          headers: { "content-type": "text/html; charset=utf-8" },
        });
      }

      if (req.method === "GET" && url.pathname === "/health") {
        return Response.json({ ok: true, env: tertaut.environment });
      }

      if (req.method === "GET" && url.pathname === "/events") {
        return Response.json({ events: eventLog });
      }

      if (req.method === "POST" && url.pathname === "/checkout") {
        try {
          const body = (await req.json().catch(() => ({}))) as {
            orderId?: string;
            amount?: number;
            paymentMethod?: string;
            customerEmail?: string;
          };
          const result = await tertaut.payments.create({
            orderId: body.orderId || `ORD-${Date.now()}`,
            amount: Number(body.amount || 50_000),
            currency: "IDR",
            paymentMethod: body.paymentMethod || "qris",
            customerEmail: body.customerEmail,
          });
          return Response.json(result, { status: 201 });
        } catch (err: any) {
          return Response.json({ error: err?.message || "Checkout error" }, { status: 502 });
        }
      }

      if (req.method === "POST" && url.pathname === "/simulate-local-webhook") {
        const rawBody = JSON.stringify({
          event_type: "payment.succeeded",
          data: {
            payment_id: `mpay_local_${Date.now()}`,
            order_id: `ORD-${Date.now()}`,
            status: "paid",
          },
        });
        const hasher = new Bun.CryptoHasher("sha256", webhookSecret);
        hasher.update(rawBody);
        const sig = hasher.digest("hex");
        const res = await handleWebhookRequest(
          rawBody,
          sig,
          webhookSecret,
          webhookToken,
          webhookToken
        );
        return Response.json(res, { status: res.status });
      }

      if (req.method === "POST" && url.pathname === "/webhook/tertaut") {
        const rawBody = await req.text();
        const sig = req.headers.get("x-tertaut-signature") || "";
        const tok = req.headers.get("x-webhook-token") || "";
        const res = await handleWebhookRequest(rawBody, sig, webhookSecret, tok, webhookToken);
        return Response.json(res, { status: res.status });
      }

      return new Response("Not Found", { status: 404 });
    },
  });

  console.log(`Managed Payment example UI listening on http://localhost:${port}`);
}
