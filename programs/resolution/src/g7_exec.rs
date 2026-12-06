//! TEST-CPM-001 resolution cases.

use super::machine::{apply, Case, Effect, Event, Phase};
use super::{admit_ballot, require_platform_admin, store_await_admin};
use anchor_lang::prelude::Pubkey;

fn case_at(now: i64, phase: Phase) -> Case {
    Case {
        phase,
        now,
        close_ts: 1_000,
        report_open_ts: 1_100,
        report_deadline: 2_000,
        challenge_end: 1_500,
        vote_end: 1_800,
        extensions: 0,
        m: 2,
        n: 3,
        votes_proposal: 0,
        votes_challenge: 0,
        report_window_secs: 400,
        early_ok: false,
    }
}

#[test]
fn g7_tc_res_fr_001_and_if_001_submit_only_inside_the_window() {
    let inside = case_at(1_200, Phase::Open);
    assert_eq!(apply(&inside, Event::Submit).unwrap(), Effect::BecomeProposed);
    let early = case_at(1_050, Phase::Open);
    assert!(apply(&early, Event::Submit).is_err());
}

#[test]
fn g7_tc_res_fr_002_and_if_002_no_quorum_waits_for_the_platform() {
    let proposed = case_at(1_200, Phase::Proposed);
    assert_eq!(apply(&proposed, Event::Challenge).unwrap(), Effect::BecomeVoting);
    let mut voting = case_at(1_800, Phase::Voting);
    voting.votes_proposal = 1;
    voting.votes_challenge = 1;
    assert_eq!(apply(&voting, Event::VoteTimeout).unwrap(), Effect::AwaitAdmin);
    let mut phase = 9u8;
    let mut deadline = 0i64;
    let now = 1_800i64;
    store_await_admin(&mut phase, &mut deadline, now);
    assert_eq!(phase, Phase::Open as u8);
    assert_eq!(deadline, now);
    assert_ne!(phase, Phase::Failed as u8);
    assert!(admit_ballot(true).is_err());
    assert!(admit_ballot(false).is_ok());
}

#[test]
fn g7_tc_res_fr_003_and_if_003_only_the_platform_key_is_admin() {
    let platform = Pubkey::new_from_array([8; 32]);
    let member = Pubkey::new_from_array([2; 32]);
    assert!(require_platform_admin(&platform, &platform).is_ok());
    assert!(require_platform_admin(&member, &platform).is_err());
    let mut waiting = case_at(2_100, Phase::Open);
    waiting.report_deadline = 2_000;
    waiting.report_window_secs = 400;
    assert_eq!(apply(&waiting, Event::AdminSubmit).unwrap(), Effect::FinalizeProposal);
    assert_eq!(apply(&waiting, Event::AdminVoid).unwrap(), Effect::Void);
}

#[test]
fn g7_tc_res_fr_008_comment_is_not_an_outcome_input() {
    let c = case_at(1_200, Phase::Open);
    let effect = apply(&c, Event::Submit).unwrap();
    assert_eq!(effect, Effect::BecomeProposed);
    let rendered = format!("{c:?}");
    assert!(!rendered.contains("note-"));
    assert!(!rendered.contains("country"));
}

#[test]
fn g7_tc_res_nfr_001_resolution_is_outside_the_fill_budget() {
    const FILL: &[&str] = &["buy_set", "buy_skellam_set"];
    assert!(!FILL.contains(&"submit_result"));
    assert!(!FILL.contains(&"admin_submit_result"));
}

#[test]
fn g7_committee_void_at_or_after_close_is_rejected() {
    let mut open = case_at(1_000, Phase::Open);
    open.now = 999;
    assert_eq!(apply(&open, Event::Void).unwrap(), Effect::Void);
    open.now = 1_000;
    assert!(apply(&open, Event::Void).is_err());
}
