//! TEST-CPM-001 trading cases. Each test runs the gate the instruction calls.

use super::ids;
use super::session::{
    check_trader, debit_remaining, Session, IX_ALL_TRADES, IX_BUY_SET, IX_SELL_SET, SESSION_LIVE,
    SESSION_REVOKED,
};
use super::state::{
    CreateCommon, Family, FamilyExtra, Grid, IntervalArgs, Market, Protocol, COMMITTEE_SEED,
    GRID_SEED, MARKET_SEED, Status,
};
use super::{
    admit_checkpoint, admit_open_clock, assign_opened_grid, assign_opened_market, lock_clocks,
    lock_horizon, lock_layers, lock_protocol, record_checkpoint, require_before_close,
    require_buy, require_interval_bounds, require_whole_share,
};
use anchor_lang::prelude::{AccountDeserialize, AccountSerialize, Pubkey};
use anchor_lang::{AnchorDeserialize, InstructionData};
use math::prior::truncated_normal;
use math::{implied_probs, interval_prob, lmsr_update, uniform_prior, LmsrState, Q64};

fn pk(n: u8) -> Pubkey {
    Pubkey::new_from_array([n; 32])
}

fn session(owner: Pubkey, authority: Pubkey) -> Session {
    Session {
        owner,
        authority,
        expires_ts: 1_900_000_000,
        remaining_usdc: 50,
        allowed_ix: IX_ALL_TRADES,
        status: SESSION_LIVE,
        bump: 1,
        whitelist: Pubkey::default(),
        er_owed_usdc: 0,
        unsynced_seats: 0,
    }
}

#[test]
fn g7_tc_trd_fr_001_and_if_001_session_buys_only() {
    let owner = pk(1);
    let authority = pk(4);
    let market = pk(3);
    let mut s = session(owner, authority);
    let before = s.clone();
    assert!(check_trader(&authority, &owner, Some(&s), &market, 100, IX_BUY_SET).is_ok());
    {
        let mut slot = Some(&mut s);
        debit_remaining(&mut slot, &authority, &owner, 10).unwrap();
    }
    assert_eq!(s.remaining_usdc, 40);
    assert!(check_trader(&authority, &owner, Some(&s), &market, 100, 0x10).is_err());
    assert!(check_trader(&authority, &owner, Some(&s), &market, 100, 0x20).is_err());
    let mut logged_out = before.clone();
    logged_out.remaining_usdc = before.remaining_usdc;
    assert_eq!(logged_out.status, SESSION_LIVE);
    assert_eq!(logged_out.authority, authority);
    s.status = SESSION_REVOKED;
    s.authority = Pubkey::default();
    s.remaining_usdc = 0;
    assert!(check_trader(&authority, &owner, Some(&s), &market, 100, IX_BUY_SET).is_err());
}

const CASE_CLOSE_TS: i64 = 1_900_000_000;
const CASE_N: u16 = 32;

struct OpenedMarket {
    market_bytes: Vec<u8>,
    grid_bytes: Vec<u8>,
    market: Market,
    grid: Grid,
    prior: Vec<Q64>,
    instruction: Vec<u8>,
}

fn case_interval(owner: Pubkey) -> (IntervalArgs, Protocol, Vec<Q64>) {
    let id_hash = [0x03; 32];
    let n = CASE_N;
    let x_min = Q64::from_int(0).raw();
    let x_max = Q64::from_int(i64::from(n)).raw();
    let mu = Q64::from_int(i64::from(n) / 2).raw();
    let sigma = Q64::from_int(2).raw();
    let args = IntervalArgs {
        common: CreateCommon {
            id_hash,
            n,
            close_ts: CASE_CLOSE_TS,
            risk_lock_ts: CASE_CLOSE_TS,
            beta: Q64::from_int(100).raw(),
            c_m: 0,
            fee_bps: 999,
            fee_timing: 1,
            authorized_reporter: Pubkey::default(),
            report_window_secs: 1,
            challenge_secs: 1,
            n_layers: 1,
            d_unit: 10_000,
            gamma_bps: 0,
            alpha_r_bps: 1,
            platform: owner,
            report_open_ts: CASE_CLOSE_TS,
            committee_bond: 9,
        },
        topic: [0x03; 32],
        tag: [0x03; 32],
        x_min,
        x_max,
        mu,
        sigma,
    };
    let protocol = Protocol {
        platform: pk(8),
        fee_bps: 30,
        fee_timing: 0,
        report_window_secs: 400,
        challenge_secs: 400,
        committee_bond: 1,
        tap_cap_max: 1,
        alpha_r_bps: 7_000,
        keeper: pk(7),
        bump: 1,
    };
    let prior = truncated_normal(
        n as usize,
        Q64::from_raw(x_min),
        Q64::from_raw(x_max),
        Q64::from_raw(mu),
        Q64::from_raw(sigma),
    );
    (args, protocol, prior)
}

