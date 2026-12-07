# Tauri v2 + Vue 3 + Tertaut Starter Boilerplate

Minimal desktop application template combining **Tauri v2**, **Vue 3**, **`tauri-plugin-tertaut`** (Ed25519 offline verification + HWID binding + local-first usage metering), and dual-track checkout links (**Mayar.id / Xendit** for Indonesia & **Stripe / Polar.sh** for Global).

## Quick Setup

1. Create a Product in your Tertaut Dashboard (`/dashboard`) and copy:
   - `TERTAUT_PRODUCT_ID`
   - `TERTAUT_PUBLIC_KEY_B64` (from **Overview** or `GET /v1/products/{app_id}/public-key`)
2. Connect your payment webhook in **Integrasi**:
   - **Lokal (IDR):** Mayar.id / Xendit / Midtrans
   - **Global (USD):** Stripe / Polar.sh / Paddle / Creem.io
3. Run the Tauri app:
   ```bash
   cd src-tauri && cargo run
   ```
