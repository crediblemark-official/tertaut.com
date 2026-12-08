use chrono::{Duration, Utc};
use tertaut_server::services::licensing::activation::compute_synced_lease_expiry;

#[test]
fn sync_subscription_caps_lease_at_max_days() {
    let now = Utc::now();
    let sub_exp = now + Duration::days(30);
    let res = compute_synced_lease_expiry(now, Some(sub_exp), "sync_subscription", 7, 3)
        .expect("expiry");
    assert_eq!(res, now + Duration::days(7));
}

#[test]
fn sync_subscription_uses_sub_plus_grace_when_shorter_than_max() {
    let now = Utc::now();
    let sub_exp = now + Duration::days(2);
    let res = compute_synced_lease_expiry(now, Some(sub_exp), "sync_subscription", 7, 3)
        .expect("expiry");
    assert_eq!(res, sub_exp + Duration::days(3));
}

#[test]
fn static_policy_preserves_original_expiry() {
    let now = Utc::now();
    let sub_exp = now + Duration::days(30);
    let res = compute_synced_lease_expiry(now, Some(sub_exp), "static", 7, 3).expect("expiry");
    assert_eq!(res, sub_exp);
}
