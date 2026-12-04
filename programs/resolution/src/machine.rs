//! Pure resolution state machine (FR-RES-02, FR-RES-03). No Session. No auto-oracle.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Open = 0,
    Proposed = 1,
    Voting = 2,
    Finalized = 3,
    Failed = 4,
    Voided = 5,
}

impl Phase {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Open),
            1 => Some(Self::Proposed),
            2 => Some(Self::Voting),
            3 => Some(Self::Finalized),
            4 => Some(Self::Failed),
            5 => Some(Self::Voided),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    pub phase: Phase,
    pub now: i64,
    pub close_ts: i64,
    pub report_open_ts: i64,
    pub report_deadline: i64,
    pub challenge_end: i64,
    pub vote_end: i64,
    pub extensions: u8,
    pub m: u8,
    pub n: u8,
    pub votes_proposal: u8,
    pub votes_challenge: u8,
    /// Length of the committee report window. After `report_deadline`, the platform has one
    /// more window; then a missed report fails closed into a refund.
    pub report_window_secs: i64,
    /// Bernoulli: if the defined event occurs before `close_ts`, VOID (refund), do not settle YES.
    pub early_ok: bool,
}

fn grace_end(case: &Case) -> i64 {
    case.report_deadline
        .saturating_add(case.report_window_secs.max(0))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Submit,
    Challenge,
    VotePassProposal,
    VotePassChallenge,
    FinalizeQuiet,
    VoteTimeout,
    ReportTimeout,
    Void,
    /// Super-admin after `report_deadline`: write $x^*$ and slash the committee bond.
    AdminSubmit,
    /// Super-admin after `report_deadline`: VOID, return the committee bond.
    AdminVoid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    BecomeProposed,
    BecomeVoting,
    FinalizeProposal,
    FinalizeChallenge,
    ExtendOnce,
    Fail,
    Void,
    /// Vote timed out with no side at M. Hand the case to the platform admin.
    AwaitAdmin,
}

