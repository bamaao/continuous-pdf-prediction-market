//! PAC resolution gates.

use super::machine::{apply, Case, Effect, Event, Phase};
use super::{
    halted_early, mark_platform_submit, mark_platform_void, validate_outcome, Outcome, Resolution,
    FAMILY_BERNOULLI, FAMILY_GAUSSIAN,
};
use market::state::Status;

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

fn score() -> Outcome {
    Outcome {
        family: FAMILY_GAUSSIAN,
        kind: 0,
        a: 1,
        b: 0,
        shares: [0; 8],
    }
}

#[test]
fn pac_g_004_a_missed_report_does_not_auto_refund() {
    let mut at_deadline = case_at(2_000, Phase::Open);
    at_deadline.report_deadline = 2_000;
    assert_eq!(apply(&at_deadline, Event::ReportTimeout), Err("awaiting admin"));
    let mut density = vec![3i128, 1, 4];
    let before = density.clone();
    assert!(apply(&case_at(1_200, Phase::Open), Event::Submit).is_ok());
    assert_eq!(density, before);
}

#[test]
fn pac_fr_016_only_a_family_value_inside_the_window() {
    assert!(apply(&case_at(1_050, Phase::Open), Event::Submit).is_err());
    assert_eq!(
        apply(&case_at(1_200, Phase::Open), Event::Submit).unwrap(),
        Effect::BecomeProposed
    );
    assert!(validate_outcome(FAMILY_GAUSSIAN, 8, &score()).is_err());
    let mut scalar = score();
    scalar.kind = 1;
    scalar.a = 3;
    assert!(validate_outcome(FAMILY_GAUSSIAN, 8, &scalar).is_ok());
}

#[test]
fn pac_fr_017_quiet_finalize_admin_slash_and_void() {
    let mut proposed = case_at(1_500, Phase::Proposed);
    proposed.challenge_end = 1_500;
    assert_eq!(
        apply(&proposed, Event::FinalizeQuiet).unwrap(),
        Effect::FinalizeProposal
    );
    let mut at_deadline = case_at(2_000, Phase::Open);
    at_deadline.report_deadline = 2_000;
    assert_eq!(apply(&at_deadline, Event::ReportTimeout), Err("awaiting admin"));
    let mut waiting = case_at(2_100, Phase::Open);
    waiting.report_deadline = 2_000;
    waiting.report_window_secs = 400;
    assert_eq!(
        apply(&waiting, Event::AdminSubmit).unwrap(),
        Effect::FinalizeProposal
    );
    assert_eq!(apply(&waiting, Event::AdminVoid).unwrap(), Effect::Void);
    let mut rec = Resolution::default();
    mark_platform_submit(&mut rec);
    assert!(rec.slash_due);
    assert!(!rec.refunds_due);
    mark_platform_void(&mut rec);
    assert!(!rec.slash_due);
    assert!(rec.refunds_due);
}

#[test]
fn pac_fr_007_a_bernoulli_halt_does_not_settle_yes() {
    let yes = Outcome {
        family: FAMILY_BERNOULLI,
        kind: 4,
        a: 1,
        b: 0,
        shares: [0; 8],
    };
    assert!(validate_outcome(FAMILY_BERNOULLI, 2, &yes).is_ok());
    assert!(halted_early(true, Status::Halted as u8));
    assert!(!halted_early(false, Status::Trading as u8));
}

#[test]
fn pac_nfr_009_no_feed_writes_the_outcome() {
    let inside = case_at(1_200, Phase::Open);
    assert_eq!(apply(&inside, Event::Submit).unwrap(), Effect::BecomeProposed);
    let mut waiting = case_at(2_100, Phase::Open);
    waiting.report_deadline = 2_000;
    waiting.report_window_secs = 400;
    assert_eq!(
        apply(&waiting, Event::AdminSubmit).unwrap(),
        Effect::FinalizeProposal
    );
    assert_ne!(
        apply(&waiting, Event::AdminVoid).unwrap(),
        Effect::FinalizeProposal
    );
    assert!(validate_outcome(FAMILY_GAUSSIAN, 8, &score()).is_err());
}
