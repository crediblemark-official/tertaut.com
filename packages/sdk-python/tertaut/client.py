from __future__ import annotations

import base64
import hashlib
import json
import os
import platform
import urllib.error
import urllib.request
import uuid
from dataclasses import dataclass, field
from datetime import datetime, timedelta, timezone
from typing import Any

from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey


def _b64_decode(data: str) -> bytes:
    cleaned = data.strip().replace("-", "+").replace("_", "/")
    pad = "=" * ((4 - len(cleaned) % 4) % 4)
    return base64.b64decode(cleaned + pad)


def _parse_iso(ts: str) -> datetime:
    normalized = ts.replace("Z", "+00:00")
    dt = datetime.fromisoformat(normalized)
    if dt.tzinfo is None:
        return dt.replace(tzinfo=timezone.utc)
    return dt


@dataclass
class SignedLicenseLease:
    format: str
    payload_b64: str
    signature_b64: str


@dataclass
class OfflineVerifyResult:
    valid: bool
    in_grace_period: bool
    payload: dict[str, Any] | None = None
    reason: str | None = None


@dataclass
class TertautConfig:
    server_url: str
    product_id: str
    public_key_b64: str
    timeout_seconds: float = 10.0


def verify_ed25519_lease_offline(
    lease: SignedLicenseLease | dict[str, Any],
    public_key_b64: str,
    current_hwid: str | None = None,
    current_domain: str | None = None,
    now: datetime | None = None,
) -> OfflineVerifyResult:
    """Verify a SignedLicenseLease offline using a 32-byte raw Ed25519 public key."""
    if isinstance(lease, dict):
        lease = SignedLicenseLease(
            format=str(lease.get("format", "")),
            payload_b64=str(lease.get("payload_b64", "")),
            signature_b64=str(lease.get("signature_b64", "")),
        )

    if lease.format != "json":
        return OfflineVerifyResult(False, False, reason="USE_JSON_FORMAT_FOR_PYTHON_SDK")

    try:
        raw_pub = _b64_decode(public_key_b64)
        if len(raw_pub) != 32:
            return OfflineVerifyResult(False, False, reason="INVALID_PUBLIC_KEY")
        pub_key = Ed25519PublicKey.from_public_bytes(raw_pub)
        payload_bytes = _b64_decode(lease.payload_b64)
        sig_bytes = _b64_decode(lease.signature_b64)
        pub_key.verify(sig_bytes, payload_bytes)
    except (ValueError, InvalidSignature):
        return OfflineVerifyResult(False, False, reason="INVALID_SIGNATURE")

    try:
        payload: dict[str, Any] = json.loads(payload_bytes.decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError):
        return OfflineVerifyResult(False, False, reason="INVALID_PAYLOAD_JSON")

    lease_hwid = payload.get("hwid")
    if lease_hwid and current_hwid and lease_hwid != current_hwid:
        return OfflineVerifyResult(False, False, reason="HWID_MISMATCH")

    lease_domain = payload.get("domain")
    if lease_domain and current_domain and lease_domain != current_domain:
        return OfflineVerifyResult(False, False, reason="DOMAIN_MISMATCH")

    check_now = now or datetime.now(timezone.utc)
    expires_at_raw = payload.get("expires_at")
    if expires_at_raw:
        expires_at = _parse_iso(str(expires_at_raw))
        grace_days = int(payload.get("grace_period_days", 0) or 0)
        hard_deadline = expires_at + timedelta(days=grace_days)
        if check_now > hard_deadline:
            return OfflineVerifyResult(False, False, reason="LEASE_EXPIRED")
        if check_now > expires_at:
            return OfflineVerifyResult(True, True, payload=payload)

    return OfflineVerifyResult(True, False, payload=payload)


