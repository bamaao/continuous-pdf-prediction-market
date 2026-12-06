//! PAC-CPM-001 checks that run through the read path.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use journal::Journal;
use math::Q64;
use readpath::store::{MarketProj, MemoryStore, PositionRow};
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
    MarketProj {
        market: market.into(),
        family: 1,
        status: 1,
        n,
        beta: Q64::from_int(100).raw(),
        p0: vec![Q64::from_int(1).raw(); n as usize],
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
        close_ts: 1_900_000_000,
        risk_lock_ts: 1_800_000_000,
        report_window_secs: 86_400,
        report_open_ts: 1_900_000_000,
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
    lang: Option<&str>,
) -> (StatusCode, serde_json::Value) {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(country) = country {
        req = req.header("x-country", country);
    }
    if let Some(lang) = lang {
        req = req.header("accept-language", lang);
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

fn app_body(family: u8, title: &str) -> serde_json::Value {
    serde_json::json!({
        "applicant": WALLET,
        "family": family,
        "title": title,
        "event": "Premier League",
        "description": "English identity",
        "topic": "topic-pac",
        "tag": "tag-pac",
        "tags": ["sport"],
        "compose": {"family": family, "n": 256}
    })
}

fn create_body(n: Option<u16>, close_ts: i64) -> serde_json::Value {
    let mut v = serde_json::json!({
        "op": "create_gaussian",
        "owner": WALLET,
        "family": 1,
        "topic": "topic-pac",
        "tag": "tag-pac",
        "close_ts": close_ts,
        "report_open_ts": close_ts
    });
    if let Some(n) = n {
        v["n"] = serde_json::json!(n);
    }
    v
}

#[tokio::test]
async fn pac_fr_001_there_is_no_registration_route() {
    let app = router(Arc::new(MemoryStore::new()));
    for path in ["/v1/register", "/v1/signup", "/v1/login"] {
        let (st, _) = call(app.clone(), "POST", path, Some(serde_json::json!({"name": "a"})), None, None).await;
        assert_eq!(st, StatusCode::NOT_FOUND, "{path}");
    }
}

#[tokio::test]
async fn pac_g_001_and_fr_004_review_opens_trading_and_the_auction_together() {
    let _guard = env_lock();
    std::env::remove_var("ALLOW_UNREVIEWED_CREATE");
    std::env::set_var("REVIEWER_PUBKEYS", REVIEWER);
    std::env::set_var("PLATFORM_PUBKEY", WALLET);
    let store = Arc::new(MemoryStore::new());
    let app = router(store);
    let (st, created) = call(app.clone(), "POST", "/v1/listings/applications", Some(app_body(1, "Open Together")), None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert!(created.get("comment").is_none());
    let id = created["id"].as_i64().unwrap();
    let (denied, _) = call(app.clone(), "POST", "/v1/compose", Some(create_body(Some(256), 1_900_000_000)), None, None).await;
    assert_eq!(denied, StatusCode::FORBIDDEN);
    let (st, _) = call(
        app.clone(),
        "POST",
        "/v1/review",
        Some(serde_json::json!({"id": id, "reviewer": REVIEWER, "action": "approve"})),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st, markets) = call(app.clone(), "GET", "/v1/markets", None, None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert!(markets["items"].as_array().unwrap().is_empty());
    let (st, built) = call(app, "POST", "/v1/compose", Some(create_body(None, 1_900_000_000)), None, None).await;
    assert_eq!(st, StatusCode::OK, "{built}");
    let ixs = built["ixs"].as_array().expect("create carries the auction");
    assert_eq!(ixs.len(), 2);
    assert_ne!(ixs[0]["program_id"], ixs[1]["program_id"]);
    std::env::remove_var("REVIEWER_PUBKEYS");
    std::env::remove_var("PLATFORM_PUBKEY");
}

#[tokio::test]
async fn pac_fr_005_expired_and_unofficial_boards_stay_closed() {
    let _guard = env_lock();
    std::env::remove_var("ALLOW_UNREVIEWED_CREATE");
    std::env::set_var("REVIEWER_PUBKEYS", REVIEWER);
    std::env::set_var("PLATFORM_PUBKEY", WALLET);
    let store = Arc::new(MemoryStore::new());
    let app = router(store.clone());
    let (st, created) = call(app.clone(), "POST", "/v1/listings/applications", Some(app_body(1, "Clock Card")), None, None).await;
    assert_eq!(st, StatusCode::OK);
    let id = created["id"].as_i64().unwrap();
    let (st, _) = call(
        app.clone(),
        "POST",
        "/v1/review",
        Some(serde_json::json!({"id": id, "reviewer": REVIEWER, "action": "approve"})),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (expired, _) = call(app.clone(), "POST", "/v1/compose", Some(create_body(Some(32), 1)), None, None).await;
    assert_eq!(expired, StatusCode::BAD_REQUEST);
    let (live, built) = call(app.clone(), "POST", "/v1/compose", Some(create_body(Some(32), 1_900_000_000)), None, None).await;
    assert_eq!(live, StatusCode::OK, "{built}");
    let (review_withdraw, _) = call(
        app.clone(),
        "POST",
        "/v1/review",
        Some(serde_json::json!({"id": id, "reviewer": REVIEWER, "action": "withdraw", "reason": "no"})),
        None,
        None,
    )
    .await;
    assert_ne!(review_withdraw, StatusCode::OK);
    let mut foreign = proj("MktForeign11111111111111111111111111111");
    foreign.platform = REVIEWER.into();
    let mut official = proj("MktOfficial1111111111111111111111111111");
    official.platform = WALLET.into();
    store.upsert(foreign);
    store.upsert(official);
    let (st, markets) = call(app.clone(), "GET", "/v1/markets", None, None, None).await;
    assert_eq!(st, StatusCode::OK, "{markets}");
    let items = markets["items"].as_array().unwrap();
    assert!(items.iter().all(|m| m["market"] != "MktForeign11111111111111111111111111111"));
    assert!(items.iter().any(|m| m["market"] == "MktOfficial1111111111111111111111111111"));
    let (withdraw, _) = call(app, "POST", "/v1/ops/withdraw", Some(serde_json::json!({"amount": 1})), None, None).await;
    assert_ne!(withdraw, StatusCode::OK);
    std::env::remove_var("REVIEWER_PUBKEYS");
    std::env::remove_var("PLATFORM_PUBKEY");
}

#[tokio::test]
async fn pac_fr_006_same_english_key_collides_across_case_and_translation() {
    let store = Arc::new(MemoryStore::new());
    let app = router(store);
    let (st, _) = call(app.clone(), "POST", "/v1/listings/applications", Some(app_body(0, "Team A vs Team B")), None, None).await;
    assert_eq!(st, StatusCode::OK);
    let (again, _) = call(app.clone(), "POST", "/v1/listings/applications", Some(app_body(0, "team a vs team b")), None, None).await;
    assert_eq!(again, StatusCode::CONFLICT);
    let mut third = app_body(0, "Team A vs Team B");
    third["i18n"] = serde_json::json!({"zh-Hans": {"title": "甲对乙", "event": "联赛", "description": "翻译"}});
    let (translated, _) = call(app.clone(), "POST", "/v1/listings/applications", Some(third), None, None).await;
    assert_eq!(translated, StatusCode::CONFLICT);
    let (other_family, _) = call(app, "POST", "/v1/listings/applications", Some(app_body(1, "Team A vs Team B")), None, None).await;
    assert_eq!(other_family, StatusCode::OK);
}

#[tokio::test]
async fn pac_fr_010_and_fr_014_coverage_warns_and_does_not_reprice() {
    let market = "MktCov1111111111111111111111111111111111";
    let store = Arc::new(MemoryStore::new());
    let mut low = proj(market);
    low.c_r = 0;
    low.exposure = vec![Q64::from_int(1_000).raw(); 8];
    store.upsert(low);
    let app = router(store.clone());
    let (st, ticket) = call(app.clone(), "GET", &format!("/v1/markets/{market}/preview?mask=01&shares=1"), None, None, None).await;
    assert_eq!(st, StatusCode::OK, "{ticket}");
    assert!(ticket.get("c_s_usdc").is_some() || ticket.get("c_s_raw").is_some());
    let warned = ticket["rho_hat_bps"].as_u64().or(ticket["coverage_bps"].as_u64()).unwrap();
    assert_ne!(warned, 10_000);
    let other = "MktCov2111111111111111111111111111111111";
    let mut high = proj(other);
    high.c_r = 1_000_000;
    high.exposure = vec![Q64::from_int(1_000).raw(); 8];
    store.upsert(high);
    let (st, other_ticket) = call(app, "GET", &format!("/v1/markets/{other}/preview?mask=01&shares=1"), None, None, None).await;
    assert_eq!(st, StatusCode::OK, "{other_ticket}");
    assert_eq!(ticket["p_s_raw"], other_ticket["p_s_raw"]);
}

#[tokio::test]
async fn pac_fr_025_region_blocks_trade_quote_and_comment() {
    let _guard = env_lock();
    std::env::remove_var("GEOIP_FAIL_CLOSED");
    let market = "MktGeo1111111111111111111111111111111111";
    let store = Arc::new(MemoryStore::new());
    store.upsert(proj(market));
    let app = router(store);
    let (st, _) = call(
        app.clone(),
        "POST",
        "/v1/listings",
        Some(serde_json::json!({
            "market": market,
            "title": "Geo Card",
            "event": "event",
            "description": "card",
            "tags": ["sport"],
            "blocked_regions": ["CN"]
        })),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "listing");
    let buy = serde_json::json!({
        "op": "buy_set",
        "owner": WALLET,
        "market": market,
        "mask": "01",
        "shares": 1,
        "nonce": 1
    });
    let quote = serde_json::json!({
        "op": "risk_quote",
        "owner": WALLET,
        "market": market,
        "capacity": 10,
        "premium": 1
    });
    let (blocked, _) = call(app.clone(), "GET", &format!("/v1/markets/{market}/quote?mask=01&shares=1"), None, Some("CN"), None).await;
    assert_eq!(blocked, StatusCode::FORBIDDEN);
    let (outside, _) = call(app.clone(), "GET", &format!("/v1/markets/{market}/quote?mask=01&shares=1"), None, Some("US"), None).await;
    assert_ne!(outside, StatusCode::FORBIDDEN);
    let (open, _) = call(app.clone(), "GET", &format!("/v1/markets/{market}/preview?mask=01&shares=1"), None, None, None).await;
    assert_ne!(open, StatusCode::FORBIDDEN);
    let (blocked_buy, _) = call(app.clone(), "POST", "/v1/compose", Some(buy.clone()), Some("CN"), None).await;
    assert_eq!(blocked_buy, StatusCode::FORBIDDEN);
    let (blocked_quote, _) = call(app.clone(), "POST", "/v1/compose", Some(quote), Some("CN"), None).await;
    assert_eq!(blocked_quote, StatusCode::FORBIDDEN);
    let (blocked_note, _) = call(
        app.clone(),
        "POST",
        &format!("/v1/markets/{market}/comments"),
        Some(serde_json::json!({"author": WALLET, "body": "hidden"})),
        Some("CN"),
        None,
    )
    .await;
    assert_eq!(blocked_note, StatusCode::FORBIDDEN);
    std::env::set_var("GEOIP_FAIL_CLOSED", "1");
    let (unknown, _) = call(app.clone(), "GET", &format!("/v1/markets/{market}/quote?mask=01"), None, None, None).await;
    assert_eq!(unknown, StatusCode::FORBIDDEN);
    std::env::remove_var("GEOIP_FAIL_CLOSED");
    let open_market = "MktGeoOpen111111111111111111111111111111";
    let store2 = Arc::new(MemoryStore::new());
    store2.upsert(proj(open_market));
    let app2 = router(store2);
    let (st, _) = call(
        app2.clone(),
        "POST",
        "/v1/listings",
        Some(serde_json::json!({
            "market": open_market,
            "title": "Open Geo",
            "event": "event",
            "description": "card",
            "tags": ["sport"]
        })),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = call(app2, "GET", &format!("/v1/markets/{open_market}/quote?mask=01&shares=1"), None, Some("CN"), None).await;
    assert_ne!(st, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn pac_fr_026_and_fr_027_comments_and_names_are_not_the_position() {
    let market = "MktNote111111111111111111111111111111111";
    let store = Arc::new(MemoryStore::new());
    store.upsert(proj(market));
    store.replace_positions(vec![PositionRow {
        position: "pos".into(),
        owner: WALLET.into(),
        market: market.into(),
        set_hash: "ab".repeat(32),
        q_raw: Q64::ONE.raw(),
        shares: 4,
        cost_paid: 9,
        claimed: false,
        paid_usdc: 0,
    }]);
    let app = router(store.clone());
    let (st, _) = call(
        app.clone(),
        "POST",
        "/v1/listings",
        Some(serde_json::json!({
            "market": market,
            "title": "Named Market",
            "event": "event",
            "description": "card",
            "tags": ["sport"]
        })),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st, note) = call(
        app.clone(),
        "POST",
        &format!("/v1/markets/{market}/comments"),
        Some(serde_json::json!({"author": WALLET, "body": "a public note"})),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(note["author"], WALLET);
    assert!(note.get("fee_bps").is_none());
    let (st, pos) = call(app.clone(), "GET", &format!("/v1/owners/{WALLET}/positions"), None, None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(pos["items"][0]["cost_paid"], 9);
    let (st, pos_again) = call(app.clone(), "GET", &format!("/v1/owners/{WALLET}/positions"), None, None, None).await;
    assert_eq!(pos_again["items"][0]["cost_paid"], pos["items"][0]["cost_paid"]);
    let (st, info) = call(app.clone(), "GET", &format!("/v1/markets/{market}/info"), None, None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(info["title_en"], "Named Market");
    let (missing, _) = call(app, "GET", "/v1/markets/not-a-market/comments", None, None, None).await;
    assert_eq!(missing, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn pac_fr_028_and_nfr_004_and_nfr_010_a_receipt_replays_with_its_owner() {
    let n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!("cpm-pac-j-{n}"));
    let j = Journal::open(base.join("replica"), base.join("object")).unwrap();
    j.append("MktPac", WALLET, 1, "sig-receipt").unwrap();
    let (rows, _) = j.replay("MktPac").unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].owner, WALLET);
    assert_eq!(rows[0].nonce, 1);
    assert!(rows.iter().all(|r| r.nonce != 99));
    let (empty, _) = j.replay("MktMissing").unwrap();
    assert!(empty.is_empty());
}

#[tokio::test]
async fn pac_fr_029_ops_is_read_only_and_names_the_taps() {
    let market = "MktOps1111111111111111111111111111111111";
    let store = Arc::new(MemoryStore::new());
    store.upsert(proj(market));
    store.set_pool(15);
    store.set_cover(6);
    store.patch_tap(market, 10, 4);
    let app = router(store);
    let (st, _) = call(
        app.clone(),
        "POST",
        "/v1/listings",
        Some(serde_json::json!({
            "market": market,
            "title": "Ops Card",
            "event": "event",
            "description": "card",
            "tags": ["sport"]
        })),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st, ops) = call(app.clone(), "GET", "/v1/ops/status", None, None, None).await;
    assert_eq!(st, StatusCode::OK, "{ops}");
    assert!(ops.get("index_lag_slots").is_some());
    assert!(ops.get("boards_with_coverage").is_some());
    assert_eq!(ops["vault_mint"], "Circle SPL USDC");
    assert_eq!(ops["c_p_pool"], 15);
    assert_eq!(ops["cover_pool"], 6);
    assert_eq!(ops["cover_open"], true);
    assert!(ops.get("cover_window_secs").is_some());
    assert!(ops.get("keeper_ok").is_some());
    assert_eq!(ops["withdraw_disabled"], true);
    assert_eq!(ops["read_only"], true);
    let taps = ops["taps"].as_array().unwrap();
    assert!(taps.iter().any(|t| t["name"] == "Ops Card" && t["cap"] == 10));
    let (withdraw, _) = call(app, "POST", "/v1/ops/withdraw", Some(serde_json::json!({"amount": 5})), None, None).await;
    assert_ne!(withdraw, StatusCode::OK);
}

#[tokio::test]
async fn pac_fr_030_translation_does_not_replace_english() {
    let _guard = env_lock();
    std::env::remove_var("ALLOW_UNREVIEWED_CREATE");
    std::env::set_var("REVIEWER_PUBKEYS", REVIEWER);
    let market = WALLET;
    let store = Arc::new(MemoryStore::new());
    store.upsert(proj(market));
    let app = router(store);
    let (st, created) = call(app.clone(), "POST", "/v1/listings/applications", Some(app_body(1, "Canonical English")), None, None).await;
    assert_eq!(st, StatusCode::OK);
    let id = created["id"].as_i64().unwrap();
    let (st, _) = call(
        app.clone(),
        "POST",
        "/v1/review",
        Some(serde_json::json!({"id": id, "reviewer": REVIEWER, "action": "approve"})),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = call(
        app.clone(),
        "POST",
        "/v1/review",
        Some(serde_json::json!({"id": id, "reviewer": REVIEWER, "action": "opened", "market": market})),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let listing = serde_json::json!({
        "market": market,
        "title": "Canonical English",
        "event": "Premier League",
        "description": "English identity",
        "tags": ["sport"],
        "topic": "topic-pac",
        "tag": "tag-pac"
    });
    let (st, _) = call(app.clone(), "POST", "/v1/listings", Some(listing.clone()), None, None).await;
    assert_eq!(st, StatusCode::OK);
    let mut changed = listing.clone();
    changed["title"] = serde_json::json!("Changed English");
    let (st, _) = call(app.clone(), "POST", "/v1/listings", Some(changed), None, None).await;
    assert_eq!(st, StatusCode::CONFLICT);
    let mut translated = listing;
    translated["i18n"] = serde_json::json!({"zh-Hans": {"title": "规范中文", "event": "联赛", "description": "翻译"}});
    let (st, _) = call(app.clone(), "POST", "/v1/listings", Some(translated), None, None).await;
    assert_eq!(st, StatusCode::OK);
    let (st, info) = call(app, "GET", &format!("/v1/markets/{market}/info"), None, None, Some("zh-Hans")).await;
    assert_eq!(st, StatusCode::OK, "{info}");
    assert_eq!(info["title_en"], "Canonical English");
    assert_eq!(info["is_translation"], true);
    std::env::remove_var("REVIEWER_PUBKEYS");
}

#[tokio::test]
async fn pac_nfr_003_default_grid_is_256_and_below_32_is_rejected() {
    let _guard = env_lock();
    std::env::remove_var("ALLOW_UNREVIEWED_CREATE");
    std::env::set_var("REVIEWER_PUBKEYS", REVIEWER);
    std::env::set_var("PLATFORM_PUBKEY", WALLET);
    let app = router(Arc::new(MemoryStore::new()));
    let (st, created) = call(app.clone(), "POST", "/v1/listings/applications", Some(app_body(1, "Grid Card")), None, None).await;
    assert_eq!(st, StatusCode::OK);
    let id = created["id"].as_i64().unwrap();
    let (st, _) = call(
        app.clone(),
        "POST",
        "/v1/review",
        Some(serde_json::json!({"id": id, "reviewer": REVIEWER, "action": "approve"})),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st, omitted) = call(app.clone(), "POST", "/v1/compose", Some(create_body(None, 1_900_000_000)), None, None).await;
    assert_eq!(st, StatusCode::OK, "{omitted}");
    let (st, explicit) = call(app.clone(), "POST", "/v1/compose", Some(create_body(Some(256), 1_900_000_000)), None, None).await;
    assert_eq!(st, StatusCode::OK, "{explicit}");
    assert_eq!(omitted["data_b64"], explicit["data_b64"]);
    let (small, _) = call(app.clone(), "POST", "/v1/compose", Some(create_body(Some(16), 1_900_000_000)), None, None).await;
    assert_eq!(small, StatusCode::BAD_REQUEST);
    for n in [512u16, 1024] {
        let (st, wide) = call(app.clone(), "POST", "/v1/compose", Some(create_body(Some(n), 1_900_000_000)), None, None).await;
        assert_eq!(st, StatusCode::OK, "{n} {wide}");
        assert_ne!(wide["data_b64"], omitted["data_b64"]);
    }
    std::env::remove_var("REVIEWER_PUBKEYS");
    std::env::remove_var("PLATFORM_PUBKEY");
}

#[tokio::test]
async fn pac_nfr_009_and_nfr_011_and_nfr_012_no_feed_no_store_no_a11y_gate() {
    let market = "MktFeed111111111111111111111111111111111";
    let store = Arc::new(MemoryStore::new());
    store.upsert(proj(market));
    let app = router(store);
    let (st, _) = call(
        app.clone(),
        "POST",
        "/v1/listings",
        Some(serde_json::json!({
            "market": market,
            "title": "Feed Card",
            "event": "event",
            "description": "card",
            "tags": ["sport"]
        })),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    for path in ["/v1/feeds/outcome", "/v1/oracle", "/v1/billing", "/v1/app-store"] {
        let (st, _) = call(app.clone(), "POST", path, Some(serde_json::json!({"x": 1})), None, None).await;
        assert_eq!(st, StatusCode::NOT_FOUND, "{path}");
    }
    let (st, info) = call(app, "GET", &format!("/v1/markets/{market}/info"), None, None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(info["title_en"], "Feed Card");
    assert!(info.get("wcag").is_none());
}
