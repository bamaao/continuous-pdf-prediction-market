//! Instruction shapes for the trading, risk, and custody cases.

use super::{buy_set, position_pda, risk_book, risk_open_book, risk_quote, sell_set};
use anchor_lang::prelude::Pubkey;
use math::Q64;

fn pk(n: u8) -> Pubkey {
    Pubkey::new_unique()
}

#[test]
fn g7_tc_trd_fr_014_and_rsk_fr_007_coverage_is_not_an_account() {
    let owner = pk(1);
    let market = pk(3);
    let mask = vec![0b0000_0001u8];
    let ix = buy_set(owner, market, mask.clone(), Q64::ONE.raw(), 1);
    let named = position_pda(&market, &owner, &super::market::ids::set_hash(&mask));
    let other = position_pda(&market, &owner, &super::market::ids::set_hash(&[0b0000_0010]));
    assert!(ix.accounts.iter().any(|a| a.pubkey == named));
    assert!(ix.accounts.iter().all(|a| a.pubkey != other));
    assert!(ix.accounts.iter().all(|a| a.pubkey != super::market::MAGIC_PROGRAM_ID || ix.accounts.iter().filter(|a| a.pubkey == super::market::MAGIC_PROGRAM_ID).count() == 0));
    let sell = sell_set(owner, market, mask, Q64::ONE.raw(), 1);
    assert_eq!(sell.program_id, super::market::ID);
}

#[test]
fn g7_tc_rsk_fr_002_and_if_002_one_signature_one_quote() {
    let lp = pk(4);
    let market = pk(3);
    let other = pk(5);
    let ix = risk_quote(lp, market, 1, 40, 2, 0);
    assert_eq!(ix.program_id, super::risk::ID);
    assert_eq!(ix.data, risk_quote(lp, market, 1, 40, 2, 0).data);
    let open = risk_open_book(lp, market);
    assert!(open.accounts.iter().any(|a| a.pubkey == risk_book(&market)));
    assert!(open.accounts.iter().all(|a| a.pubkey != risk_book(&other)));
    assert!(ix.accounts.iter().all(|a| a.pubkey != super::market::MAGIC_PROGRAM_ID));
    assert!(open.data.len() < 16);
}

#[test]
fn g7_tc_trd_if_006_commit_book_is_a_market_instruction() {
    let keeper = pk(7);
    let market = pk(3);
    let ix = super::commit_book(keeper, market, [9u8; 32]);
    assert_eq!(ix.program_id, super::market::ID);
    assert!(ix.accounts.iter().all(|a| a.pubkey != super::vault::ID));
}
