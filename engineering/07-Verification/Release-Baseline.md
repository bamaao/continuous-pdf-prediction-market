# Release Baseline

**Document ID:** REL-BASE-CPM-001
**Version:** 1.5.0
**Status:** In Review
**Owner:** Release Engineer
**Author:** Release Engineer
**Reviewers:** QA Lead
**Created:** 2026-12-05
**Last Updated:** 2026-12-06

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-05 | Release Engineer | Names the collection a release baseline would pin. The baseline is not established. |
| 1.1.0 | 2026-12-05 | Release Engineer | Points at the later verification versions. The baseline is still not established. |
| 1.2.0 | 2026-12-05 | Independent reviewer | Points at G7-CPM-001 1.4.0. The baseline is still not established. |
| 1.3.0 | 2026-12-06 | Independent reviewer | Points at G7-CPM-001 1.7.0. The baseline is still not established. |
| 1.4.0 | 2026-12-06 | Independent reviewer | Points at G7-CPM-001 1.9.0. The baseline is still not established. |
| 1.5.0 | 2026-12-06 | Release Engineer | Points at the genesis build, the PASS journeys, and runbook 1.3.0. Approvals are still absent. The baseline is still not established. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Release Engineer | Draft | 2026-12-05 |
| Technical Reviewer | QA Lead | Pending |  |
| Approver | Release Authority | Pending |  |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| ENG-METH-STD-001 | Product-to-Engineering Development Methodology & Documentation Standard | 1.1.0 |
| ENG-WF-STD-001 | Engineering Workflow & AI Agent Orchestration Standard | current |
| G7-CPM-001 | Gate G7 — Release Baseline Review | 1.9.0 |
| REL-NOTE-CPM-001 | Release Notes | 1.0.0 |

# 1. Decision

Baseline G7 is **not established**.

Gate P9 is **FAIL**. The reasons are G7-CPM-001. This file lists the artifacts that were reviewed so a later passing review can pin versions without reconstructing the set.

# 2. Candidate revision

| Item | Value |
|---|---|
| Commit under discussion | `8cb7ac1`. G6 1.7.0 in that commit establishes baseline G6 at `b30f3eb` |
| Worktree | Dirty. The program, service, and g7 test edits are not in `8cb7ac1` |
| Git tag | None |

A baseline pins one revision. This candidate is not that revision until the establishing G6 record and the verification evidence are in the commit a reviewer signs.

# 3. Documents in the candidate collection

Versions below are the texts current on 2026-12-06. Inclusion in this table is not approval.

| Document ID | Title | Version read | Baseline state before this gate |
|---|---|---|---|
| PRD-CPM-001 | PRD | 1.0.2 | Baselined at G1 |
| BR-CPM-001 | Business Rules | 1.0.2 | Baselined at G1 |
| UC-CPM-001 | Use Case Specification | 1.0.2 | Baselined at G1 |
| UJ-CPM-001 | User Journey | 1.0.1 | Baselined at G1 |
| PAC-CPM-001 | Product Acceptance Criteria | 1.0.2 | Baselined at G1 |
| G5-CPM-001 | Design Baseline Review | 1.9.0 | Established, as cited by G6 worktree 1.7.0 |
| TEST-CPM-001 | Test Specification | 1.0.4 | Baselined at G5. 1.0.4 records actual results for three cases. The other status fields remain Not Executed |
| SEC-CPM-001 | Security Specification | 1.0.4 | Baselined at G5 |
| API-CPM-001 | API Specification | 1.0.4 | Pinned by G5 1.9.0, as cited by G6 worktree 1.7.0 |
| RTM-IMP-CPM-001 | Implementation Traceability Matrix | 1.0.2 | In Review |
| RTM-VER-CPM-001 | Requirements Verification Matrix | 1.3.0 | In Review. 108 Passed, 0 Not Executed |
| TER-CPM-001 | Test Execution Report | 1.2.0 | In Review |
| TCR-CPM-001 | Test Coverage Report | 1.1.0 | In Review |
| SEC-RPT-CPM-001 | Security Test Report | 1.1.0 | In Review |
| PERF-RPT-CPM-001 | Performance Test Report | 1.1.0 | In Review |
| DEF-CPM-001 | Defect Report | 1.8.0 | In Review. No open release-blocking row. Approvals unsigned |
| REL-NOTE-CPM-001 | Release Notes | 1.1.0 | In Review |
| OPS-RUN-CPM-001 | Deployment and Operations Runbook | 1.3.0 | In Review. §1.3, §8, and §9 agree |
| OPS-ARCH-CPM-001 | Operations Architecture Specification | 1.0.2 | Baselined at G3 |
| ENV-SPEC-CPM-001 | Environment Specification | 1.0.2 | Baselined at G3 |

Product document versions in this table are the pins in G1-CPM-001 and G2-CPM-001. This phase did not re-open those files to edit them.

# 4. What establishing the baseline would require

1. The commit that contains this file is clean, so DEF-G7-007 stays closed.
2. QA Lead acceptance of the test results.
3. Release Authority or Product Owner approval.
4. A review that is not the session that wrote the execution records, as workflow §5.4 states. This session does not supply that approval.

Until those exist, downstream work does not treat a release as approved.
