# Test Coverage Report

**Document ID:** TCR-CPM-001
**Version:** 1.1.0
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
| 1.0.0 | 2026-12-05 | QA Engineer | Case coverage versus execution coverage. |
| 1.1.0 | 2026-12-05 | QA Engineer | Execution counts after the later workspace-host run. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | QA Engineer | Draft | 2026-12-05 |
| Technical Reviewer | QA Lead | Pending |  |
| Approver | QA Lead | Pending |  |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| RTM-VER-CPM-001 | Requirements Verification Matrix | 1.2.0 |
| TER-CPM-001 | Test Execution Report | 1.2.0 |
| TEST-CPM-001 | Test Specification | 1.0.3 |
| PAC-CPM-001 | Product Acceptance Criteria | 1.0.2 |
| SEC-CPM-001 | Security Specification | 1.0.4 |

# 1. Introduction

Coverage of a requirement by a case is the fact recorded at Gate G5. Coverage by execution is the fact this phase had to add. The two numbers are different.

# 2. Case coverage

TEST-CPM-001 §11 and §12, confirmed by reading the 108 headings on 2026-12-05:

| Check | Result |
|---|---|
| Subsystem requirements with a case | 108 of 108 |
| Cases whose related-requirement field matches the heading | 108 of 108 |
| Cases with an expected result | 108 of 108 |
| Cases with named test data | 108 of 108 |
| Cases at priority High | 108 of 108 |
| Requirements with no case | 0 |

Template §22.4 items 1 through 4 stay as RTM-IMP-CPM-001 §7 states them. Item 5, requirements without verification coverage, is zero for case identifiers. Executed passes are 105 of 108.

# 3. Execution coverage

| Set | Specified | Executed | Passed |
|---|---|---|---|
| TEST-CPM-001 cases | 108 | 105 | 105 |
| SEC-001 through SEC-007 | 7 | 7 | 7 |
| PAC-CPM-001 rows | 59 | 58 | 58 |
| In-scope performance cases, TC-TRD-NFR-001 and TC-TRD-NFR-002 | 2 | 2 | 2 |

The 59 PAC rows are PAC-G-001 through PAC-G-008, PAC-FR-001 through PAC-FR-030, PAC-NFR-001 through PAC-NFR-012, and PAC-NUM-001 through PAC-NUM-009.

# 4. What a unit-test command does not cover

G6 worktree §13.2 lists passing crate tests. Those commands are not mapped, case by case, onto the expected results in TEST-CPM-001 §7. This report does not assign a fraction of the 108 to them. An unmapped pass is not partial execution of a case.

# 5. Unverified remainder

The unverified remainder is TC-TRD-FR-002, TC-TRD-IF-002, and TC-RES-FR-007, plus PAC-NFR-007. Every verification case is High. QA Lead acceptance is absent. Staging did not print `STAGING_OK`.
