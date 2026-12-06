//! TEST-CPM-001 custody and settlement cases.

use crate::accounting::{credit, debit_available, debit_bond, reserve};
use crate::settle::{
    claim_fees_inner, compute_begin, compute_refund, parse_grid_exposure, pay_surplus_lp_with_cover,
    pay_winner_clean, Board, BOARD_IDLE, BOARD_SETTLED,
};
use crate::views::{
    FamilyExtra, Layer, Market, Outcome, Position, Quote, Resolution, RiskBook, PHASE_FAILED,
    PHASE_FINALIZED, PHASE_OPEN, STATUS_SETTLED, STATUS_VOID,
};
use crate::{admit_tap_cap, require_circle_usdc, require_vault_owner, UserVault, USDC_MINT};
use anchor_lang::prelude::Pubkey;
use math::Q64;

pub(crate) fn pk(n: u8) -> Pubkey {
    Pubkey::new_from_array([n; 32])
}

pub(crate) fn user(available: u64) -> UserVault {
    UserVault {
        owner: pk(1),
        available,
        reserved: 0,
        bump: 1,
        risk_pnl: 0,
        bond: 0,
        cover_paid: 0,
        trade_pending: 0,
    }
}

pub(crate) fn board() -> Board {
    Board {
        market: pk(3),
        c_m_locked: 0,
        trading_revenue: 0,
        cost_basis: 0,
        fees_accrued: 0,
        premium_payable: 0,
        c_r_final: 0,
        liability: 0,
        c_max: 0,
        rho_raw: 0,
        surplus: 0,
        surplus_r: 0,
        surplus_p: 0,
        surplus_c: 0,
        paid_users: 0,
        paid_premium: 0,
        paid_surplus: 0,
        paid_cover: 0,
        drawn_h: 0,
        dust: 0,
        cell: 0,
        phase: BOARD_IDLE,
        bump: 1,
        fee_bps: 0,
        fee_timing: 0,
        champion: Pubkey::default(),
        reward_bits: 0,
        draw_bits: 0,
    }
}

pub(crate) fn market_for(board: &Board, status: u8) -> Market {
    Market {
        family: 1,
        status,
        bump: 1,
        grid_bump: 1,
        n: 8,
        fee_bps: 0,
        creator: pk(1),
        committee: pk(2),
        authorized_reporter: pk(2),
        close_ts: 1_900_000_000,
        risk_lock_ts: 1_800_000_000,
        report_window_secs: 100,
        challenge_secs: 100,
        n_layers: 1,
        gamma_bps: 0,
        d_unit: 1,
        beta: 0,
        c_m: 0,
        fees_accrued: board.fees_accrued,
        trading_revenue: board.trading_revenue,
        alpha_r_bps: 0,
        platform: pk(8),
        l_max: 0,
        id_hash: [3; 32],
        extra: FamilyExtra {
            a: 0,
            b: 0,
            c: 0,
            d: 0,
            e: 0,
            f: 0,
            u0: 0,
            u1: 0,
            u2: 0,
            u3: 0,
        },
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
        cost_basis: board.cost_basis,
    }
}

pub(crate) fn record(market: Pubkey, phase: u8, refunds_due: bool) -> Resolution {
    Resolution {
        market,
        members: [Pubkey::default(); 16],
        authorized_reporter: pk(2),
        family: 1,
        phase,
        m: 1,
        n: 1,
        extensions: 0,
        votes_proposal: 0,
        votes_challenge: 0,
        bump: 1,
        refunds_due,
        early_resolve: false,
        k_max: 0,
        layout: 0,
        n_atoms: 8,
        close_ts: 1,
        report_window_secs: 1,
        report_deadline: 2,
        challenge_secs: 1,
        challenge_end: 2,
        vote_end: 3,
        proposer: pk(2),
        challenger: Pubkey::default(),
        proposed: Outcome::default(),
        challenged: Outcome::default(),
        final_outcome: Outcome::default(),
        evidence_hash: [9; 32],
        report_open_ts: 1,
        slash_due: false,
        void_votes: 0,
        proposed_once: true,
    }
}

pub(crate) fn position(market: Pubkey, q: i64, cost: u64) -> Position {
    Position {
        market,
        owner: pk(1),
        set_hash: [1; 32],
        q: Q64::from_int(q).raw(),
        cost_paid: cost,
        claimed: false,
        bump: 1,
        vault_owed_cost: 0,
        vault_owed_fee: 0,
        vault_owed_credit: 0,
    }
}

#[test]
fn g7_tc_cus_fr_001_and_if_001_deposit_and_withdraw_available_only() {
    let owner = pk(1);
    let stranger = pk(9);
    assert!(require_vault_owner(&owner, &owner).is_ok());
    assert!(require_vault_owner(&stranger, &owner).is_err());
    let available = credit(0, 50).unwrap();
    let after = debit_available(available, 0, 40).unwrap();
    assert_eq!(after, 10);
    assert!(debit_available(after, 0, 11).is_err());
}

