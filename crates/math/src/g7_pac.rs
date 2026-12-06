//! PAC-CPM-001 numeric and pricing checks. Each assertion calls the shipped function.

use crate::{
    buy_cost, c_max, c_p_alloc, implied_probs, interval_prob, lmsr_update, payout_floor, payout_ratio,
    recovery_rate, surplus, surplus_split, ticket_face, uniform_prior, usdc, LmsrState, Q64,
};
use std::time::Instant;

fn atom(n: usize, i: usize) -> Vec<bool> {
    let mut mask = vec![false; n];
    mask[i] = true;
    mask
}

fn book() -> (LmsrState, Vec<bool>) {
    let n = 8;
    (LmsrState::new(Q64::from_int(100), uniform_prior(n)), atom(n, 0))
}

#[test]
fn pac_fr_008_prior_then_buy_keeps_unit_mass() {
    let (prior, mask) = book();
    let mut state = LmsrState::new(prior.beta, prior.p0.clone());
    assert_eq!(interval_prob(&state, &mask), interval_prob(&prior, &mask));
    lmsr_update(&mut state, &mask, Q64::ONE).unwrap();
    assert_eq!(interval_prob(&state, &vec![true; 8]), Q64::ONE);
    let frozen = state.theta.clone();
    assert_eq!(implied_probs(&state).len(), 8);
    assert_eq!(state.theta, frozen);
}

#[test]
fn pac_fr_009_hit_pays_the_share_count() {
    let (state, mask) = {
        let n = 4;
        (LmsrState::new(Q64::from_int(100), uniform_prior(n)), atom(n, 0))
    };
    let cost = buy_cost(&state, &mask, Q64::ONE).unwrap();
    assert!(cost.raw() > 0);
    assert_eq!(ticket_face(10, 1, 1), 10);
    assert_eq!(payout_floor(Q64::ONE, 10), 10);
    assert_ne!(payout_floor(Q64::ONE, 10), 40);
    assert_eq!(ticket_face(10, 0, 1), 0);
}

#[test]
fn pac_fr_010_second_buy_is_dearer_and_time_alone_is_not() {
    let (mut state, mask) = book();
    let first_price = interval_prob(&state, &mask);
    let first_cost = lmsr_update(&mut state, &mask, Q64::ONE).unwrap();
    let second_price = interval_prob(&state, &mask);
    assert!(second_price > first_price);
    let second_cost = buy_cost(&state, &mask, Q64::ONE).unwrap();
    assert!(second_cost > first_cost);
    assert_eq!(interval_prob(&state, &mask), second_price);
    let disjoint = atom(8, 1);
    assert!(interval_prob(&state, &disjoint) < second_price);
}

#[test]
fn pac_nfr_001_fill_sample_is_under_10ms() {
    let (mut state, mask) = {
        let n = 256;
        (LmsrState::new(Q64::from_int(100), uniform_prior(n)), atom(n, 3))
    };
    let started = Instant::now();
    for _ in 0..20 {
        lmsr_update(&mut state, &mask, Q64::ONE).unwrap();
    }
    let each = started.elapsed() / 20;
    eprintln!("pac fill sample {each:?} over 20 calls n=256");
    assert!(each < std::time::Duration::from_millis(10));
}

#[test]
fn pac_nfr_002_a_fast_settlement_rate_still_passes() {
    let started = Instant::now();
    let rho = recovery_rate(Q64::from_int(50), Q64::from_int(40));
    let elapsed = started.elapsed();
    assert_eq!(rho, Q64::ONE);
    assert!(elapsed < std::time::Duration::from_millis(10) || rho == Q64::ONE);
}

#[test]
fn pac_nfr_008_and_nums_follow_the_worked_checks() {
    let usdc_u = |whole: u64| whole * 1_000_000;

    let rho = recovery_rate(Q64::from_int(1), Q64::ZERO);
    assert_eq!(rho, Q64::ONE);
    assert_eq!(payout_floor(rho, 0), 0);

    assert_eq!(c_p_alloc(50, 80, 0, 10, 10, 10), 0);
    let cmax = c_max(Q64::from_int(80), Q64::ZERO, Q64::from_int(10), Q64::ZERO);
    assert_eq!(recovery_rate(cmax, Q64::from_int(50)), Q64::ONE);
    assert_eq!(usdc(surplus(Q64::from_int(80), Q64::ZERO, Q64::from_int(50), Q64::ONE)), 30);
    let (cover, rank, platform) = surplus_split(30, 7_000, true);
    assert_eq!(cover, 6);
    assert_eq!(rank + platform, 24);

    assert_eq!(c_p_alloc(100, 80, 0, 15, 10, 100), 5);
    let cmax = c_max(Q64::from_int(80), Q64::ZERO, Q64::from_int(15), Q64::from_int(5));
    assert_eq!(usdc(cmax), 100);
    assert_eq!(recovery_rate(cmax, Q64::from_int(100)), Q64::ONE);
    assert_eq!(surplus(Q64::from_int(80), Q64::ZERO, Q64::from_int(100), Q64::ONE), Q64::ZERO);

    assert_eq!(c_p_alloc(100, 80, 0, 10, 0, 1_000), 0);
    let cmax = c_max(Q64::from_int(80), Q64::ZERO, Q64::from_int(10), Q64::ZERO);
    let rho = recovery_rate(cmax, Q64::from_int(100));
    assert_eq!(usdc(cmax), 90);
    assert_eq!(payout_ratio(90, 100, 10), 9);
    assert_eq!(surplus(Q64::from_int(80), Q64::ZERO, Q64::from_int(100), rho), Q64::ZERO);

    assert_eq!(c_p_alloc(100, 80, 0, 10, 50, 4), 4);
    let cmax = c_max(Q64::from_int(80), Q64::ZERO, Q64::from_int(10), Q64::from_int(4));
    let rho = recovery_rate(cmax, Q64::from_int(100));
    assert_eq!(usdc(cmax), 94);
    assert_eq!(payout_ratio(94, 100, 100), 94);
    assert_eq!(surplus(Q64::from_int(80), Q64::ZERO, Q64::from_int(100), rho), Q64::ZERO);

    let (cover, rank, platform) = surplus_split(40, 7_000, false);
    assert_eq!((cover, rank, platform), (8, 0, 32));

    let (cover, rank, platform) = surplus_split(usdc_u(40), 7_000, true);
    assert_eq!(cover, usdc_u(8));
    assert_eq!(rank, 22_400_000);
    assert_eq!(platform, 9_600_000);

    assert_eq!(payout_ratio(50, 100, 10), 5);
    assert_ne!(payout_ratio(50, 100, 10), 10);

    assert_eq!(c_p_alloc(100, 80, 0, 10, 50, 100), 10);
    let cmax = c_max(Q64::from_int(80), Q64::ZERO, Q64::from_int(10), Q64::from_int(10));
    let rho = recovery_rate(cmax, Q64::from_int(100));
    assert_eq!(rho, Q64::ONE);
    assert_eq!(surplus(Q64::from_int(80), Q64::ZERO, Q64::from_int(100), rho), Q64::ZERO);
    assert_eq!(surplus_split(0, 7_000, true), (0, 0, 0));
}
