//! PAC risk gates.

use super::matching::{QuoteView, MAX_QUOTES};
use super::{admit_quote_clock, admit_quote_size, free_slot, Layer, RiskBook};
use anchor_lang::prelude::Pubkey;
use math::{layer_loss, Q64};

fn book(market: Pubkey, c_r: u64) -> RiskBook {
    RiskBook {
        market,
        c_m: 0,
        d_unit: 10,
        c_r,
        premium_payable: 0,
        n_layers: 1,
        gamma_bps: 0,
        bump: 1,
        head_quote: Pubkey::default(),
        head_premium: 0,
        head_unit: 0,
        head_ts: 0,
    }
}

#[test]
fn pac_g_003_and_fr_012_the_auction_stops_at_risk_lock() {
    assert!(admit_quote_clock(1_600, 1_800, 1_700).is_ok());
    assert!(admit_quote_clock(1_730, 1_800, 1_700).is_err());
    assert!(admit_quote_clock(1_800, 1_800, 1_700).is_err());
}

#[test]
fn pac_fr_015_draw_is_capped_by_the_lock() {
    let a = Pubkey::new_from_array([1; 32]);
    let b = Pubkey::new_from_array([2; 32]);
    let book_a = book(a, 40);
    let book_b = book(b, 0);
    assert_ne!(book_a.market, book_b.market);
    assert_eq!(book_b.c_r, 0);
    let draw = layer_loss(Q64::from_int(100), Q64::ZERO, Q64::from_int(40));
    assert_eq!(draw, Q64::from_int(40));
    assert!(vault::accounting::reserve(30, 0, 40).is_err());
    assert_eq!(vault::accounting::reserve(40, 0, 40).unwrap(), 40);
    assert!(admit_quote_size(9, 10, 1).is_err());
    assert!(admit_quote_size(10, 10, 0).is_err());
    assert!(admit_quote_size(10, 10, 1).is_ok());
    let _ = QuoteView {
        capacity: 40,
        filled: 40,
        premium: 1,
        ts: 1,
        lp_filled_on_board: 40,
    };
}

#[test]
fn pac_nfr_006_the_65th_quote_is_rejected() {
    let mut layer = Layer::from_account_data(&vec![0u8; Layer::SIZE]).unwrap();
    layer.quote_count = MAX_QUOTES as u8;
    layer.quote_live = [1; MAX_QUOTES];
    assert!(free_slot(&layer).is_err());
    let a = book(Pubkey::new_from_array([1; 32]), 40);
    let b = book(Pubkey::new_from_array([2; 32]), 7);
    assert_eq!(a.c_r, 40);
    assert_eq!(b.c_r, 7);
}
