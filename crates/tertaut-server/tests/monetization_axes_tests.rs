use sqlx::postgres::PgPoolOptions;
use tertaut_server::{
    config::Config,
    services::{
        billing_connectors::compute_mor_fee_breakdown,
        tier_guard::{PlanTier, check_distribution_bandwidth},
    },
};
use uuid::Uuid;

#[test]
fn starter_tier_and_3_axis_limits() {
    assert_eq!(
        PlanTier::from_str_or_default(Some("starter")),
        PlanTier::Starter
    );
    assert_eq!(PlanTier::Starter.max_active_activations(), Some(1_000));
    assert_eq!(PlanTier::Starter.max_active_customers(), Some(1_000));
    assert_eq!(PlanTier::Starter.max_products(), Some(3));
    assert_eq!(PlanTier::Starter.included_distribution_gb(), 5);
    assert_eq!(PlanTier::Starter.mor_platform_fee_bps(), 150);
    assert!(PlanTier::Free.allows_floating());
    assert!(PlanTier::Starter.allows_floating());
    assert!(PlanTier::Free.allows_airgap());

    assert_eq!(PlanTier::Free.included_distribution_gb(), 1);
    assert_eq!(PlanTier::Free.mor_platform_fee_bps(), 300);
    assert_eq!(PlanTier::IndiePro.included_distribution_gb(), 10);
    assert_eq!(PlanTier::IndiePro.mor_platform_fee_bps(), 0);
    assert_eq!(PlanTier::Scale.included_distribution_gb(), 50);
    assert_eq!(PlanTier::Enterprise.included_distribution_gb(), 250);
}

#[test]
fn mor_fee_breakdown_splits_psp_and_platform_margin() {
    // 100,000 IDR on Free (3% = 3,000) + PSP (1.5% = 1,500 -> floor 5,000)
    let (psp_free, plat_free, tot_free) =
        compute_mor_fee_breakdown(100_000, "IDR", PlanTier::Free.mor_platform_fee_bps());
    assert_eq!(psp_free, 5_000);
    assert_eq!(plat_free, 3_000);
    assert_eq!(tot_free, 8_000);

    // 100,000 IDR on Starter (1.5% = 1,500)
    let (psp_starter, plat_starter, tot_starter) =
        compute_mor_fee_breakdown(100_000, "IDR", PlanTier::Starter.mor_platform_fee_bps());
    assert_eq!(psp_starter, 5_000);
    assert_eq!(plat_starter, 1_500);
    assert_eq!(tot_starter, 6_500);

    // 100,000 IDR on IndiePro (0% platform fee)
    let (psp_pro, plat_pro, tot_pro) =
        compute_mor_fee_breakdown(100_000, "IDR", PlanTier::IndiePro.mor_platform_fee_bps());
    assert_eq!(psp_pro, 5_000);
    assert_eq!(plat_pro, 0);
    assert_eq!(tot_pro, 5_000);
}

#[tokio::test]
async fn distribution_bandwidth_hard_blocks_free_and_soft_limits_paid() {
    let cfg = Config::from_env();
    let Ok(db) = PgPoolOptions::new()
        .max_connections(3)
        .connect(&cfg.database_url)
        .await
    else {
        eprintln!("Skipping Postgres bandwidth test: DATABASE_URL unreachable");
        return;
    };
    sqlx::migrate!("./migrations").run(&db).await.unwrap();

    let builder_id = Uuid::new_v4();
    let month_key = chrono::Utc::now().format("%Y-%m").to_string();
    let two_gb: i64 = 2 * 1_073_741_824;

    sqlx::query(
        "INSERT INTO distribution_usage_monthly (builder_id, month_key, bytes_transferred) VALUES ($1, $2, $3)",
    )
    .bind(builder_id)
    .bind(&month_key)
    .bind(two_gb)
    .execute(&db)
    .await
    .unwrap();

    // Free (1 GB limit) at 2 GB used -> hard-blocked
    let free_res = check_distribution_bandwidth(&db, builder_id, 0).await;
    assert!(
        free_res.is_err(),
        "expected Free tier to be hard-blocked over 1 GB"
    );

    // Upgrade to Starter (5 GB limit) -> allowed and not over_limit
    sqlx::query(
        "INSERT INTO vendor_subscriptions (user_id, plan_tier, status) VALUES ($1, 'starter', 'active')",
    )
    .bind(builder_id.to_string())
    .execute(&db)
    .await
    .unwrap();

    let (used, limit, over) = check_distribution_bandwidth(&db, builder_id, 0)
        .await
        .expect("Starter should allow 2 GB");
    assert_eq!(used, two_gb);
    assert_eq!(limit, 5 * 1_073_741_824);
    assert!(!over);

    // Cleanup
    let _ = sqlx::query("DELETE FROM vendor_subscriptions WHERE user_id = $1")
        .bind(builder_id.to_string())
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM distribution_usage_monthly WHERE builder_id = $1")
        .bind(builder_id)
        .execute(&db)
        .await;
}