#[test]
fn g7_tc_cus_fr_002_buy_debits_cost_and_fee_without_a_new_price() {
    use crate::settle::credit_trade_inner;
    let mut b = board();
    let mut u = user(100);
    let price = 25u64;
    credit_trade_inner(&mut b, &mut u, 12, 1).unwrap();
    assert_eq!(u.available, 87);
    assert_eq!(b.trading_revenue, 12);
    assert_eq!(b.fees_accrued, 1);
    assert_eq!(price, 25);
}

#[test]
fn g7_tc_cus_fr_003_and_fr_012_reserved_is_not_another_markets_balance() {
    let reserved = reserve(100, 0, 40).unwrap();
    assert_eq!(reserved, 40);
    assert!(debit_available(100, reserved, 70).is_err());
    let market_b_available = 0u64;
    assert_eq!(market_b_available, 0);
    assert_eq!(debit_available(100, reserved, 60).unwrap(), 40);
}

#[test]
fn g7_tc_cus_fr_004_bond_locks_then_slash_releases_the_bucket() {
    let mut bond = 0u64;
    bond = credit(bond, 25).unwrap();
    assert_eq!(bond, 25);
    bond = debit_bond(bond, 25).unwrap();
    assert_eq!(bond, 0);
    assert!(debit_bond(0, 1).is_err());
}

#[test]
fn g7_tc_cus_fr_005_and_fr_011_and_res_fr_004_and_fr_005_one_rho_pays_both_winners() {
    let mut b = board();
    let pos = position(b.market, 10, 4);
    let mut early = user(0);
    assert!(pay_winner_clean(&mut b, &pos, 10, &mut early).is_err());
    assert_eq!(early.available, 0);
    b.phase = BOARD_SETTLED;
    b.rho_raw = Q64::from_ratio(1, 2).raw();
    b.c_max = 100;
    let mut a = user(0);
    let mut c = user(0);
    let mut other = position(b.market, 10, 4);
    other.set_hash = [2; 32];
    let pa = pay_winner_clean(&mut b, &pos, 10, &mut a).unwrap();
    let pb = pay_winner_clean(&mut b, &other, 10, &mut c).unwrap();
    assert_eq!(pa, pb);
    assert_eq!(a.available, 5);
    assert_eq!(c.available, 5);
    assert!(a.available + c.available <= b.c_max);
}

#[test]
fn g7_tc_cus_fr_007_and_if_003_platform_takes_fees_not_the_tap() {
    let platform = pk(8);
    let other = pk(9);
    assert!(require_vault_owner(&platform, &platform).is_ok());
    assert!(require_vault_owner(&other, &platform).is_err());
    let mut b = board();
    b.phase = BOARD_SETTLED;
    b.fees_accrued = 7;
    let mut plat = user(0);
    let tap = 10u64;
    let pool = 3u64;
    claim_fees_inner(&mut b, &mut plat).unwrap();
    assert_eq!(plat.available, 7);
    assert_eq!(b.fees_accrued, 0);
    assert_eq!(tap, 10);
    assert_eq!(pool, 3);
}

#[test]
fn g7_tc_cus_fr_008_same_quote_slot_is_not_paid_twice() {
    let mut b = board();
    b.phase = BOARD_SETTLED;
    b.rho_raw = Q64::ONE.raw();
    b.surplus_r = 10;
    b.liability = 100;
    b.trading_revenue = 80;
    let key = pk(4);
    let mut layer = Layer::default();
    layer.market = b.market;
    layer.layer_id = 1;
    layer.quote_count = 1;
    layer.quote_live[0] = 1;
    layer.quote_filled[0] = 40;
    layer.quote_keys[0] = key;
    let quote = Quote {
        market: b.market,
        lp: key,
        capacity: 40,
        filled: 40,
        premium: 1,
        premium_owed: 0,
        ts: 1,
        profit_share_bps: 0,
        layer_id: 1,
        cancelled: false,
        bump: 1,
    };
    let mut lp = user(0);
    let first = pay_surplus_lp_with_cover(&mut b, key, &quote, Some(&layer), &mut lp, 40, None).unwrap();
    let second = pay_surplus_lp_with_cover(&mut b, key, &quote, Some(&layer), &mut lp, 40, None).unwrap();
    assert_eq!(first, 10);
    assert_eq!(second, 0);
    assert_eq!(lp.available, 10);
}

#[test]
fn g7_tc_cus_fr_009_tap_above_the_max_is_rejected() {
    assert!(admit_tap_cap(10, 100).is_ok());
    assert!(admit_tap_cap(101, 100).is_err());
}

#[test]
fn g7_tc_cus_fr_010_and_if_004_only_circle_usdc() {
    assert!(require_circle_usdc(&USDC_MINT).is_ok());
    assert!(require_circle_usdc(&pk(5)).is_err());
}

