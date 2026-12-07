# Panduan Fitur & Integrasi Developer — Tertaut

Dokumentasi Arsitektur, Kriptografi Lisensi, Alur Komersial, dan Implementasi SDK.

## 1. Gambaran Umum Arsitektur Tertaut

Tertaut adalah platform **Unified Licensing, Entitlement & MoR (Merchant of Record) Connector** yang dirancang untuk menjembatani ekosistem monetisasi produk perangkat lunak modern.

Arsitektur Tertaut dibangun di atas tiga lapisan modular yang saling terhubung:

- **Lapisan Komersial (MoR & Payment Connector):** Gateway pemrosesan webhook yang terhubung ke kanal pembayaran lokal Indonesia (Mayar.id, Xendit, Midtrans) dan penyedia MoR global (Polar.sh, Creem.io, Paddle, Stripe).
- **Lapisan Inti (Tertaut Core & Ed25519 Signer):** Pusat pengelolaan state produk, penegakan hak akses (_entitlement_), konfigurasi alokasi perangkat (HWID), metering kuota dinamis, serta engine kriptografi asimetris Ed25519.
- **Lapisan Klien (Native SDK & Package Proxy):** Pustaka ringan untuk aplikasi desktop, backend mandiri, Android B2B, atau proxy autentikasi paket (`npm`, `Composer`, `Cargo`, `Docker`).

| Lapisan Arsitektur | Komponen Utama              | Protokol / Standar          | Fungsi Utama                                                                            |
| :----------------- | :-------------------------- | :-------------------------- | :-------------------------------------------------------------------------------------- |
| Komersial          | MoR & Payment Connector     | Webhook, HTTPS REST         | Otomatisasi siklus hidup lisensi dari status invoice dan pembayaran.                    |
| Inti               | Core & Cryptographic Signer | Ed25519, Asymmetric Keypair | Pengelolaan hak entitlement, penegakan limit HWID, dan penandatanganan token.           |
| Klien              | Native SDK & Package Proxy  | In-memory verification, CLI | Verifikasi tanda tangan lokal (`<1 ms`), pelacakan kuota offline, dan gatekeeper paket. |

---

## 2. Fitur Utama & Cara Kerja Teknisnya

### A. Validasi Offline-First dengan Ed25519 Signed Lease

1. **Aktivasi Awal (Online Handshake):** Klien mengirimkan kunci lisensi beserta fingerprint perangkat keras (`hwid`). Server Tertaut memvalidasi kuota slot dan menerbitkan payload JSON/MessagePack bertanda tangan Ed25519.
2. **Verifikasi Lokal (`<1 ms`):** SDK menyimpan token lease secara lokal dan memverifikasi tanda tangan digital menggunakan **Public Key Ed25519** produk tanpa koneksi jaringan.
3. **Grace Period & Air-Gapped:** Mendukung tenggang waktu offline (_grace period_) dan alur _challenge-response_ (`TAUT-REQ` / `TAUT-RES`) untuk lingkungan terisolasi (_air-gapped_).

### B. Smart Hardware Fingerprinting (HWID) & 3 Model Lisensi

- **`node_locked`:** Mengikat perangkat menggunakan hash `blake3` dari CPU, UUID motherboard, dan `machine-id` OS dengan toleransi drift pembaruan OS.
- **`floating` (Concurrent Seats):** Pola _lease + heartbeat_ berkala untuk kursi tim simultan; slot otomatis dibebaskan jika heartbeat timeout.
- **`usage_metered` (Local-First AI / Compute Metering):** Pencatatan kuota lokal atomik lalu disinkronkan secara batch ke `/v1/metering/sync`.

### C. Dual-Track MoR & Payment Connector

- Menerima webhook pembayaran lokal (`mayar`, `xendit`, `midtrans`) dan global (`stripe`, `polar`, `paddle`, `creem`) di `/v1/webhooks/{provider}/{app_id}`.
- Otomatis menerbitkan lisensi, mencatat **Settlement Ledger**, dan mengirim email berisi kunci lisensi ke pembeli via Resend, serta otomatis mencabut (`REVOKED`) saat refund/chargeback.

### D. License-Gated Package & Repo Proxy

- Endpoint `/proxy/{ecosystem}/{app_id}/*` memverifikasi kunci lisensi sebagai Bearer/Basic token sebelum meneruskan paket dari registry `npm`, `composer`, `cargo`, `docker`, atau `github`.

### E. White-Label Self-Serve Customer Portal

- Portal mandiri (`/portal`) dengan autentikasi magic-link via email untuk melihat perangkat aktif dan melakukan **Reset HWID** mandiri.

---

## 3. Panduan Integrasi End-to-End untuk Developer

### Langkah 1: Buat Produk & Ambil Kredensial di Dashboard

1. Buka `/dashboard/`, klik **+ Produk Baru**, isi nama produk, slug, dan model lisensi (`desktop_onprem`, `floating_seat`, `ai_metered`, `proxy_only`).
2. Masuk ke **Workspace Produk**, salin **App ID** dan klik **Salin Ed25519 Key** di topbar.

### Langkah 2: Hubungkan Jalur Pembayaran

1. Buka tab **Integrasi** untuk menghubungkan Mayar.id, Xendit, Midtrans, Stripe, Polar.sh, Paddle, atau Creem.io.
2. Tempelkan Webhook URL `/v1/webhooks/{provider}/{app_id}` ke penyedia pembayaran Anda.
3. Uji alur otomatis dari tab **Ringkasan** menggunakan tombol **Simulasi Pembelian**.

### Langkah 3: Tanamkan SDK ke Aplikasi Klien

```ts
import { Tertaut } from "@tertaut/sdk";

const client = new Tertaut({
  serverUrl: "https://api.tertaut.id",
  appId: "app_a1b2c3",
  publicKey: "BASE64_ED25519_PUBLIC_KEY",
  gracePeriodDays: 7,
});

await client.activate(userInputKey);
const status = await client.verifyOfflineOrOnline();
if (!status.active) {
  throw new Error("Lisensi tidak valid atau kedaluwarsa.");
}
```

### Langkah 4: 3 Jalur Otomatisasi Penerbitan Lisensi

1. **Checkout / MoR Bawaan Tertaut (Zero-Code)**
2. **Webhook Payment Gateway / MoR Sendiri (No-Code):** `/v1/webhooks/{provider}/{app_id}`
3. **Server API Kustom:**

```http
POST /v1/licenses/issue
Authorization: Bearer trt_live_xxxxxxxxxxxx
Content-Type: application/json

{
  "app_id": "app_a1b2c3",
  "customer_email": "pembeli@mail.com",
  "model": "node_locked",
  "max_devices": 2
}
```
