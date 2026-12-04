//! Phase 7 execution of the Market API cases whose steps are HTTP calls.
//! Each test names the TEST-CPM-001 case it runs.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use math::Q64;
use readpath::store::{MarketProj, MemoryStore};
use readpath::router;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

static ENV: Mutex<()> = Mutex::new(());

fn env_lock() -> std::sync::MutexGuard<'static, ()> {
    ENV.lock().unwrap_or_else(|p| p.into_inner())
}

const WALLET: &str = "So11111111111111111111111111111111111111112";
const REVIEWER: &str = "9xQeWvG816bUx9EPjHmaT23yvVM2ZWbrrpZb9PusVFin";

fn proj(market: &str) -> MarketProj {
    let n = 8u16;
    let p0 = vec![Q64::from_int(1).raw(); n as usize];
    MarketProj {
        market: market.into(),
        family: 1,
        status: 1,
        n,
        beta: Q64::from_int(100).raw(),
        p0,
        theta: vec![0; n as usize],
        exposure: vec![0; n as usize],
        trading_revenue: 0,
        premium_payable: 0,
        c_m: 0,
        c_r: 0,
        fee_bps: 0,
        fee_timing: 0,
        slot: 1,
        traders: 0,
        tickets: 0,
        stake_usdc: 0,
        board_phase: 0,
        rho_raw: 0,
        settle_cell: 0,
        liability: 0,
        c_p_board: 0,
        c_p_alloc: 0,
        close_ts: 0,
        risk_lock_ts: 0,
        report_window_secs: 0,
        report_open_ts: 0,
        extra_a: 0,
        extra_b: 0,
        extra_u2: 0,
        delegated: false,
        platform: String::new(),
        creator: String::new(),
    }
}

async fn call(
    app: axum::Router,
    method: &str,
    uri: &str,
    body: Option<serde_json::Value>,
    country: Option<&str>,
) -> (StatusCode, serde_json::Value) {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(c) = country {
        req = req.header("x-country", c);
    }
    let req = if let Some(body) = body {
        req.header("content-type", "application/json")
            .body(Body::from(serde_json::to_vec(&body).unwrap()))
            .unwrap()
    } else {
        req.body(Body::empty()).unwrap()
    };
    let res = app.oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let v = if bytes.is_empty() {
        serde_json::Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null)
    };
    (status, v)
}

fn app_body(title: &str, event: &str) -> serde_json::Value {
    serde_json::json!({
        "applicant": WALLET,
        "family": 1,
        "title": title,
        "event": event,
        "description": "English identity",
        "topic": "topic-g7",
        "tag": "tag-g7",
        "tags": ["sport"]
    })
}

#[tokio::test]
async fn g7_tc_cat_fr_001_pending_application_creates_no_market() {
    let store = Arc::new(MemoryStore::new());
    let app = router(store.clone());
    let (st, v) = call(
        app.clone(),
        "POST",
        "/v1/listings/applications",
        Some(app_body("Team A vs Team B", "2026-12-05")),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["status_name"], "pending_review");
    assert_eq!(v["market"], "");
    assert!(store.list().is_empty());
    let (st, markets) = call(app, "GET", "/v1/markets", None, None).await;
    assert_eq!(st, StatusCode::OK);
    let items = markets["items"].as_array().map(|a| a.len()).unwrap_or(0);
    assert_eq!(items, 0);
}

#[tokio::test]
async fn g7_tc_cat_fr_003_duplicate_submit_does_not_add_a_second_pending_row() {
    let store = Arc::new(MemoryStore::new());
    let app = router(store.clone());
    let body = app_body("Same Title", "same-event");
    let (st, first) = call(
        app.clone(),
        "POST",
        "/v1/listings/applications",
        Some(body.clone()),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st, second) = call(app, "POST", "/v1/listings/applications", Some(body), None).await;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(second["status_name"], "duplicate");
    let pending = store.applications().into_iter().filter(|a| a.status == 0).count();
    assert_eq!(pending, 1, "first id {}", first["id"]);
}