class TertautClient:
    def __init__(self, config: TertautConfig) -> None:
        self.config = config

    def fingerprint_current_device(self, machine_id_override: str | None = None) -> str:
        """Compute a deterministic cross-SDK SHA-256 device HWID bound to product_id."""
        os_family = platform.system().lower()
        if os_family == "darwin":
            os_family = "macos"

        machine_id = machine_id_override or ""
        if not machine_id:
            if os_family == "linux":
                for path in ("/etc/machine-id", "/var/lib/dbus/machine-id"):
                    if os.path.exists(path):
                        try:
                            with open(path, "r", encoding="utf-8") as fh:
                                machine_id = fh.read().strip()
                            break
                        except OSError:
                            pass
            elif os_family == "macos":
                import subprocess

                try:
                    out = subprocess.check_output(
                        ["ioreg", "-rd1", "-c", "IOPlatformExpertDevice"],
                        text=True,
                        timeout=3,
                    )
                    for line in out.splitlines():
                        if "IOPlatformUUID" in line and '"' in line:
                            parts = line.split('"')
                            if len(parts) >= 4:
                                machine_id = parts[3].strip()
                                break
                except Exception:
                    pass
            elif os_family == "windows":
                import subprocess

                try:
                    out = subprocess.check_output(
                        [
                            "reg",
                            "query",
                            r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Cryptography",
                            "/v",
                            "MachineGuid",
                        ],
                        text=True,
                        timeout=3,
                    )
                    for line in out.splitlines():
                        if "MachineGuid" in line:
                            machine_id = line.split()[-1].strip()
                            break
                except Exception:
                    pass

        raw = "|".join(
            [
                self.config.product_id.strip(),
                os_family,
                machine_id.strip(),
            ]
        )
        digest = hashlib.sha256(raw.encode("utf-8")).hexdigest()[:32]
        return f"hwid_{digest}"

    def verify_offline(
        self,
        lease: SignedLicenseLease | dict[str, Any],
        current_hwid: str | None = None,
        current_domain: str | None = None,
    ) -> OfflineVerifyResult:
        return verify_ed25519_lease_offline(
            lease=lease,
            public_key_b64=self.config.public_key_b64,
            current_hwid=current_hwid,
            current_domain=current_domain,
        )

    def activate(
        self,
        license_key: str,
        hwid_hash: str | None = None,
        device_name: str | None = None,
    ) -> dict[str, Any]:
        url = f"{self.config.server_url.rstrip('/')}/v1/licenses/activate"
        body = json.dumps(
            {
                "licenseKey": license_key,
                "hwidHash": hwid_hash or self.fingerprint_current_device(),
                "deviceName": device_name or platform.node(),
                "format": "json",
            }
        ).encode("utf-8")
        req = urllib.request.Request(
            url,
            data=body,
            headers={"Content-Type": "application/json"},
            method="POST",
        )
        try:
            with urllib.request.urlopen(req, timeout=self.config.timeout_seconds) as resp:
                return json.loads(resp.read().decode("utf-8"))
        except urllib.error.HTTPError as err:
            detail = err.read().decode("utf-8", errors="replace")
            raise RuntimeError(f"Tertaut activation failed ({err.code}): {detail}") from err

    def sync_metering(self, license_id: str, metric_key: str, delta: int) -> None:
        url = f"{self.config.server_url.rstrip('/')}/v1/metering/sync"
        body = json.dumps(
            {
                "events": [
                    {
                        "event_id": str(uuid.uuid4()),
                        "license_id": license_id,
                        "hwid": self.fingerprint_current_device(),
                        "metric_key": metric_key,
                        "delta": delta,
                        "recorded_at": datetime.now(timezone.utc).isoformat(),
                    }
                ],
                "client_timestamp": datetime.now(timezone.utc).isoformat(),
            }
        ).encode("utf-8")
        req = urllib.request.Request(
            url,
            data=body,
            headers={"Content-Type": "application/json"},
            method="POST",
        )
        with urllib.request.urlopen(req, timeout=self.config.timeout_seconds):
            return None

    def get_customer_info(self, api_key: str, email_or_id: str) -> dict[str, Any]:
        import urllib.parse

        encoded = urllib.parse.quote(email_or_id.strip(), safe="")
        url = f"{self.config.server_url.rstrip('/')}/v1/customers/{encoded}/entitlements"
        req = urllib.request.Request(
            url,
            headers={"x-tertaut-api-key": api_key.strip()},
            method="GET",
        )
        try:
            with urllib.request.urlopen(req, timeout=self.config.timeout_seconds) as resp:
                return json.loads(resp.read().decode("utf-8"))
        except urllib.error.HTTPError as err:
            detail = err.read().decode("utf-8", errors="replace")
            raise RuntimeError(f"Tertaut customer lookup failed ({err.code}): {detail}") from err

    def has_entitlement(self, api_key: str, email_or_id: str, entitlement_key: str) -> bool:
        info = self.get_customer_info(api_key, email_or_id)
        return is_entitlement_active(info, entitlement_key)


def is_entitlement_active(info: dict[str, Any], entitlement_key: str) -> bool:
    target = entitlement_key.strip().lower()
    for ent in info.get("entitlements", []) or []:
        if (
            str(ent.get("key", "")).strip().lower() == target
            and str(ent.get("status", "")).upper() in ("ACTIVE", "GRACE_PERIOD")
        ):
            return True
    return False
