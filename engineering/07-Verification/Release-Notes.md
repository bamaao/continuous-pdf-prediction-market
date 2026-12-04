# Release Notes

**Document ID:** REL-NOTE-CPM-001
**Version:** 1.0.0
**Status:** In Review
**Owner:** Release Engineer
**Author:** Release Engineer
**Reviewers:** QA Lead
**Created:** 2026-12-05
**Last Updated:** 2026-12-05

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-05 | Release Engineer | Notes for an unapproved candidate. No release tag. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Release Engineer | Draft | 2026-12-05 |
| Technical Reviewer | QA Lead | Pending |  |
| Approver | Release Authority | Pending |  |

These notes do not approve a release. Gate P9 has not passed.

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| REL-CPM-001 | Release Management | 1.0.0 |
| REL-BASE-CPM-001 | Release Baseline | 1.0.0 |
| DEF-CPM-001 | Defect Report | 1.0.0 |
| TER-CPM-001 | Test Execution Report | 1.0.0 |
| G7-CPM-001 | Gate G7 — Release Baseline Review | 1.0.0 |

# 1. Candidate identity

| Item | Value |
|---|---|
| Product | Continuous PDF prediction market |
| Package version | `0.1.0` in the workspace `Cargo.toml` and in the web and SDK packages |
| Commit | `b30f3ebfcb7e3b5845d9f3aee65a2acf2f0a7e45` |
| Branch | `master` |
| Tag | None |
| Release date | None. This document is dated 2026-12-05 and is not a release |
| Target environment | Not deployed by this phase |

The worktree at the time of writing also held uncommitted G6 1.7.0 text and the Phase 7 documents. Those files are not inside `b30f3eb`. A build of `b30f3eb` alone does not contain this note.

# 2. Intended contents

The candidate is the implementation Gate G6's worktree review described: wallet sign-in without a password account, listing and review, trading on the fast path, risk-capital quotes, Circle USDC custody, committee resolution, the market read model, and the notification heartbeat and inbox. Normative behavior remains the baselined SRS and SDS set. This note does not restate those rules.

# 3. Verification state

TEST-CPM-001 1.0.3 was not executed. 108 of 108 cases are Not Executed. Acceptance scenarios were not executed. Security controls SEC-001 through SEC-007 were not executed. The fill budget and the grid rule were not measured. Staging deployment was not run.

# 4. Upgrade and rollback

No previous release tag exists, so there is no prior release to upgrade from and no tagged binary to roll back to. OPS-RUN-CPM-001 states the procedure a later operator would use. This phase did not exercise it.

# 5. Open release blockers

DEF-G7-001 through DEF-G7-006. While they are open, this candidate is not a release.
