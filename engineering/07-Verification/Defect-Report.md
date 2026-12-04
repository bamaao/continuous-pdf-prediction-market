# Defect Report

**Document ID:** DEF-CPM-001
**Version:** 1.0.0
**Status:** In Review
**Owner:** QA Engineer
**Author:** QA Engineer
**Reviewers:** QA Lead
**Created:** 2026-12-05
**Last Updated:** 2026-12-05

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-05 | QA Engineer | Release-blocking gaps from the Phase 7 record. No failed case, because no case ran. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | QA Engineer | Draft | 2026-12-05 |
| Technical Reviewer | QA Lead | Pending |  |
| Approver | Release Authority | Pending |  |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| TER-CPM-001 | Test Execution Report | 1.0.0 |
| SEC-RPT-CPM-001 | Security Test Report | 1.0.0 |
| PERF-RPT-CPM-001 | Performance Test Report | 1.0.0 |
| TEST-CPM-001 | Test Specification | 1.0.3 |
| G7-CPM-001 | Gate G7 — Release Baseline Review | 1.0.0 |

# 1. Introduction

A defect in this report is a release blocker named by methodology §9.4 or by TEST-CPM-001 §12. A product failure would be a case whose actual result missed its expected result. No such comparison was made.

# 2. Open defects

| ID | Severity | Status | §9.4 item | Statement | Required correction |
|---|---|---|---|---|---|
| DEF-G7-001 | Release-blocking | Open | 13, and the input to the phase | Committed G6-CPM-001 is 1.6.0. That decision says baseline G6 is not established and Phase 7 does not start. G6 1.7.0, which establishes the implementation baseline at `b30f3eb`, is an uncommitted worktree change | Commit the establishing review on the revision it pins, then have an independent reviewer confirm that `HEAD` contains it |
| DEF-G7-002 | Release-blocking | Open | 1, 2, 6 | All 108 High cases in TEST-CPM-001 are Not Executed. The exit rule requires every case executed and Passed | Run the case steps on the environment in TEST-CPM-001 §5 and record actual results |
| DEF-G7-003 | Release-blocking | Open | 3 | SEC-001 through SEC-007 were not executed | Run the verification method written on each control |
| DEF-G7-004 | Release-blocking | Open | 4 | TC-TRD-NFR-001 and TC-TRD-NFR-002 were not measured. The durability-drill record table is empty | Measure the two in-scope cases. Record a drill row only when that drill is part of the release claim |
| DEF-G7-005 | Release-blocking | Open | 5 | None of the 59 PAC-CPM-001 rows was executed | Execute the acceptance scenarios and record the observations |
| DEF-G7-006 | Release-blocking | Open | 8, 10 | `scripts/deploy-staging.sh` and `scripts/staging-on-server.sh` were not run for this phase. No target showed `STAGING_OK` or `/ops` | Run the staging procedure on a Linux host and record the health results, including the operations view the baseline already defines |

# 3. What is not in this list

No Failed status was produced. Closing these items requires execution evidence. A sentence that the source looks correct does not close them.

G6 observations A-G6-010 through A-G6-015 stay observations. This report does not promote them to defects.

# 4. Counts

| State | Count |
|---|---|
| Open, release-blocking | 6 |
| Closed | 0 |
| Product failures from a case | 0 |

TER-CPM-001 1.1.0 records 25 passed cases. That run does not close these six defects. Each defect stays open until its required correction is finished.
