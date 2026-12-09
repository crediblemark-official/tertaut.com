# tertaut-sdk

Official Python SDK for **[Tertaut](https://tertaut.com)** — Unified Cryptographic Licensing (Ed25519 offline verification), HWID binding, floating leases, air-gap activation, SaaS entitlements, and usage metering.

## Installation

```bash
pip install tertaut-sdk
```

## Quickstart

### 1. Online Activation & Offline Ed25519 Verification (`<1 ms`)

```python
import os
from tertaut import TertautClient, TertautConfig, verify_ed25519_lease_offline

client = TertautClient(
    TertautConfig(
        server_url=os.environ["TERTAUT_BASE_URL"],
        product_id=os.environ["TERTAUT_APP_ID"],
        public_key_b64=os.environ["TERTAUT_PUBLIC_KEY"],
    )
)

# Activate device online (once)
res = client.activate(license_key="TT-LIVE-XXXX-XXXX")
signed_lease = res["signedLease"]

# Verify locally offline on every startup
check = verify_ed25519_lease_offline(
    signed_lease,
    public_key_b64=os.environ["TERTAUT_PUBLIC_KEY"],
)
assert check.valid, f"License rejected: {check.reason}"
```

### 2. Documentation & API Reference

- Docs: https://tertaut.com/docs/
- Interactive API Reference: https://tertaut.com/docs/api-reference/
- Source: https://github.com/crediblemark-official/tertaut.com
