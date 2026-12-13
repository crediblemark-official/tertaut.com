# Tertaut Managed Payment Example (Bun + `@tertaut/sdk`)

Contoh server integrasi **Managed Payment** yang membaca konfigurasi dari `.env`:

- `POST /checkout` membuat Payment Link melalui `tertaut.payments.create(...)`
- `POST /webhook/tertaut` memverifikasi `x-tertaut-signature` (HMAC-SHA256) dan `x-webhook-token`

## Setup `.env`

```bash
cp .env.example .env
# Atau generate key acak baru via terminal:
bun run gen:keys
```

Lalu pastikan `TERTAUT_MP_API_KEY`, `TERTAUT_WEBHOOK_SECRET`, dan `TERTAUT_WEBHOOK_TOKEN` di `.env` sesuai dengan akun Managed Payment di dashboard Tertaut Anda.

## Menjalankan

```bash
bun run start
```

## Menjalankan Test

```bash
bun test
```
