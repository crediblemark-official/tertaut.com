use tertaut_sdk::is_entitlement_active;

#[test]
fn sdk_checks_active_and_grace_entitlements() {
    let info = serde_json::json!({
        "entitlements": [
            { "key": "pro_features", "status": "ACTIVE" },
            { "key": "beta_ai", "status": "GRACE_PERIOD" },
            { "key": "old_addon", "status": "REVOKED" }
        ]
    });
    assert!(is_entitlement_active(&info, "PRO_FEATURES"));
    assert!(is_entitlement_active(&info, "beta_ai"));
    assert!(!is_entitlement_active(&info, "old_addon"));
    assert!(!is_entitlement_active(&info, "nonexistent"));
}