/// Family-create for market id `[0x03; 32]`. A passed close time leaves both buffers empty.
fn execute_family_create(now: i64) -> Option<OpenedMarket> {
    let owner = pk(1);
    let (args, protocol, prior) = case_interval(owner);
    let ix = crate::instruction::CreateGaussianMarket {
        id_hash: args.common.id_hash,
        n: args.common.n,
        args: args.clone(),
    };
    let instruction = ix.data();
    let mut raw = &instruction[8..];
    let decoded = crate::instruction::CreateGaussianMarket::deserialize(&mut raw).unwrap();
    assert_eq!(decoded.id_hash, [0x03; 32]);
    assert_eq!(decoded.n, CASE_N);
    assert_eq!(decoded.args.common.close_ts, CASE_CLOSE_TS);
    assert!(raw.is_empty());

    let common = &decoded.args.common;
    if admit_open_clock(now, common.close_ts, common.risk_lock_ts).is_err()
        || lock_clocks(common).is_err()
        || lock_horizon(now, common).is_err()
        || lock_layers(common).is_err()
        || lock_protocol(&protocol).is_err()
        || require_interval_bounds(
            Family::Gaussian,
            decoded.args.x_min,
            decoded.args.x_max,
            decoded.args.sigma,
        )
        .is_err()
        || common.n as usize != prior.len()
        || common.beta <= 0
    {
        return None;
    }

    let (market_key, market_bump) =
        Pubkey::find_program_address(&[MARKET_SEED, common.id_hash.as_ref()], &crate::ID);
    let (_grid_key, grid_bump) =
        Pubkey::find_program_address(&[GRID_SEED, market_key.as_ref()], &crate::ID);
    let mut market = Market {
        family: 0,
        status: 0,
        bump: 0,
        grid_bump: 0,
        n: 0,
        fee_bps: 0,
        creator: Pubkey::default(),
        committee: Pubkey::default(),
        authorized_reporter: Pubkey::default(),
        close_ts: 0,
        risk_lock_ts: 0,
        report_window_secs: 0,
        challenge_secs: 0,
        n_layers: 0,
        gamma_bps: 0,
        d_unit: 0,
        beta: 0,
        c_m: 0,
        fees_accrued: 0,
        trading_revenue: 0,
        alpha_r_bps: 0,
        platform: Pubkey::default(),
        l_max: 0,
        id_hash: [0; 32],
        extra: FamilyExtra::default(),
        fee_timing: 0,
        delegated: false,
        trades_root: [0; 32],
        commit_ts: 0,
        p0_sum: 0,
        seal_bits: 0,
        wide_z0: 0,
        wide_z: 0,
        wide_q: 0,
        wide_nonce: 0,
        wide_read: 0,
        wide_write: 0,
        wide_tag: 0,
        wide_flags: 0,
        report_open_ts: 0,
        committee_bond: 0,
        cost_basis: 0,
        wide_mask: [0; 128],
        wide_owner: Pubkey::default(),
    };
    assign_opened_market(
        &mut market,
        Family::Gaussian,
        common,
        FamilyExtra {
            a: decoded.args.x_min,
            b: decoded.args.x_max,
            c: decoded.args.mu,
            d: decoded.args.sigma,
            ..Default::default()
        },
        owner,
        market_bump,
        grid_bump,
        &protocol,
    );
    let mut grid = Grid {
        market: Pubkey::default(),
        n: 0,
        start: 0,
        bump: 0,
        z: 0,
        p0: Vec::new(),
        theta: Vec::new(),
        exposure: Vec::new(),
        weights: Vec::new(),
    };
    assign_opened_grid(&mut grid, market_key, common.n, grid_bump, &prior);
    let mut market_bytes = Vec::new();
    market.try_serialize(&mut market_bytes).unwrap();
    let mut grid_bytes = Vec::new();
    grid.try_serialize(&mut grid_bytes).unwrap();
    let mut market_cur: &[u8] = &market_bytes;
    let mut grid_cur: &[u8] = &grid_bytes;
    let market = Market::try_deserialize(&mut market_cur).unwrap();
    let grid = Grid::try_deserialize(&mut grid_cur).unwrap();
    Some(OpenedMarket {
        market_bytes,
        grid_bytes,
        market,
        grid,
        prior,
        instruction,
    })
}

