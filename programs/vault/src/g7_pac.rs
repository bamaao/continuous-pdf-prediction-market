//! PAC custody and settlement checks.

use super::g7_exec::{board, market_for, pk, position, record, user};
use crate::accounting::{debit_available, reserve};
use crate::settle::{
    claim_fees_inner, compute_refund, draw_c_p, pay_winner_clean, refund_position_inner,
    AdjustPool, BoardTap, BOARD_REFUND, BOARD_SETTLED,
};
use crate::views::{PHASE_VOIDED, STATUS_VOID};
use crate::{require_circle_usdc, require_vault_owner, USDC_MINT};
use math::{c_p_alloc, r_net, Q64};

#[test]
fn pac_g_005_and_fr_019_one_rate_pays_both_hits() {
    let mut b = board();
    b.c_max = 100;
    let pos = position(b.market, 10, 4);
    let mut early = user(0);
    assert!(pay_winner_clean(&mut b, &pos, 10, &mut early).is_err());
    assert_eq!(early.available, 0);
    b.phase = BOARD_SETTLED;
    b.rho_raw = Q64::from_ratio(1, 2).raw();
    let mut first = user(0);
    let mut second = user(0);
    let mut miss_pos = position(b.market, 0, 4);
    miss_pos.set_hash = [2; 32];
    let mut miss = user(0);
    let a = pay_winner_clean(&mut b, &pos, 10, &mut first).unwrap();
    let other = position(b.market, 10, 4);
    let c = pay_winner_clean(&mut b, &other, 10, &mut second).unwrap();
    let missed = pay_winner_clean(&mut b, &miss_pos, 0, &mut miss).unwrap();
    assert_eq!(a, 5);
    assert_eq!(c, 5);
    assert_eq!(missed, 0);
    assert!(first.available + second.available <= b.c_max);
}

#[test]
fn pac_g_006_and_fr_020_void_refunds_cost_and_does_not_draw() {
    let mut b = board();
    b.trading_revenue = 12;
    b.cost_basis = 12;
    b.fees_accrued = 1;
    b.c_r_final = 40;
    let key = b.market;
    let m = market_for(&b, STATUS_VOID);
    let rec = record(key, PHASE_VOIDED, true);
    compute_refund(&mut b, &m, &rec).unwrap();
    assert_eq!(b.phase, BOARD_REFUND);
    assert_eq!(b.rho_raw, 0);
    assert_eq!(b.c_r_final, 40);
    assert_eq!(b.c_max, 12);
    let pos = position(key, 1, 12);
    let mut holder = user(0);
    let back = refund_position_inner(&mut b, &pos, &mut holder).unwrap();
    assert_eq!(back, 12);
    assert_eq!(holder.available, 12);
}

#[test]
fn pac_g_007_and_fr_021_fees_stay_out_of_payable_capital() {
    let mut pool = AdjustPool {
        available: 100,
        allocated: 0,
        bump: 1,
    };
    let mut b = board();
    b.phase = BOARD_SETTLED;
    b.fees_accrued = 7;
    b.trading_revenue = 80;
    let mut platform = user(0);
    let mut stranger = user(0);
    claim_fees_inner(&mut b, &mut platform).unwrap();
    assert_eq!(platform.available, 7);
    assert_eq!(b.fees_accrued, 0);
    assert_eq!(b.trading_revenue, 80);
    assert_eq!(pool.available, 100);
    assert_eq!(r_net(b.trading_revenue, 0), 80);
    assert!(require_vault_owner(&pk(9), &platform.owner).is_err());
    let _ = stranger;
    let mut tap = BoardTap {
        market: b.market,
        cap: 10,
        allocated: 0,
        bump: 1,
    };
    pool.available = 3;
    let alloc = draw_c_p(100, 80, 0, 0, Some(&mut pool), Some(&mut tap), b.market).unwrap();
    assert_eq!(alloc, 3);
    assert_eq!(pool.available, 0);
    assert!(alloc <= 10);
}

#[test]
fn pac_g_008_and_fr_002_and_fr_024_only_circle_usdc_available() {
    assert!(require_circle_usdc(&USDC_MINT).is_ok());
    assert!(require_circle_usdc(&pk(5)).is_err());
    assert!(debit_available(0, 0, 1).is_err());
    assert_eq!(debit_available(20, 0, 5).unwrap(), 15);
    assert!(reserve(5, 0, 6).is_err());
}

#[test]
fn pac_fr_018_and_fr_022_and_fr_023_allocation_and_surplus() {
    assert_eq!(c_p_alloc(100, 80, 0, 15, 10, 100), 5);
    assert_eq!(c_p_alloc(100, 80, 0, 15, 0, 1_000), 0);
    let mut pool = AdjustPool {
        available: 100,
        allocated: 0,
        bump: 1,
    };
    let market = pk(3);
    let mut tap = BoardTap {
        market,
        cap: 10,
        allocated: 0,
        bump: 1,
    };
    let funded = draw_c_p(50, 80, 0, 0, Some(&mut pool), Some(&mut tap), market).unwrap();
    assert_eq!(funded, 0);
    assert_eq!(pool.available, 100);
    let drawn = draw_c_p(100, 80, 0, 15, Some(&mut pool), Some(&mut tap), market).unwrap();
    assert_eq!(drawn, 5);
    assert_eq!(pool.available, 95);
    let (cover, rank, platform) = math::surplus_split(40 * 1_000_000, 7_000, true);
    assert_eq!(cover, 8 * 1_000_000);
    assert_eq!(rank, 22_400_000);
    assert_eq!(platform, 9_600_000);
    let (cover, rank, platform) = math::surplus_split(40, 7_000, false);
    assert_eq!((cover, rank, platform), (8, 0, 32));
    assert_eq!(math::surplus_split(0, 7_000, true), (0, 0, 0));
}
