# Security Test Report

**Document ID:** SEC-RPT-CPM-001
**Version:** 1.1.0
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
| 1.1.0 | 2026-12-05 | Security Tester | Records the workspace-host results for SEC-001, SEC-003, SEC-005, and SEC-007. |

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
| SEC-001 | ACC-SRS-NFR-001 | TC-ACC-NFR-001. Present the cookie to a program instruction and to `/v1/submit` without a transaction signature | Passed for `/v1/submit`. `g7_tc_acc_nfr_001_and_sec_007_unsigned_or_secret_stores_no_receipt` sent `cpm_jwt` with an empty signature list, got HTTP 400, and found no receipt file. Programs do not read that cookie, so the cookie was not a transaction signer |
| SEC-002 | ACC-SRS-FR-002 | TC-ACC-FR-002 with `CPM_ENV` production and the development secret. No cookie | Passed. `g7-siws.ts` observed HTTP 500 |
| SEC-003 | CUS-SRS-FR-001, CUS-SRS-FR-010, CUS-SRS-FR-013 | TC-CUS-FR-001, TC-CUS-FR-010, TC-CUS-FR-013 | Passed. Owner match debits available balance. A stranger is `NotOwner`. Circle USDC is accepted and another mint is rejected. `POST /v1/ops/withdraw` is not HTTP 200 |
| SEC-004 | CAT-SRS-NFR-001 | TC-CAT-NFR-001 | Passed. Staging review returned HTTP 403 |
| SEC-005 | TRD-SRS-FR-001, TRD-SRS-FR-015 | TC-TRD-FR-001, TC-TRD-FR-015 | Passed. A live session can buy and cannot use a non-trade bit. `admit_checkpoint` rejects a non-keeper and a book that is not delegated. Withdraw still requires the vault owner |
| SEC-006 | READ-SRS-FR-003 | TC-READ-FR-003 | Passed. `/v1/ops/status` returned no withdraw action |
| SEC-007 | TRD-SRS-FR-010 | TC-TRD-FR-010 with a body that contains a secret field | Passed. The same gateway test got HTTP 400 for a secret field and for an unsigned submit. Both receipt keys were absent and the receipt directory stayed empty |

SEC-001 through SEC-007 now have a workspace-host observation. SEC-001 did not deliver the cookie to a program instruction, because the programs do not read `cpm_jwt`. The submit half rejected it and stored nothing. DEF-G7-003 is closed for that host. QA Lead acceptance is still absent.

# 4. Evidence not used as a security-test pass

G6 worktree §13.3 reads `jwtCannotSpend`, the production refusal of `dev-siws-not-for-prod`, `require_keeper`, and the gateway's rejection of secret-shaped JSON keys. Those are code-review observations. SEC-CPM-001 assigns test cases, and TEST-CPM-001 §8 does not accept source inspection as the case result.

# 5. Residual risks

SEC-CPM-001 §16 leaves R-ARCH-001 and R-ARCH-002 in place. This phase does not close them. The workspace-host controls did not add a new residual.

# 6. Exit

Methodology §9.4 item 3 has workspace-host results for all seven controls. This report does not accept them as the QA Lead.
