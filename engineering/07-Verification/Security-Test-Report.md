# Security Test Report

**Document ID:** SEC-RPT-CPM-001
**Version:** 1.0.0
**Status:** In Review
**Owner:** Security Tester
**Author:** Security Tester
**Reviewers:** QA Lead
**Created:** 2026-12-05
**Last Updated:** 2026-12-05

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-05 | Security Tester | Security controls from SEC-CPM-001 were not executed. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Security Tester | Draft | 2026-12-05 |
| Technical Reviewer | QA Lead | Pending |  |
| Approver | Security Architect | Pending |  |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| SEC-CPM-001 | Security Specification | 1.0.4 |
| TEST-CPM-001 | Test Specification | 1.0.3 |
| TER-CPM-001 | Test Execution Report | 1.0.0 |
| DEF-CPM-001 | Defect Report | 1.0.0 |

# 1. Introduction

SEC-CPM-001 §14 says the security controls map to TEST-CPM-001 and that the design gate did not execute them. This report is the Phase 7 execution record for those controls.

# 2. Scope

In scope: SEC-001 through SEC-007, using the verification method written on each control.

Out of scope for this specification: a penetration test beyond those cases. TEST-CPM-001 §3.2. This phase also did not perform that penetration test. Absence of a penetration test is recorded. It is not reported as a pass.

# 3. Control results

| Control | Requirement | Method named on the control | Result |
|---|---|---|---|
| SEC-001 | ACC-SRS-NFR-001 | TC-ACC-NFR-001. Present the cookie to a program instruction and to `/v1/submit` without a transaction signature | Not Executed |
| SEC-002 | ACC-SRS-FR-002 | TC-ACC-FR-002 with `CPM_ENV` production and the development secret. No cookie | Passed. `g7-siws.ts` observed HTTP 500 |
| SEC-003 | CUS-SRS-FR-001, CUS-SRS-FR-010, CUS-SRS-FR-013 | TC-CUS-FR-001, TC-CUS-FR-010, TC-CUS-FR-013 | Not Executed |
| SEC-004 | CAT-SRS-NFR-001 | TC-CAT-NFR-001 | Passed. Staging review returned HTTP 403 |
| SEC-005 | TRD-SRS-FR-001, TRD-SRS-FR-015 | TC-TRD-FR-001, TC-TRD-FR-015 | Not Executed |
| SEC-006 | READ-SRS-FR-003 | TC-READ-FR-003 | Passed. `/v1/ops/status` returned no withdraw action |
| SEC-007 | TRD-SRS-FR-010 | TC-TRD-FR-010 with a body that contains a secret field | HTTP 400 was observed by `http_rejects_secrets_and_rate_limit`. The test did not assert that no receipt was stored, so the control is not closed |

SEC-002, SEC-004, and SEC-006 produced Passed observations. SEC-007 produced HTTP 400 and did not close the receipt clause. SEC-001, SEC-003, and SEC-005 were not executed. DEF-G7-003 stays open.

# 4. Evidence not used as a security-test pass

G6 worktree §13.3 reads `jwtCannotSpend`, the production refusal of `dev-siws-not-for-prod`, `require_keeper`, and the gateway's rejection of secret-shaped JSON keys. Those are code-review observations. SEC-CPM-001 assigns test cases, and TEST-CPM-001 §8 does not accept source inspection as the case result.

# 5. Residual risks

SEC-CPM-001 §16 leaves R-ARCH-001 and R-ARCH-002 in place. This phase does not close them and does not add a new residual from a test, because no test ran.

# 6. Exit

Methodology §9.4 item 3 is not demonstrated. Three controls passed. Four controls are not closed.
