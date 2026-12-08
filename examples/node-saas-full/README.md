# Tertaut Node / Bun SaaS Full-Feature Example

Contoh backend SaaS lengkap (Bun / Node TypeScript) yang mengintegrasikan seluruh fitur S2S & SaaS Tertaut:

1. **Outbound Webhook Receiver (`POST /webhooks/tertaut`):** Verifikasi tanda tangan HMAC-SHA256 (`x-tertaut-signature`) dengan `timingSafeEqual`.
2. **Entitlements Guard (`GET /api/pro-feature?email=...`):** Mengecek `GET /v1/customers/:email/entitlements` menggunakan `x-tertaut-api-key`.
3. **S2S Licensing:** `issueLicense`, `revokeLicense`.
4. **Checkout & Kupon:** `createCheckoutSession`.
5. **Usage Metering:** `syncUsageMetric`.
6. **Offline Ed25519 Lease Verifier:** `verifyOfflineLease` untuk deployment self-hosted/air-gapped.

## Menjalankan & Pengujian

```bash
cd examples/node-saas-full
bun test
TERTAUT_API_KEY="tt_live_..." bun run start
```
