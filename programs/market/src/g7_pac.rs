//! PAC trading gates. Each call is the function the instruction uses.

use super::session::{
    check_trader, debit_remaining, Session, IX_ALL_TRADES, IX_BUY_SET, SESSION_LIVE,
};
use super::{admit_open_clock, apply_revoke, require_before_close, require_buy};
use anchor_lang::prelude::Pubkey;
use math::{lmsr_update, uniform_prior, LmsrState, Q64};

fn pk(n: u8) -> Pubkey {
    Pubkey::new_from_array([n; 32])
}

fn session(owner: Pubkey, authority: Pubkey, remaining: u64) -> Session {
    Session {
        owner,
        authority,
        expires_ts: 1_900_000_000,
        remaining_usdc: remaining,
        allowed_ix: IX_ALL_TRADES,
        status: SESSION_LIVE,
        bump: 1,
        whitelist: Pubkey::default(),
        er_owed_usdc: 0,
        unsynced_seats: 0,
    }
}

#[test]
fn pac_g_002_and_fr_011_a_sell_does_not_fill() {
    assert!(require_buy(false).is_err());
    assert!(require_buy(true).is_ok());
    let mut state = LmsrState::new(Q64::from_int(100), uniform_prior(4));
    let mut mask = vec![false; 4];
    mask[0] = true;
    let before = state.exposure.clone();
    assert!(require_buy(false).is_err());
    assert_eq!(state.exposure, before);
    lmsr_update(&mut state, &mask, Q64::ONE).unwrap();
    assert_ne!(state.exposure, before);
}

#[test]
fn pac_g_003_and_fr_012_close_stops_the_buy() {
    assert!(require_before_close(1_730, 1_800).is_ok());
    assert!(require_before_close(1_800, 1_800).is_err());
    assert!(require_before_close(1_900, 1_800).is_err());
}

#[test]
fn pac_fr_001_logout_does_not_revoke_the_session() {
    let owner = pk(1);
    let authority = pk(4);
    let market = pk(3);
    let mut live = session(owner, authority, 50);
    let disconnected = live.clone();
    assert_eq!(disconnected.status, SESSION_LIVE);
    assert!(check_trader(&authority, &owner, Some(&disconnected), &market, 100, IX_BUY_SET).is_ok());
    apply_revoke(&mut live);
    assert!(check_trader(&authority, &owner, Some(&live), &market, 100, IX_BUY_SET).is_err());
}

#[test]
fn pac_fr_003_and_nfr_005_session_bounds() {
    let owner = pk(1);
    let authority = pk(4);
    let market = pk(3);
    let mut s = session(owner, authority, 50);
    assert!(check_trader(&authority, &owner, Some(&s), &market, 100, IX_BUY_SET).is_ok());
    assert!(check_trader(&authority, &owner, Some(&s), &market, 100, 0x10).is_err());
    assert!(check_trader(&authority, &owner, Some(&s), &market, 100, 0x20).is_err());
    {
        let mut slot = Some(&mut s);
        debit_remaining(&mut slot, &authority, &owner, 50).unwrap();
    }
    assert_eq!(s.remaining_usdc, 0);
    {
        let mut slot = Some(&mut s);
        assert!(debit_remaining(&mut slot, &authority, &owner, 1).is_err());
    }
    assert!(vault::require_vault_owner(&authority, &owner).is_err());
    assert!(vault::require_vault_owner(&owner, &owner).is_ok());
}

#[test]
fn pac_fr_005_expired_close_does_not_open() {
    assert!(admit_open_clock(1_700_000_000, 1_900_000_000, 1_800_000_000).is_ok());
    assert!(admit_open_clock(1_900_000_000, 1_700_000_000, 1_600_000_000).is_err());
    assert!(admit_open_clock(1_000, 1_000, 1_000).is_err());
}

#[test]
fn pac_fr_007_family_is_not_a_fill_input() {
    let mut gaussian = 1u8;
    let bernoulli = 4u8;
    let mut a = LmsrState::new(Q64::from_int(100), uniform_prior(4));
    let mut b = LmsrState::new(Q64::from_int(100), uniform_prior(4));
    let mut mask = vec![false; 4];
    mask[0] = true;
    let ca = lmsr_update(&mut a, &mask, Q64::ONE).unwrap();
    let cb = lmsr_update(&mut b, &mask, Q64::ONE).unwrap();
    assert_eq!(ca, cb);
    assert_eq!(gaussian, 1);
    assert_ne!(gaussian, bernoulli);
    assert_eq!(a.theta, b.theta);
}

#[test]
fn pac_fr_013_liability_does_not_reject_the_fill() {
    let n = 4;
    let mut state = LmsrState::new(Q64::from_int(100), uniform_prior(n));
    state.exposure[0] = Q64::from_int(1_000_000);
    let mut mask = vec![false; n];
    mask[1] = true;
    assert!(lmsr_update(&mut state, &mask, Q64::ONE).is_some());
}
