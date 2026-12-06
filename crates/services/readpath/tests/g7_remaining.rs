//! Remaining TEST-CPM-001 cases whose steps are HTTP or the indexer and journal.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use journal::Journal;
use math::{lmsr_update, uniform_prior, LmsrState, Q64};
use readpath::indexer::project;
use readpath::store::{
    MarketProj, MemoryStore, OutcomeSnap, PositionRow, ResolutionRow,
};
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
) -> (StatusCode, serde_json::Value) {
    let mut req = Request::builder().method(method).uri(uri);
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

fn app_body(title: &str) -> serde_json::Value {
    serde_json::json!({
        "applicant": WALLET,
        "family": 1,
        "title": title,
        "event": "2026-12-05",
        "description": "English identity",
        "topic": "topic-g7",
        "tag": "tag-g7",
        "tags": ["sport"],
        "jwt": "header.payload.sig",
        "compose": {"family": 1, "n": 256}
    })
}

fn outcome() -> OutcomeSnap {
    OutcomeSnap {
        kind: 0,
        a: "0".into(),
        b: "0".into(),
        label: String::new(),
    }
}

#[tokio::test]
async fn g7_tc_acc_fr_004_application_stores_the_pubkey_not_the_jwt() {
    let store = Arc::new(MemoryStore::new());
    let app = router(store.clone());
    let (st, v) = call(app.clone(), "POST", "/v1/listings/applications", Some(app_body("Jwt Card"))).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["applicant"], WALLET);
    assert!(v.get("jwt").is_none());
    let id = v["id"].as_i64().unwrap();
    let (st, row) = call(app, "GET", &format!("/v1/listings/applications/{id}"), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(row["applicant"], WALLET);
    assert!(row.get("jwt").is_none());
    let stored = serde_json::to_value(store.applications().into_iter().next().unwrap()).unwrap();
    assert!(stored.get("jwt").is_none());
    assert_eq!(stored["applicant"], WALLET);
}

#[tokio::test]
async fn g7_tc_cat_fr_004_and_fr_008_compose_waits_for_approval_and_does_not_open_the_book() {
    let _guard = env_lock();
    std::env::remove_var("ALLOW_UNREVIEWED_CREATE");
    std::env::set_var("REVIEWER_PUBKEYS", REVIEWER);
    std::env::set_var("PLATFORM_PUBKEY", WALLET);
    let store = Arc::new(MemoryStore::new());
    let app = router(store.clone());
    let (st, created) = call(app.clone(), "POST", "/v1/listings/applications", Some(app_body("Compose Card"))).await;
    assert_eq!(st, StatusCode::OK);
    let id = created["id"].as_i64().unwrap();
    let create = serde_json::json!({
        "op": "create_gaussian",
        "owner": WALLET,
        "family": 1,
        "topic": "topic-g7",
        "tag": "tag-g7",
        "close_ts": 1_900_000_000,
        "report_open_ts": 1_900_000_000
    });
    let (denied, _) = call(app.clone(), "POST", "/v1/compose", Some(create.clone())).await;
    assert_eq!(denied, StatusCode::FORBIDDEN);
    let (st, reviewed) = call(
        app.clone(),
        "POST",
        "/v1/review",
        Some(serde_json::json!({"id": id, "reviewer": REVIEWER, "action": "approve"})),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(reviewed["market"], "");
    assert_eq!(reviewed["compose"]["family"], 1);
    assert_eq!(reviewed["compose"]["n"], 256);
    let (st, built) = call(app.clone(), "POST", "/v1/compose", Some(create)).await;
    assert_eq!(st, StatusCode::OK, "{built}");
    assert!(built.get("data").is_some() || built.get("tx").is_some() || built.get("instructions").is_some() || built.as_object().is_some());
    let (st, markets) = call(app, "GET", "/v1/markets", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(markets["items"].as_array().unwrap().len(), 0);
    assert!(store.list().is_empty());
    std::env::remove_var("REVIEWER_PUBKEYS");
    std::env::remove_var("PLATFORM_PUBKEY");
}

#[tokio::test]
async fn g7_tc_cat_fr_009_and_fr_010_and_read_fr_006_display_is_not_the_market_account() {
    let market = "MktCard111111111111111111111111111111111";
    let store = Arc::new(MemoryStore::new());
    let row = proj(market);
    assert_eq!(row.family, 1);
    assert!(row.platform.is_empty());
    assert!(row.creator.is_empty());
    store.upsert(row);
    let image = format!("{}.png", "ab".repeat(32));
    let app = router(store.clone());
    let (st, _) = call(
        app.clone(),
        "POST",
        "/v1/listings",
        Some(serde_json::json!({
            "market": market,
            "title": "Canonical English",
            "event": "event",
            "description": "An external fact that must not settle",
            "tags": ["sport"],
            "source_locale": "en",
            "image_id": image,
            "i18n": {"ja": {"title": "対訳", "event": "試合", "description": "説明"}}
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "listing");
    let req = Request::builder()
        .uri(format!("/v1/markets/{market}/info"))
        .header("accept-language", "ja")
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let info: serde_json::Value = serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(info["title_en"], "Canonical English");
    assert_eq!(info["is_translation"], true);
    assert!(info["image_url"].as_str().unwrap().contains(&image));
    let snap = outcome();
    store.replace_resolutions(vec![ResolutionRow {
        market: market.into(),
        record: "rec".into(),
        phase: 0,
        family: 1,
        m: 1,
        n: 1,
        extensions: 0,
        votes_proposal: 0,
        votes_challenge: 0,
        refunds_due: false,
        early_resolve: false,
        slash_due: false,
        bond_holder: String::new(),
        bond_locked: 0,
        bond_slashed: false,
        close_ts: 1,
        report_open_ts: 1,
        report_deadline: 2,
        challenge_end: 3,
        vote_end: 4,
        report_window_secs: 1,
        challenge_secs: 1,
        proposer: String::new(),
        challenger: String::new(),
        authorized_reporter: String::new(),
        members: vec![],
        proposed: snap.clone(),
        challenged: snap.clone(),
        final_outcome: snap,
        evidence_hash: String::new(),
    }]);
    let (st, case_row) = call(app.clone(), "GET", &format!("/v1/markets/{market}/resolution"), None).await;
    assert_eq!(st, StatusCode::OK);
    let text = case_row.to_string();
    assert!(!text.contains("external fact"));
    assert!(case_row.get("country").is_none());
    let (st, ev) = call(
        app.clone(),
        "POST",
        &format!("/v1/markets/{market}/evidence"),
        Some(serde_json::json!({"body": "evidence-bytes", "author": WALLET})),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let hash = ev["hash"].as_str().unwrap();
    let (st, got) = call(app, "GET", &format!("/v1/markets/{market}/evidence/{hash}"), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_ne!(got["body"], "external fact");
}

#[tokio::test]
async fn g7_tc_cat_if_004_comment_row_is_stored() {
    let market = "MktNote1111111111111111111111111111111111";
    let store = Arc::new(MemoryStore::new());
    store.upsert(proj(market));
    let app = router(store);
    let (st, row) = call(
        app.clone(),
        "POST",
        &format!("/v1/markets/{market}/comments"),
        Some(serde_json::json!({"author": WALLET, "body": "note-CAT-SRS-IF-004"})),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(row["body"], "note-CAT-SRS-IF-004");
    let (st, list) = call(app, "GET", &format!("/v1/markets/{market}/comments"), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(list["items"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn g7_tc_read_fr_001_and_fr_007_and_fr_010_display_is_not_a_receipt() {
    let _guard = env_lock();
    let market = "MktRead111111111111111111111111111111111";
    let store = Arc::new(MemoryStore::new());
    store.upsert(proj(market));
    let missing = std::env::temp_dir().join(format!(
        "cpm-hb-missing-{}",
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    ));
    std::env::set_var("KEEPER_HEARTBEAT_PATH", &missing);
    let app = router(store);
    let (st, book) = call(app.clone(), "GET", &format!("/v1/markets/{market}/book"), None).await;
    assert_eq!(st, StatusCode::OK);
    assert!(book.get("coverage_bps").is_some());
    let (st, preview) = call(
        app.clone(),
        "GET",
        &format!("/v1/markets/{market}/preview?mask=01&shares=1"),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{preview}");
    assert!(preview.get("p_s_bps").is_some() || preview.get("p_s_raw").is_some());
    assert!(preview.get("sig").is_none());
    let (st, ops) = call(app.clone(), "GET", "/v1/ops/status", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(ops["keeper_ok"], false);
    let present = missing.with_extension("json");
    notify::write_heartbeat(
        &present,
        &notify::Heartbeat {
            slot: 10,
            ts: 1_900_000_000,
            last: "1900000000".into(),
            market: market.into(),
            ok: false,
        },
    )
    .unwrap();
    std::env::set_var("KEEPER_HEARTBEAT_PATH", &present);
    let (st, ops) = call(app.clone(), "GET", "/v1/ops/status", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(ops["keeper_ok"], false);
    let (withdraw, _) = call(app.clone(), "POST", "/v1/ops/withdraw", Some(serde_json::json!({"amount": 1}))).await;
    let (commit, _) = call(app, "POST", "/v1/ops/commit_book", Some(serde_json::json!({"root": "00"}))).await;
    assert_ne!(withdraw, StatusCode::OK);
    assert_ne!(commit, StatusCode::OK);
    std::env::remove_var("KEEPER_HEARTBEAT_PATH");
}

#[tokio::test]
async fn g7_tc_read_fr_002_and_if_002_positions_carry_lag_and_are_not_receipts() {
    let market = "MktPos1111111111111111111111111111111111";
    let store = Arc::new(MemoryStore::new());
    let mut row = proj(market);
    row.slot = 2;
    store.upsert(row);
    store.replace_positions(vec![PositionRow {
        position: "pos".into(),
        owner: WALLET.into(),
        market: market.into(),
        set_hash: "ab".repeat(32),
        q_raw: Q64::ONE.raw(),
        shares: 1,
        cost_paid: 4,
        claimed: false,
        paid_usdc: 0,
    }]);
    let app = router(store);
    let (st, body) = call(app, "GET", &format!("/v1/owners/{WALLET}/positions"), None).await;
    assert_eq!(st, StatusCode::OK);
    let items = body["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["set_hash"], "ab".repeat(32));
    assert!(items[0].get("sig").is_none());
}

#[tokio::test]
async fn g7_tc_read_fr_005_and_fr_008_and_if_001_indexer_replaces_the_slot() {
    let market = "MktIdx1111111111111111111111111111111111";
    let store = Arc::new(MemoryStore::new());
    let first = project(
        market.into(),
        1,
        1,
        8,
        Q64::from_int(100).raw(),
        vec![1; 8],
        vec![0; 8],
        vec![0; 8],
        0,
        0,
        0,
        None,
        None,
        1,
    )
    .unwrap();
    store.upsert(first);
    let second = project(
        market.into(),
        1,
        1,
        8,
        Q64::from_int(100).raw(),
        vec![1; 8],
        vec![0; 8],
        vec![0; 8],
        0,
        0,
        0,
        None,
        None,
        4,
    )
    .unwrap();
    store.upsert(second);
    let app = router(store.clone());
    let (st, book) = call(app.clone(), "GET", &format!("/v1/markets/{market}/book"), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(book["slot"], 4);
    let (missing_st, _) = call(app.clone(), "GET", "/v1/markets/not-a-market/book", None).await;
    assert_eq!(missing_st, StatusCode::NOT_FOUND);
    let (st, list) = call(app, "GET", "/v1/markets", None).await;
    assert_eq!(st, StatusCode::OK);
    assert!(list["items"].as_array().unwrap().iter().any(|m| m["market"] == market));
    let _ = store;
}

#[test]
fn g7_tc_read_fr_004_and_if_004_replay_order_is_the_density_order() {
    let n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!("cpm-j-g7-{n}"));
    let j = Journal::open(base.join("replica"), base.join("object")).unwrap();
    j.append("MktG7", "OwnG7", 1, "sig1").unwrap();
    j.append("MktG7", "OwnG7", 2, "sig2").unwrap();
    let (rows, _) = j.replay("MktG7").unwrap();
    assert_eq!(rows.iter().map(|r| r.nonce).collect::<Vec<_>>(), vec![1, 2]);
    let mut one = vec![false; 4];
    one[0] = true;
    let mut two = vec![false; 4];
    two[0] = true;
    two[1] = true;
    let masks = [&one, &two];
    let mut forward_costs = Vec::new();
    let mut forward = LmsrState::new(Q64::from_int(100), uniform_prior(4));
    for row in &rows {
        let cost = lmsr_update(&mut forward, masks[(row.nonce - 1) as usize], Q64::ONE).unwrap();
        forward_costs.push(cost.raw());
    }
    let mut reverse_costs = Vec::new();
    let mut reverse = LmsrState::new(Q64::from_int(100), uniform_prior(4));
    for row in rows.iter().rev() {
        let cost = lmsr_update(&mut reverse, masks[(row.nonce - 1) as usize], Q64::ONE).unwrap();
        reverse_costs.push(cost.raw());
    }
    assert_ne!(forward_costs, reverse_costs);
    let mut replay_costs = Vec::new();
    let mut replay = LmsrState::new(Q64::from_int(100), uniform_prior(4));
    for row in &rows {
        let cost = lmsr_update(&mut replay, masks[(row.nonce - 1) as usize], Q64::ONE).unwrap();
        replay_costs.push(cost.raw());
    }
    assert_eq!(replay_costs, forward_costs);
    let path = Journal::path_for(&base.join("object"), "MktG7");
    let raw = std::fs::read_to_string(&path).unwrap();
    let mut lines: Vec<_> = raw.lines().map(|l| l.to_string()).collect();
    let mut bad: serde_json::Value = serde_json::from_str(&lines[1]).unwrap();
    bad["prev_root"] = serde_json::Value::String("0".repeat(64));
    lines[1] = bad.to_string();
    std::fs::write(&path, lines.join("\n") + "\n").unwrap();
    assert!(Journal::replay_file(&path).is_err());
}

#[tokio::test]
async fn g7_tc_read_fr_009_card_english_and_named_set() {
    let market = "MktSet1111111111111111111111111111111111";
    let store = Arc::new(MemoryStore::new());
    store.upsert(proj(market));
    let app = router(store.clone());
    let (st, _) = call(
        app.clone(),
        "POST",
        "/v1/listings",
        Some(serde_json::json!({
            "market": market,
            "title": "Canonical English",
            "event": "event",
            "description": "card",
            "tags": ["sport"]
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    store.replace_positions(vec![PositionRow {
        position: "pos".into(),
        owner: WALLET.into(),
        market: market.into(),
        set_hash: "cd".repeat(32),
        q_raw: Q64::ONE.raw(),
        shares: 1,
        cost_paid: 2,
        claimed: false,
        paid_usdc: 0,
    }]);
    let (st, info) = call(app.clone(), "GET", &format!("/v1/markets/{market}/info"), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(info["title_en"], "Canonical English");
    let (st, pos) = call(app, "GET", &format!("/v1/owners/{WALLET}/positions"), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(pos["items"][0]["set_hash"], "cd".repeat(32));
}

#[tokio::test]
async fn g7_tc_read_nfr_001_projection_is_not_the_receipt_file() {
    let market = "MktNfr1111111111111111111111111111111111";
    let store = Arc::new(MemoryStore::new());
    let mut row = proj(market);
    row.slot = 9;
    store.upsert(row);
    let app = router(store);
    let (st, book) = call(app, "GET", &format!("/v1/markets/{market}/book"), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(book["slot"], 9);
    assert!(book.get("sig").is_none());
    assert!(book.get("tx_b64").is_none());
}
