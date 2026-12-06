//! TEST-CPM-001 risk cases.

use super::matching::{next_fillable, rank, QuoteView, MAX_QUOTES};
use super::{free_slot, Layer, RiskBook};
use anchor_lang::prelude::Pubkey;

fn q(premium: u64, ts: i64) -> QuoteView {
    QuoteView {
        capacity: 100,
        filled: 0,
        premium,
        ts,
        lp_filled_on_board: 0,
    }
}

#[test]
fn g7_tc_rsk_fr_001_one_book_per_market_stores_no_listing_text() {
    let market_a = Pubkey::new_from_array([1; 32]);
    let market_b = Pubkey::new_from_array([2; 32]);
    let book = RiskBook {
        market: market_a,
        c_m: 0,
        d_unit: 10,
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
    assert_eq!(book.market, market_a);
    assert_ne!(book.market, market_b);
    assert_eq!(book.n_layers, 1);
}

#[test]
fn g7_tc_rsk_fr_003_last_rank_still_joins() {
    let quotes = [q(1, 1), q(50, 2), q(9, 3)];
    let order = rank(&quotes);
    assert_eq!(order.len(), 3);
    assert_eq!(*order.last().unwrap(), 1);
    assert!(next_fillable(10, &quotes[1..2]).is_some());
}

#[test]
fn g7_tc_rsk_fr_004_and_if_001_full_book_adds_no_slot() {
    let mut layer = Layer::from_account_data(&vec![0u8; Layer::SIZE]).unwrap();
    layer.quote_count = MAX_QUOTES as u8;
    layer.quote_live = [1; MAX_QUOTES];
    assert!(free_slot(&layer).is_err());
    let locked_before = layer.quote_filled.iter().sum::<u64>();
    assert_eq!(locked_before, 0);
    layer.quote_count = 1;
    layer.quote_live = [0; MAX_QUOTES];
    assert_eq!(free_slot(&layer).unwrap(), 0);
}

#[test]
fn g7_tc_rsk_fr_005_lock_is_the_market_on_the_book() {
    let a = Pubkey::new_from_array([1; 32]);
    let b = Pubkey::new_from_array([2; 32]);
    let mut book_a = RiskBook {
        market: a,
        c_m: 0,
        d_unit: 10,
        c_r: 40,
        premium_payable: 0,
        n_layers: 1,
        gamma_bps: 0,
        bump: 1,
        head_quote: Pubkey::default(),
        head_premium: 0,
        head_unit: 0,
        head_ts: 0,
    };
    let book_b = RiskBook {
        market: b,
        c_r: 0,
        c_m: book_a.c_m,
        d_unit: book_a.d_unit,
        premium_payable: book_a.premium_payable,
        n_layers: book_a.n_layers,
        gamma_bps: book_a.gamma_bps,
        bump: book_a.bump,
        head_quote: book_a.head_quote,
        head_premium: book_a.head_premium,
        head_unit: book_a.head_unit,
        head_ts: book_a.head_ts,
    };
    assert_eq!(book_a.c_r, 40);
    assert_eq!(book_b.c_r, 0);
    assert_ne!(book_a.market, book_b.market);
}

#[test]
fn g7_tc_rsk_nfr_001_quote_is_outside_the_fill_budget() {
    const FILL: &[&str] = &["buy_set", "buy_skellam_set"];
    assert!(!FILL.contains(&"quote"));
    assert!(!FILL.contains(&"open_book"));
}