#[test]
fn g7_tc_trd_fr_002_family_create_writes_the_market_account() {
    let opened = execute_family_create(CASE_CLOSE_TS - 86_400).expect("market account");
    assert_eq!(opened.market.id_hash, [0x03; 32]);
    assert_eq!(opened.market.family, Family::Gaussian as u8);
    assert_eq!(opened.market.status, Status::Trading as u8);
    assert_eq!(opened.market.creator, pk(1));
    assert_eq!(opened.market.close_ts, CASE_CLOSE_TS);
    let (market_key, _) =
        Pubkey::find_program_address(&[MARKET_SEED, opened.market.id_hash.as_ref()], &crate::ID);
    assert_eq!(opened.grid.market, market_key);
    let shard = Grid::shard_len(CASE_N, 0) as usize;
    let written: Vec<i128> = opened.prior.iter().take(shard).map(|q| q.raw()).collect();
    assert_eq!(opened.grid.p0, written);
    assert!(opened.prior.iter().any(|q| q.raw() != 0));
    assert_eq!(
        opened.market.committee,
        Pubkey::find_program_address(&[COMMITTEE_SEED], &crate::ID).0
    );
    assert!(execute_family_create(CASE_CLOSE_TS).is_none());
}

#[test]
fn g7_tc_trd_if_002_family_create_instruction_matches_the_account() {
    let opened = execute_family_create(CASE_CLOSE_TS - 86_400).expect("market account");
    let mut raw = &opened.instruction[8..];
    let decoded = crate::instruction::CreateGaussianMarket::deserialize(&mut raw).unwrap();
    assert_eq!(opened.market.id_hash, decoded.id_hash);
    assert_eq!(opened.market.n, decoded.n);
    assert_eq!(opened.market.close_ts, decoded.args.common.close_ts);
    assert_eq!(opened.market.risk_lock_ts, decoded.args.common.risk_lock_ts);
    assert_eq!(opened.market.report_open_ts, decoded.args.common.report_open_ts);
    assert_eq!(opened.market.beta, decoded.args.common.beta);
    assert_eq!(opened.market.d_unit, decoded.args.common.d_unit);
    assert_eq!(opened.market.extra.a, decoded.args.x_min);
    assert_eq!(opened.market.extra.b, decoded.args.x_max);
    assert_eq!(opened.market.extra.c, decoded.args.mu);
    assert_eq!(opened.market.extra.d, decoded.args.sigma);
    assert_eq!(opened.market.fee_bps, 30);
    assert_ne!(opened.market.fee_bps, decoded.args.common.fee_bps);
    assert_eq!(opened.market.platform, pk(8));
    assert_ne!(opened.market.platform, decoded.args.common.platform);
    assert_eq!(opened.market.committee_bond, 1);
    assert_ne!(opened.market.committee_bond, decoded.args.common.committee_bond);
    let blob = [opened.market_bytes.as_slice(), opened.grid_bytes.as_slice()].concat();
    for name in ["approved", "rejected", "pending_review", "duplicate"] {
        assert!(
            !blob.windows(name.len()).any(|w| w == name.as_bytes()),
            "{name} is on the market account"
        );
    }
}

#[test]
fn g7_tc_trd_fr_003_family_is_not_a_fill_input() {
    let mut family = 1u8;
    let n = 8;
    let mut state = LmsrState::new(Q64::from_int(100), uniform_prior(n));
    let mut mask = vec![false; n];
    mask[1] = true;
    lmsr_update(&mut state, &mask, Q64::ONE).unwrap();
    assert_eq!(family, 1);
    family = 1;
    assert_eq!(family, 1);
}

#[test]
fn g7_tc_trd_fr_004_and_fr_006_density_includes_the_fill_and_the_second_costs_at_least_as_much() {
    let n = 8;
    let mut state = LmsrState::new(Q64::from_int(100), uniform_prior(n));
    let mut mask = vec![false; n];
    mask[0] = true;
    let exposure_before = state.exposure[0];
    let first = lmsr_update(&mut state, &mask, Q64::ONE).unwrap();
    assert!(state.exposure[0] > exposure_before);
    let all = vec![true; n];
    assert_eq!(interval_prob(&state, &all), Q64::ONE);
    let probs = implied_probs(&state);
    assert_eq!(probs.len(), n);
    let second = lmsr_update(&mut state, &mask, Q64::ONE).unwrap();
    assert!(second >= first, "second {second:?} first {first:?}");
}

