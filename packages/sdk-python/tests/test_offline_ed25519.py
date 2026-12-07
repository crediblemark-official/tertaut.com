import base64
import json
import unittest
from datetime import datetime, timedelta, timezone

from cryptography.hazmat.primitives import serialization
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey

from tertaut import (
    SignedLicenseLease,
    TertautClient,
    TertautConfig,
    verify_ed25519_lease_offline,
)


def make_signed_lease(priv: Ed25519PrivateKey, overrides: dict | None = None) -> SignedLicenseLease:
    now = datetime.now(timezone.utc)
    payload = {
        "lease_id": "01900000-0000-7000-8000-000000000001",
        "license_id": "01900000-0000-7000-8000-000000000002",
        "product_id": "01900000-0000-7000-8000-000000000003",
        "tenant_id": "app_py_demo",
        "license_type": "NodeLocked",
        "hwid": "hwid_test_device_01",
        "domain": None,
        "features": ["pro", "batch_export"],
        "entitlements": {"pro": True},
        "issued_at": now.isoformat(),
        "expires_at": (now + timedelta(days=30)).isoformat(),
        "maintenance_expires_at": None,
        "grace_period_days": 7,
        "last_verified_at": now.isoformat(),
    }
    if overrides:
        payload.update(overrides)
    payload_bytes = json.dumps(payload).encode("utf-8")
    sig_bytes = priv.sign(payload_bytes)
    return SignedLicenseLease(
        format="json",
        payload_b64=base64.b64encode(payload_bytes).decode("ascii"),
        signature_b64=base64.b64encode(sig_bytes).decode("ascii"),
    )


class TestPythonOfflineEd25519(unittest.TestCase):
    def setUp(self) -> None:
        self.priv = Ed25519PrivateKey.generate()
        pub_raw = self.priv.public_key().public_bytes(
            encoding=serialization.Encoding.Raw,
            format=serialization.PublicFormat.Raw,
        )
        self.pub_b64 = base64.b64encode(pub_raw).decode("ascii")

    def test_verifies_valid_signed_lease(self) -> None:
        lease = make_signed_lease(self.priv)
        res = verify_ed25519_lease_offline(
            lease, self.pub_b64, current_hwid="hwid_test_device_01"
        )
        self.assertTrue(res.valid)
        self.assertFalse(res.in_grace_period)
        assert res.payload is not None
        self.assertEqual(res.payload["features"], ["pro", "batch_export"])

    def test_rejects_wrong_hwid_and_tampered_signature(self) -> None:
        lease = make_signed_lease(self.priv)
        wrong_hwid = verify_ed25519_lease_offline(
            lease, self.pub_b64, current_hwid="hwid_other"
        )
        self.assertFalse(wrong_hwid.valid)
        self.assertEqual(wrong_hwid.reason, "HWID_MISMATCH")

        tampered = SignedLicenseLease(
            format="json",
            payload_b64=lease.payload_b64,
            signature_b64=base64.b64encode(b"0" * 64).decode("ascii"),
        )
        bad_sig = verify_ed25519_lease_offline(tampered, self.pub_b64)
        self.assertFalse(bad_sig.valid)
        self.assertEqual(bad_sig.reason, "INVALID_SIGNATURE")

    def test_handles_grace_period_and_hard_expiry(self) -> None:
        now = datetime.now(timezone.utc)
        lease = make_signed_lease(
            self.priv,
            {
                "expires_at": (now - timedelta(days=2)).isoformat(),
                "grace_period_days": 7,
            },
        )
        in_grace = verify_ed25519_lease_offline(lease, self.pub_b64, now=now)
        self.assertTrue(in_grace.valid)
        self.assertTrue(in_grace.in_grace_period)

        expired = verify_ed25519_lease_offline(
            lease, self.pub_b64, now=now + timedelta(days=10)
        )
        self.assertFalse(expired.valid)
        self.assertEqual(expired.reason, "LEASE_EXPIRED")

    def test_client_fingerprint_deterministic(self) -> None:
        client = TertautClient(
            TertautConfig(
                server_url="http://localhost:3000",
                product_id="app_py_demo",
                public_key_b64=self.pub_b64,
            )
        )
        fp1 = client.fingerprint_current_device()
        fp2 = client.fingerprint_current_device()
        self.assertTrue(fp1.startswith("hwid_"))
        self.assertEqual(fp1, fp2)


if __name__ == "__main__":
    unittest.main()
