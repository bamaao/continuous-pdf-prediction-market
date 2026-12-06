# Release Notes

**Document ID:** REL-NOTE-CPM-001
**Version:** 1.1.0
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
| 1.1.0 | 2026-12-05 | Release Engineer | Verification counts after the later workspace-host run. Still not a release. |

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
| DEF-CPM-001 | Defect Report | 1.1.0 |
| TER-CPM-001 | Test Execution Report | 1.2.0 |
| G7-CPM-001 | Gate G7 — Release Baseline Review | 1.3.0 |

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

G6 1.7.0 and this note are in commit `0edea3e`. They are not inside `b30f3eb`. A build of `b30f3eb` alone does not contain this note.

# 2. Intended contents

The candidate is the implementation Gate G6's worktree review described: wallet sign-in without a password account, listing and review, trading on the fast path, risk-capital quotes, Circle USDC custody, committee resolution, the market read model, and the notification heartbeat and inbox. Normative behavior remains the baselined SRS and SDS set. This note does not restate those rules.

# 3. Verification state

105 of 108 TEST-CPM-001 cases passed on the workspace host. TC-TRD-FR-002, TC-TRD-IF-002, and TC-RES-FR-007 were not executed. 58 of 59 acceptance rows passed. PAC-NFR-007 was not run. SEC-001 through SEC-007 have results. The grid rule passed. The fill sample is 6.37µs over 20 calls on n=256 in a debug profile. The staging script ran under WSL, stopped because `deploy/runtime.env` is missing, and did not print `STAGING_OK`.

# 4. Upgrade and rollback

No previous release tag exists, so there is no prior release to upgrade from and no tagged binary to roll back to. OPS-RUN-CPM-001 states the procedure a later operator would use. This phase did not exercise it.

# 5. Open release blockers

DEF-G7-001, DEF-G7-002, DEF-G7-005, and DEF-G7-006 stay open. DEF-G7-003 and DEF-G7-004 are closed on this host. This candidate is not a release. Gate P9 stays FAIL.