#[tokio::test]
async fn g7_tc_cat_fr_002_and_if_002_approve_writes_a_log_and_no_market() {
    let _guard = env_lock();
    std::env::set_var("REVIEWER_PUBKEYS", REVIEWER);
    let store = Arc::new(MemoryStore::new());
    let app = router(store.clone());
    let (st, created) = call(
        app.clone(),
        "POST",
        "/v1/listings/applications",
        Some(app_body("Approve Me", "event-approve")),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let id = created["id"].as_i64().unwrap();
    let (st, reviewed) = call(
        app,
        "POST",
        "/v1/review",
        Some(serde_json::json!({"id": id, "reviewer": REVIEWER, "action": "approve"})),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(reviewed["status_name"], "approved");
    assert_eq!(reviewed["market"], "");
    let logs = reviewed["logs"].as_array().unwrap();
    assert!(logs.iter().any(|l| l["action"] == "approve"));
    assert!(store.list().is_empty());
    std::env::remove_var("REVIEWER_PUBKEYS");
}

#[tokio::test]
async fn g7_tc_cat_nfr_001_staging_review_without_allowlist_is_refused() {
    let _guard = env_lock();
    std::env::set_var("CPM_ENV", "staging");
    std::env::remove_var("REVIEWER_PUBKEYS");
    let store = Arc::new(MemoryStore::new());
    let app = router(store);
    let (st, _) = call(
        app,
        "POST",
        "/v1/review",
        Some(serde_json::json!({"id": 1, "reviewer": WALLET, "action": "approve"})),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    std::env::remove_var("CPM_ENV");
}

#[tokio::test]
async fn g7_tc_cat_fr_006_comments_have_no_balance() {
    let market = "MktComment111111111111111111111111111111111";
    let store = Arc::new(MemoryStore::new());
    store.upsert(proj(market));
    let app = router(store);
    for text in ["first", "second"] {
        let (st, row) = call(
            app.clone(),
            "POST",
            &format!("/v1/markets/{market}/comments"),
            Some(serde_json::json!({"author": WALLET, "body": text})),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let obj = row.as_object().unwrap();
        assert!(obj.get("balance").is_none());
        assert!(obj.get("available").is_none());
    }
    let (st, list) = call(
        app,
        "GET",
        &format!("/v1/markets/{market}/comments"),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(list["items"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn g7_tc_cat_fr_005_region_hide_follows_the_block_list_and_fail_closed() {
    let _guard = env_lock();
    std::env::remove_var("GEOIP_FAIL_CLOSED");
    let market = "MktGeo111111111111111111111111111111111111";
    let store = Arc::new(MemoryStore::new());
    store.upsert(proj(market));
    let app = router(store.clone());
    let (st, _) = call(
        app.clone(),
        "POST",
        "/v1/listings",
        Some(serde_json::json!({
            "market": market,
            "title": "Geo card",
            "event": "geo-event",
            "description": "geo description",
            "tags": ["sport"],
            "blocked_regions": ["CN"]
        })),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "listing write");
    let (blocked, _) = call(
        app.clone(),
        "GET",
        &format!("/v1/markets/{market}/info"),
        None,
        Some("CN"),
    )
    .await;
    assert_eq!(blocked, StatusCode::FORBIDDEN);
    let (open, _) = call(
        app.clone(),
        "GET",
        &format!("/v1/markets/{market}/info"),
        None,
        Some("US"),
    )
    .await;
    assert_eq!(open, StatusCode::OK);
    let (unknown_open, _) = call(
        app.clone(),
        "GET",
        &format!("/v1/markets/{market}/info"),
        None,
        None,
    )
    .await;
    assert_eq!(unknown_open, StatusCode::OK);
    let open_market = "MktGeoOpen11111111111111111111111111111111";
    store.upsert(proj(open_market));
    let (st, _) = call(
        app.clone(),
        "POST",
        "/v1/listings",
        Some(serde_json::json!({
            "market": open_market,
            "title": "Open card",
            "event": "open-event",
            "description": "open description",
            "tags": ["sport"],
            "blocked_regions": []
        })),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (empty_list, _) = call(
        app.clone(),
        "GET",
        &format!("/v1/markets/{open_market}/info"),
        None,
        Some("CN"),
    )
    .await;
    assert_eq!(empty_list, StatusCode::OK);
    std::env::set_var("GEOIP_FAIL_CLOSED", "1");
    let (unknown_closed, _) = call(
        app,
        "GET",
        &format!("/v1/markets/{market}/info"),
        None,
        None,
    )
    .await;
    assert_eq!(unknown_closed, StatusCode::FORBIDDEN);
    std::env::remove_var("GEOIP_FAIL_CLOSED");
}

#[tokio::test]
async fn g7_tc_cat_fr_007_locked_english_is_not_replaced() {
    let _guard = env_lock();
    std::env::set_var("REVIEWER_PUBKEYS", REVIEWER);
    let market = WALLET;
    let store = Arc::new(MemoryStore::new());
    let app = router(store);
    let (st, created) = call(
        app.clone(),
        "POST",
        "/v1/listings/applications",
        Some(app_body("Canonical English", "event-en")),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let id = created["id"].as_i64().unwrap();
    let (st, _) = call(
        app.clone(),
        "POST",
        "/v1/review",
        Some(serde_json::json!({"id": id, "reviewer": REVIEWER, "action": "approve"})),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = call(
        app.clone(),
        "POST",
        "/v1/review",
        Some(serde_json::json!({
            "id": id,
            "reviewer": REVIEWER,
            "action": "opened",
            "market": market
        })),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = call(
        app.clone(),
        "POST",
        "/v1/listings",
        Some(serde_json::json!({
            "market": market,
            "title": "Canonical English",
            "event": "event-en",
            "description": "English identity",
            "tags": ["sport"]
        })),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = call(
        app.clone(),
        "POST",
        "/v1/listings",
        Some(serde_json::json!({
            "market": market,
            "title": "Changed English",
            "event": "event-en",
            "description": "English identity",
            "tags": ["sport"]
        })),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT);
    let (st, card) = call(
        app,
        "GET",
        &format!("/v1/listings/{market}"),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(card["title_en"], "Canonical English");
    std::env::remove_var("REVIEWER_PUBKEYS");
}

#[tokio::test]
async fn g7_tc_read_fr_003_ops_has_no_withdraw_action() {
    let _guard = env_lock();
    let missing = std::env::temp_dir().join(format!(
        "cpm-hb-missing-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::env::set_var("KEEPER_HEARTBEAT_PATH", &missing);
    let app = router(Arc::new(MemoryStore::new()));
    let (st, v) = call(app, "GET", "/v1/ops/status", None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["read_only"], true);
    assert_eq!(v["withdraw_disabled"], true);
    assert_eq!(v["keeper_ok"], false);
    assert!(v.get("index_lag_slots").is_some());
    assert!(v.get("keeper_heartbeat_slot").is_some());
    let obj = v.as_object().unwrap();
    assert!(obj.get("action").is_none());
    assert!(obj.get("close").is_none());
    assert!(obj.get("checkpoint").is_none());
    assert!(obj.get("withdraw").is_none());
    std::env::remove_var("KEEPER_HEARTBEAT_PATH");
}