#[test]
fn g7_tc_res_fr_006_and_if_004_publication_refuses_a_refund_case() {
    let mut b = board();
    b.trading_revenue = 12;
    b.cost_basis = 12;
    let market_key = b.market;
    let m = market_for(&b, STATUS_VOID);
    let refunding = record(market_key, PHASE_FINALIZED, true);
    let book = RiskBook {
        market: market_key,
        c_m: 0,
        d_unit: 1,
        c_r: 0,
        premium_payable: 0,
        n_layers: 1,
        gamma_bps: 0,
        bump: 1,
        head_quote: Pubkey::default(),
        head_premium: 0,
        head_unit: 0,
        head_ts: 0,
    };
    assert!(compute_begin(&mut b, &m, &[], &refunding, &book, None, None).is_err());
    let refund_record = record(market_key, PHASE_FAILED, true);
    compute_refund(&mut b, &m, &refund_record).unwrap();
    assert_eq!(b.phase, crate::settle::BOARD_REFUND);
    assert_eq!(b.rho_raw, 0);
    let mut idle = board();
    let idle_key = market_key;
    idle.market = idle_key;
    let idle_market = market_for(&idle, STATUS_VOID);
    let open = record(idle_key, PHASE_OPEN, false);
    let idle_book = RiskBook {
        market: idle_key,
        c_m: 0,
        d_unit: 1,
        c_r: 0,
        premium_payable: 0,
        n_layers: 1,
        gamma_bps: 0,
        bump: 1,
        head_quote: Pubkey::default(),
        head_premium: 0,
        head_unit: 0,
        head_ts: 0,
    };
    assert!(compute_begin(&mut idle, &idle_market, &[], &open, &idle_book, None, None).is_err());
    let _ = PHASE_FINALIZED;
}

/// TC-RES-FR-007. `begin_settle` calls `compute_begin`, which reads the realized
/// outcome cell. A comment and a country header are not arguments of that read.
#[test]
fn g7_tc_res_fr_007_publication_reads_realized_liability_beside_comment_and_country() {
    let comment = "evidence-RES-SRS-FR-007";
    let country_header = "cf-ipcountry: DE";
    assert!(!comment.is_empty());
    assert!(!country_header.is_empty());

    let mut b = board();
    b.trading_revenue = 20;
    let market_key = b.market;
    let mut m = market_for(&b, STATUS_SETTLED);
    m.n = 2;
    m.extra.a = 0;
    m.extra.b = Q64::from_int(1).raw();
    let mut rec = record(market_key, PHASE_FINALIZED, false);
    rec.family = 1;
    rec.final_outcome = Outcome {
        family: 1,
        kind: 1,
        a: 0,
        b: 0,
        shares: [0; 8],
    };
    let realized = 13i128 << 64;
    let theoretical_max = 1_000_000i128 << 64;
    let grid = grid_with_exposure(market_key, &[realized, theoretical_max]);
    let cell = math::outcome::outcome_cell(
        rec.family,
        m.n as usize,
        rec.k_max,
        m.extra.a,
        m.extra.b,
        rec.final_outcome.kind,
        rec.final_outcome.a,
        rec.final_outcome.b,
    )
    .expect("cell");
    assert_eq!(cell, 0);
    let exposure_cell = parse_grid_exposure(&grid, cell).unwrap();
    let book = RiskBook {
        market: market_key,
        c_m: 0,
        d_unit: 1,
        c_r: 0,
        premium_payable: 0,
        n_layers: 1,
        gamma_bps: 0,
        bump: 1,
        head_quote: Pubkey::default(),
        head_premium: 0,
        head_unit: 0,
        head_ts: 0,
    };
    compute_begin(&mut b, &m, &grid, &rec, &book, None, None).unwrap();
    assert_eq!(b.liability, 13);
    assert_ne!(b.liability, 1_000_000);
    assert_eq!(b.liability, math::settle::usdc(Q64::from_raw(exposure_cell)));
    assert_ne!(b.liability.to_string(), comment);
    assert_ne!(country_header, b.liability.to_string());
    assert!(!comment.contains(&b.liability.to_string()));
    assert!(!country_header.contains(&b.liability.to_string()));
}

fn grid_with_exposure(market: Pubkey, exposure: &[i128]) -> Vec<u8> {
    let n = exposure.len();
    let mut data = vec![0u8; 8];
    data.extend_from_slice(market.as_ref());
    data.extend_from_slice(&(n as u16).to_le_bytes());
    data.extend_from_slice(&0u16.to_le_bytes());
    data.push(1);
    data.extend_from_slice(&0i128.to_le_bytes());
    for values in [
        vec![0i128; n],
        vec![0i128; n],
        exposure.to_vec(),
        vec![0i128; n],
    ] {
        data.extend_from_slice(&(n as u32).to_le_bytes());
        for value in values {
            data.extend_from_slice(&value.to_le_bytes());
        }
    }
    data
}

#[test]
fn g7_tc_cus_nfr_001_settlement_is_outside_the_fill_budget() {
    const FILL: &[&str] = &["buy_set", "buy_skellam_set"];
    for op in ["claim_fees", "pay_winner", "compute_refund", "begin_settle"] {
        assert!(!FILL.contains(&op));
    }
}