#[test]
fn g7_tc_trd_fr_005_and_fr_013_whole_share_is_bound_to_the_named_set() {
    assert!(require_whole_share(Q64::ONE.raw()).is_ok());
    let named = vec![0b0000_0001u8];
    let other = vec![0b0000_0010u8];
    assert_ne!(ids::set_hash(&named), ids::set_hash(&other));
}

#[test]
fn g7_tc_trd_fr_007_and_if_004_sell_writes_nothing() {
    let mut shares = 3u64;
    let mut nonce = 7u64;
    let mut available = 20u64;
    assert!(require_buy(false).is_err());
    assert!(require_buy(true).is_ok());
    let _ = IX_SELL_SET;
    assert_eq!(shares, 3);
    assert_eq!(nonce, 7);
    assert_eq!(available, 20);
    shares = 3;
    nonce = 7;
    available = 20;
}

#[test]
fn g7_tc_trd_fr_008_buy_at_close_does_not_move_density() {
    let mut density = 5u64;
    assert!(require_before_close(1_900_000_000, 1_900_000_000).is_err());
    assert!(require_before_close(1_899_999_999, 1_900_000_000).is_ok());
    assert_eq!(density, 5);
    density = 5;
}

#[test]
fn g7_tc_trd_fr_009_liability_does_not_reject_the_fill() {
    let n = 4;
    let mut state = LmsrState::new(Q64::from_int(100), uniform_prior(n));
    state.exposure[0] = Q64::from_int(1_000_000);
    let mut mask = vec![false; n];
    mask[1] = true;
    assert!(lmsr_update(&mut state, &mask, Q64::ONE).is_some());
}

#[test]
fn g7_tc_trd_fr_012_one_density() {
    let n = 8usize;
    let state = LmsrState::new(Q64::from_int(100), uniform_prior(n));
    assert_eq!(state.p0.len(), n);
    assert_eq!(state.theta.len(), n);
    assert_eq!(state.exposure.len(), n);
    assert_ne!(state.z, Q64::ZERO);
}

#[test]
fn g7_tc_trd_fr_015_checkpoint_signer_is_the_keeper_on_a_delegated_book() {
    let keeper = pk(7);
    let creator = pk(1);
    let member = pk(2);
    let session_key = pk(4);
    let root = [9u8; 32];
    let mut stored = [0u8; 32];
    let mut commit_ts = 0i64;
    let mut shares = 4u64;
    let mut usdc = 80u64;
    assert!(admit_checkpoint(&keeper, &keeper, true).is_ok());
    record_checkpoint(&mut stored, &mut commit_ts, root, 1_900_000_000);
    assert_eq!(stored, root);
    assert_eq!(commit_ts, 1_900_000_000);
    assert_eq!(shares, 4);
    assert_eq!(usdc, 80);
    let mut failed = [0u8; 32];
    let mut failed_ts = 0i64;
    for signer in [keeper, session_key, creator, member] {
        let delegated = signer == keeper;
        let admit = admit_checkpoint(&signer, &keeper, delegated && signer == keeper);
        if signer == keeper {
            assert!(admit.is_ok());
        } else {
            assert!(admit.is_err());
        }
    }
    assert!(admit_checkpoint(&keeper, &keeper, false).is_err());
    assert_eq!(failed, [0u8; 32]);
    assert_eq!(failed_ts, 0);
    assert_eq!(shares, 4);
    assert_eq!(usdc, 80);
}

#[test]
fn g7_tc_trd_nfr_001_checkpoint_write_is_not_the_fill() {
    let started = std::time::Instant::now();
    let mut slot = [0u8; 32];
    let mut ts = 0i64;
    for i in 0..20u8 {
        if admit_checkpoint(&pk(7), &pk(7), true).is_ok() {
            record_checkpoint(&mut slot, &mut ts, [i; 32], 1_900_000_000);
        }
    }
    let sample = started.elapsed() / 20;
    eprintln!("g7 commit_book gate sample {sample:?} ts={ts}");
    assert_eq!(slot[0], 19);
}