pub fn apply(case: &Case, ev: Event) -> Result<Effect, &'static str> {
    if matches!(case.phase, Phase::Finalized | Phase::Failed | Phase::Voided) {
        return Err("terminal");
    }
    match ev {
        Event::Submit => {
            if case.now < case.close_ts {
                return Err("market still open");
            }
            if case.now < case.report_open_ts {
                return Err("report window not open");
            }
            if case.now >= case.report_deadline {
                return Err("report window closed");
            }
            if case.phase != Phase::Open {
                return Err("cannot submit");
            }
            Ok(Effect::BecomeProposed)
        }
        Event::Challenge => {
            if case.phase != Phase::Proposed {
                return Err("no proposal");
            }
            if case.now >= case.challenge_end {
                return Err("challenge window closed");
            }
            Ok(Effect::BecomeVoting)
        }
        Event::FinalizeQuiet => {
            if case.phase != Phase::Proposed {
                return Err("not proposed");
            }
            if case.now < case.challenge_end {
                return Err("challenge window still open");
            }
            Ok(Effect::FinalizeProposal)
        }
        Event::VotePassProposal => {
            if case.phase != Phase::Voting {
                return Err("not voting");
            }
            if case.votes_proposal < case.m {
                return Err("below M");
            }
            Ok(Effect::FinalizeProposal)
        }
        Event::VotePassChallenge => {
            if case.phase != Phase::Voting {
                return Err("not voting");
            }
            if case.votes_challenge < case.m {
                return Err("below M");
            }
            Ok(Effect::FinalizeChallenge)
        }
        Event::VoteTimeout => {
            if case.phase != Phase::Voting {
                return Err("not voting");
            }
            if case.now < case.vote_end {
                return Err("vote still open");
            }
            if case.votes_proposal >= case.m {
                return Ok(Effect::FinalizeProposal);
            }
            if case.votes_challenge >= case.m {
                return Ok(Effect::FinalizeChallenge);
            }
            // No quorum: committee disagreed. Platform admin chooses x* (slash) or VOID (refund).
            Ok(Effect::AwaitAdmin)
        }
        Event::ReportTimeout => {
            if case.phase != Phase::Open {
                return Err("not open");
            }
            if case.now < case.report_deadline {
                return Err("report window still open");
            }
            if case.now < grace_end(case) {
                return Err("awaiting admin");
            }
            Ok(Effect::Fail)
        }
        Event::Void => {
            if case.phase != Phase::Open {
                return Err("cannot void");
            }
            // Committee VOID only while trading is still open. After close_ts, admin VOIDs.
            if case.now >= case.close_ts {
                return Err("void only before close");
            }
            Ok(Effect::Void)
        }
        Event::AdminSubmit => {
            if case.phase != Phase::Open {
                return Err("not open");
            }
            if case.now < case.report_deadline {
                return Err("report window still open");
            }
            if case.now >= grace_end(case) {
                return Err("admin grace closed");
            }
            Ok(Effect::FinalizeProposal)
        }
        Event::AdminVoid => {
            if case.phase != Phase::Open {
                return Err("not open");
            }
            if case.now < case.report_deadline {
                return Err("report window still open");
            }
            if case.now >= grace_end(case) {
                return Err("admin grace closed");
            }
            Ok(Effect::Void)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Case {
        Case {
            phase: Phase::Open,
            now: 100,
            close_ts: 90,
            report_open_ts: 90,
            report_deadline: 200,
            challenge_end: 150,
            vote_end: 180,
            extensions: 0,
            m: 2,
            n: 3,
            votes_proposal: 0,
            votes_challenge: 0,
            report_window_secs: 50,
            early_ok: false,
        }
    }

    #[test]
    fn only_submit_result_starts_x() {
        let mut c = base();
        c.now = 80;
        assert_eq!(apply(&c, Event::Submit), Err("market still open"));
        c.now = 100;
        assert_eq!(apply(&c, Event::Submit), Ok(Effect::BecomeProposed));
    }

    #[test]
    fn submit_waits_for_report_open() {
        let mut c = base();
        c.report_open_ts = 150;
        c.now = 100;
        assert_eq!(apply(&c, Event::Submit), Err("report window not open"));
        c.now = 150;
        assert_eq!(apply(&c, Event::Submit), Ok(Effect::BecomeProposed));
        c.early_ok = true;
        c.now = 80;
        assert_eq!(apply(&c, Event::Submit), Err("market still open"));
    }

    #[test]
    fn quiet_finalize_after_challenge_window() {
        let mut c = base();
        c.phase = Phase::Proposed;
        c.now = 140;
        assert_eq!(
            apply(&c, Event::FinalizeQuiet),
            Err("challenge window still open")
        );
        c.now = 150;
        assert_eq!(
            apply(&c, Event::FinalizeQuiet),
            Ok(Effect::FinalizeProposal)
        );
    }

    #[test]
    fn challenge_then_m_of_n() {
        let mut c = base();
        c.phase = Phase::Proposed;
        c.now = 120;
        assert_eq!(apply(&c, Event::Challenge), Ok(Effect::BecomeVoting));
        c.phase = Phase::Voting;
        c.votes_proposal = 2;
        assert_eq!(
            apply(&c, Event::VotePassProposal),
            Ok(Effect::FinalizeProposal)
        );
    }

    #[test]
    fn failed_vote_waits_for_admin() {
        let mut c = base();
        c.phase = Phase::Voting;
        c.now = 180;
        c.votes_proposal = 1;
        c.votes_challenge = 1;
        assert_eq!(apply(&c, Event::VoteTimeout), Ok(Effect::AwaitAdmin));
    }

    #[test]
    fn terminal_rejects_new_submit() {
        let mut c = base();
        c.phase = Phase::Finalized;
        assert_eq!(apply(&c, Event::Submit), Err("terminal"));
        c.phase = Phase::Failed;
        assert_eq!(apply(&c, Event::Challenge), Err("terminal"));
    }

    #[test]
    fn missed_report_waits_for_admin() {
        let mut c = base();
        c.now = 150;
        assert_eq!(
            apply(&c, Event::ReportTimeout),
            Err("report window still open")
        );
        c.now = 200;
        assert_eq!(apply(&c, Event::ReportTimeout), Err("awaiting admin"));
        assert_eq!(apply(&c, Event::Submit), Err("report window closed"));
        assert_eq!(apply(&c, Event::Void), Err("void only before close"));
        assert_eq!(apply(&c, Event::AdminSubmit), Ok(Effect::FinalizeProposal));
        assert_eq!(apply(&c, Event::AdminVoid), Ok(Effect::Void));
        c.now = 250;
        assert_eq!(apply(&c, Event::AdminSubmit), Err("admin grace closed"));
        assert_eq!(apply(&c, Event::AdminVoid), Err("admin grace closed"));
        assert_eq!(apply(&c, Event::ReportTimeout), Ok(Effect::Fail));
    }

    #[test]
    fn early_resolve_voids_before_close_not_submit() {
        let mut c = base();
        c.now = 80;
        c.early_ok = true;
        assert_eq!(apply(&c, Event::Submit), Err("market still open"));
        assert_eq!(apply(&c, Event::Void), Ok(Effect::Void));
        c.early_ok = false;
        assert_eq!(apply(&c, Event::Void), Ok(Effect::Void));
    }

    #[test]
    fn void_only_before_close() {
        let mut c = base();
        c.now = 80;
        assert_eq!(apply(&c, Event::Void), Ok(Effect::Void));
        c.now = 90;
        assert_eq!(apply(&c, Event::Void), Err("void only before close"));
        c.now = 100;
        assert_eq!(apply(&c, Event::Void), Err("void only before close"));
    }

    #[test]
    fn void_rejected_outside_open() {
        let mut c = base();
        c.now = 100;
        c.phase = Phase::Proposed;
        assert_eq!(apply(&c, Event::Void), Err("cannot void"));
        c.phase = Phase::Voting;
        assert_eq!(apply(&c, Event::Void), Err("cannot void"));
    }
}
