from tertaut.client import is_entitlement_active


def test_is_entitlement_active() -> None:
    info = {
        "entitlements": [
            {"key": "pro_features", "status": "ACTIVE"},
            {"key": "beta_ai", "status": "GRACE_PERIOD"},
            {"key": "old_addon", "status": "REVOKED"},
        ]
    }
    assert is_entitlement_active(info, "PRO_FEATURES") is True
    assert is_entitlement_active(info, "beta_ai") is True
    assert is_entitlement_active(info, "old_addon") is False
    assert is_entitlement_active(info, "missing") is False
