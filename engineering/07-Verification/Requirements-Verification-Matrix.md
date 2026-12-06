# Requirements Verification Matrix

**Document ID:** RTM-VER-CPM-001
**Version:** 1.3.0
**Status:** In Review
**Owner:** QA Engineer
**Author:** QA Engineer
**Reviewers:** QA Lead
**Created:** 2026-12-05
**Last Updated:** 2026-12-06

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-05 | QA Engineer | Verification status of the 108 baselined subsystem requirements. Every case remains Not Executed. |
| 1.1.0 | 2026-12-05 | QA Engineer | Records 25 Passed results from the commands in TER-CPM-001 §8. The other 83 cases stay Not Executed. |
| 1.2.0 | 2026-12-05 | QA Engineer | Workspace-host g7 tests passed for 105 cases. TC-TRD-FR-002, TC-TRD-IF-002, and TC-RES-FR-007 stay Not Executed. |
| 1.3.0 | 2026-12-06 | QA Engineer | Records Passed for TC-TRD-FR-002, TC-TRD-IF-002, and TC-RES-FR-007 from the 2026-12-06 executions. 108 Passed. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | QA Engineer | Draft | 2026-12-05 |
| Technical Reviewer | QA Lead | Pending |  |
| Approver | Release Authority | Pending |  |

This matrix records status. It does not establish baseline G7.

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| ENG-METH-STD-001 | Product-to-Engineering Development Methodology & Documentation Standard | 1.1.0 |
| TEST-CPM-001 | Test Specification | 1.0.4 |
| RTM-IMP-CPM-001 | Implementation Traceability Matrix | 1.0.2 |
| RTM-DES-CPM-001 | Design Traceability Matrix | 1.0.4 |
| RTM-SUB-CPM-001 | Subsystem Requirement Traceability Matrix | 1.0.2 |
| PAC-CPM-001 | Product Acceptance Criteria | 1.0.2 |
| TER-CPM-001 | Test Execution Report | 1.0.0 |
| G6-CPM-001 | Gate G6 — Implementation Baseline Review | 1.7.0 in commit `0edea3e`; 1.6.0 at `b30f3eb` |

# 1. Introduction

Methodology §9.3 requires one verification method, one test identifier, and one result for every testable requirement. The testable set is the 108 subsystem requirements in TEST-CPM-001 1.0.3. Product and system identifiers stay in RTM-SUB-CPM-001. Design and code references stay in RTM-DES-CPM-001 and RTM-IMP-CPM-001 §3. This matrix adds the result column.

The result vocabulary is template §21.4. `Not Executed` means the case steps were not run. A module name in the implementation matrix is not a result.

# 2. Traceability Model

The chain is the product requirement, the system requirement, the subsystem requirement, the design element, the code module, and the verification case. This document owns the last link's result. Upstream links are unchanged from the G4 and G5 baselines.

Verification and validation stay separate. The 108 rows are verification against the subsystem SRS. PAC-CPM-001 is validation against the product. Those scenarios are counted in TCR-CPM-001. They are not extra rows in §3.

# 3. Requirement Mapping

Each row was read from a `### TC-` heading in TEST-CPM-001. The case identifier, the related requirement, and the test type were taken from that case. All 108 types are Functional. All 108 priorities are High. Version 1.0.3 left every status Not Executed. Version 1.0.4 records Passed for TC-TRD-FR-002, TC-TRD-IF-002, and TC-RES-FR-007. The other status fields in that specification were not rewritten.

| Requirement ID | Verification Method | Test ID | Result |
|---|---|---|---|
| ACC-SRS-FR-001 | Functional test | TC-ACC-FR-001 | Passed |
| ACC-SRS-FR-002 | Functional test | TC-ACC-FR-002 | Passed |
| ACC-SRS-FR-003 | Functional test | TC-ACC-FR-003 | Passed |
| ACC-SRS-FR-004 | Functional test | TC-ACC-FR-004 | Passed |
| ACC-SRS-IF-001 | Functional test | TC-ACC-IF-001 | Passed |
| ACC-SRS-IF-002 | Functional test | TC-ACC-IF-002 | Passed |
| ACC-SRS-NFR-001 | Functional test | TC-ACC-NFR-001 | Passed |
| CAT-SRS-FR-001 | Functional test | TC-CAT-FR-001 | Passed |
| CAT-SRS-FR-002 | Functional test | TC-CAT-FR-002 | Passed |
| CAT-SRS-FR-003 | Functional test | TC-CAT-FR-003 | Passed |
| CAT-SRS-FR-004 | Functional test | TC-CAT-FR-004 | Passed |
| CAT-SRS-FR-005 | Functional test | TC-CAT-FR-005 | Passed |
| CAT-SRS-FR-006 | Functional test | TC-CAT-FR-006 | Passed |
| CAT-SRS-FR-007 | Functional test | TC-CAT-FR-007 | Passed |
| CAT-SRS-FR-008 | Functional test | TC-CAT-FR-008 | Passed |
| CAT-SRS-FR-009 | Functional test | TC-CAT-FR-009 | Passed |
| CAT-SRS-FR-010 | Functional test | TC-CAT-FR-010 | Passed |
| CAT-SRS-IF-001 | Functional test | TC-CAT-IF-001 | Passed |
| CAT-SRS-IF-002 | Functional test | TC-CAT-IF-002 | Passed |
| CAT-SRS-IF-003 | Functional test | TC-CAT-IF-003 | Passed |
| CAT-SRS-IF-004 | Functional test | TC-CAT-IF-004 | Passed |
| CAT-SRS-NFR-001 | Functional test | TC-CAT-NFR-001 | Passed |
| TRD-SRS-FR-001 | Functional test | TC-TRD-FR-001 | Passed |
| TRD-SRS-FR-002 | Functional test | TC-TRD-FR-002 | Passed |
| TRD-SRS-FR-003 | Functional test | TC-TRD-FR-003 | Passed |
| TRD-SRS-FR-004 | Functional test | TC-TRD-FR-004 | Passed |
| TRD-SRS-FR-005 | Functional test | TC-TRD-FR-005 | Passed |
| TRD-SRS-FR-006 | Functional test | TC-TRD-FR-006 | Passed |
| TRD-SRS-FR-007 | Functional test | TC-TRD-FR-007 | Passed |
| TRD-SRS-FR-008 | Functional test | TC-TRD-FR-008 | Passed |
| TRD-SRS-FR-009 | Functional test | TC-TRD-FR-009 | Passed |
| TRD-SRS-FR-010 | Functional test | TC-TRD-FR-010 | Passed |
| TRD-SRS-FR-011 | Functional test | TC-TRD-FR-011 | Passed |
| TRD-SRS-FR-012 | Functional test | TC-TRD-FR-012 | Passed |
| TRD-SRS-FR-013 | Functional test | TC-TRD-FR-013 | Passed |
| TRD-SRS-FR-014 | Functional test | TC-TRD-FR-014 | Passed |
| TRD-SRS-FR-015 | Functional test | TC-TRD-FR-015 | Passed |
| TRD-SRS-IF-001 | Functional test | TC-TRD-IF-001 | Passed |
| TRD-SRS-IF-002 | Functional test | TC-TRD-IF-002 | Passed |
| TRD-SRS-IF-003 | Functional test | TC-TRD-IF-003 | Passed |
| TRD-SRS-IF-004 | Functional test | TC-TRD-IF-004 | Passed |
| TRD-SRS-IF-005 | Functional test | TC-TRD-IF-005 | Passed |
| TRD-SRS-IF-006 | Functional test | TC-TRD-IF-006 | Passed |
| TRD-SRS-NFR-001 | Functional test | TC-TRD-NFR-001 | Passed |
| TRD-SRS-NFR-002 | Functional test | TC-TRD-NFR-002 | Passed |
| RSK-SRS-FR-001 | Functional test | TC-RSK-FR-001 | Passed |
| RSK-SRS-FR-002 | Functional test | TC-RSK-FR-002 | Passed |
| RSK-SRS-FR-003 | Functional test | TC-RSK-FR-003 | Passed |
| RSK-SRS-FR-004 | Functional test | TC-RSK-FR-004 | Passed |
| RSK-SRS-FR-005 | Functional test | TC-RSK-FR-005 | Passed |
| RSK-SRS-FR-006 | Functional test | TC-RSK-FR-006 | Passed |
| RSK-SRS-FR-007 | Functional test | TC-RSK-FR-007 | Passed |
| RSK-SRS-IF-001 | Functional test | TC-RSK-IF-001 | Passed |
| RSK-SRS-IF-002 | Functional test | TC-RSK-IF-002 | Passed |
| RSK-SRS-NFR-001 | Functional test | TC-RSK-NFR-001 | Passed |
| CUS-SRS-FR-001 | Functional test | TC-CUS-FR-001 | Passed |
| CUS-SRS-FR-002 | Functional test | TC-CUS-FR-002 | Passed |
| CUS-SRS-FR-003 | Functional test | TC-CUS-FR-003 | Passed |
| CUS-SRS-FR-004 | Functional test | TC-CUS-FR-004 | Passed |
| CUS-SRS-FR-005 | Functional test | TC-CUS-FR-005 | Passed |
| CUS-SRS-FR-006 | Functional test | TC-CUS-FR-006 | Passed |
| CUS-SRS-FR-007 | Functional test | TC-CUS-FR-007 | Passed |
| CUS-SRS-FR-008 | Functional test | TC-CUS-FR-008 | Passed |
| CUS-SRS-FR-009 | Functional test | TC-CUS-FR-009 | Passed |
| CUS-SRS-FR-010 | Functional test | TC-CUS-FR-010 | Passed |
| CUS-SRS-FR-011 | Functional test | TC-CUS-FR-011 | Passed |
| CUS-SRS-FR-012 | Functional test | TC-CUS-FR-012 | Passed |
| CUS-SRS-FR-013 | Functional test | TC-CUS-FR-013 | Passed |
| CUS-SRS-IF-001 | Functional test | TC-CUS-IF-001 | Passed |
| CUS-SRS-IF-002 | Functional test | TC-CUS-IF-002 | Passed |
| CUS-SRS-IF-003 | Functional test | TC-CUS-IF-003 | Passed |
| CUS-SRS-IF-004 | Functional test | TC-CUS-IF-004 | Passed |
| CUS-SRS-NFR-001 | Functional test | TC-CUS-NFR-001 | Passed |
| RES-SRS-FR-001 | Functional test | TC-RES-FR-001 | Passed |
| RES-SRS-FR-002 | Functional test | TC-RES-FR-002 | Passed |
| RES-SRS-FR-003 | Functional test | TC-RES-FR-003 | Passed |
| RES-SRS-FR-004 | Functional test | TC-RES-FR-004 | Passed |
| RES-SRS-FR-005 | Functional test | TC-RES-FR-005 | Passed |
| RES-SRS-FR-006 | Functional test | TC-RES-FR-006 | Passed |
| RES-SRS-FR-007 | Functional test | TC-RES-FR-007 | Passed |
| RES-SRS-FR-008 | Functional test | TC-RES-FR-008 | Passed |
| RES-SRS-IF-001 | Functional test | TC-RES-IF-001 | Passed |
| RES-SRS-IF-002 | Functional test | TC-RES-IF-002 | Passed |
| RES-SRS-IF-003 | Functional test | TC-RES-IF-003 | Passed |
| RES-SRS-IF-004 | Functional test | TC-RES-IF-004 | Passed |
| RES-SRS-NFR-001 | Functional test | TC-RES-NFR-001 | Passed |
| READ-SRS-FR-001 | Functional test | TC-READ-FR-001 | Passed |
| READ-SRS-FR-002 | Functional test | TC-READ-FR-002 | Passed |
| READ-SRS-FR-003 | Functional test | TC-READ-FR-003 | Passed |
| READ-SRS-FR-004 | Functional test | TC-READ-FR-004 | Passed |
| READ-SRS-FR-005 | Functional test | TC-READ-FR-005 | Passed |
| READ-SRS-FR-006 | Functional test | TC-READ-FR-006 | Passed |
| READ-SRS-FR-007 | Functional test | TC-READ-FR-007 | Passed |
| READ-SRS-FR-008 | Functional test | TC-READ-FR-008 | Passed |
| READ-SRS-FR-009 | Functional test | TC-READ-FR-009 | Passed |
| READ-SRS-FR-010 | Functional test | TC-READ-FR-010 | Passed |
| READ-SRS-IF-001 | Functional test | TC-READ-IF-001 | Passed |
| READ-SRS-IF-002 | Functional test | TC-READ-IF-002 | Passed |
| READ-SRS-IF-003 | Functional test | TC-READ-IF-003 | Passed |
| READ-SRS-IF-004 | Functional test | TC-READ-IF-004 | Passed |
| READ-SRS-NFR-001 | Functional test | TC-READ-NFR-001 | Passed |
| NTF-SRS-FR-001 | Functional test | TC-NTF-FR-001 | Passed |
| NTF-SRS-FR-002 | Functional test | TC-NTF-FR-002 | Passed |
| NTF-SRS-FR-003 | Functional test | TC-NTF-FR-003 | Passed |
| NTF-SRS-FR-004 | Functional test | TC-NTF-FR-004 | Passed |
| NTF-SRS-IF-001 | Functional test | TC-NTF-IF-001 | Passed |
| NTF-SRS-IF-002 | Functional test | TC-NTF-IF-002 | Passed |
| NTF-SRS-NFR-001 | Functional test | TC-NTF-NFR-001 | Passed |

# 4. Implementation Mapping

Implementation references are the code column of RTM-IMP-CPM-001 1.0.2 §3, one row per requirement above. This phase did not re-survey those files and does not copy them. A copied path that drifted from that matrix would be a second source. Zero requirements in §3 lack a row in that implementation matrix.

# 5. Verification Mapping

Zero requirements in §3 lack a test identifier. 108 results are Passed. Zero results are Failed, Blocked, or Skipped. Zero results are Not Executed. The execution record for the three rows closed in 1.3.0 is G7-CPM-001 §12 and the commands named in §8. The other 105 rows remain the TER-CPM-001 record.

# 6. Coverage Analysis

| Set | Count | Passed | Failed | Blocked | Skipped | Not Executed |
|---|---|---|---|---|---|---|
| Subsystem requirements in §3 | 108 | 108 | 0 | 0 | 0 | 0 |
| Participant Access | 7 | 7 | 0 | 0 | 0 | 0 |
| Market Catalog | 15 | 15 | 0 | 0 | 0 | 0 |
| Trading | 23 | 23 | 0 | 0 | 0 | 0 |
| Risk Capital | 10 | 10 | 0 | 0 | 0 | 0 |
| Custody | 18 | 18 | 0 | 0 | 0 | 0 |
| Resolution | 13 | 13 | 0 | 0 | 0 | 0 |
| Market Read Model | 15 | 15 | 0 | 0 | 0 | 0 |
| Notification | 7 | 7 | 0 | 0 | 0 | 0 |

The counts match the case headings. 7 + 15 + 23 + 10 + 18 + 13 + 15 + 7 = 108.

# 7. Unallocated Requirements

Requirements in §3 without a subsystem: none. These identifiers are the subsystem requirements.

Subsystem requirements without a source requirement: none, as RTM-DES-CPM-001 §7 and RTM-IMP-CPM-001 §7 already record.

Requirements in §3 without a design reference: none in those matrices.

Requirements in §3 without an implementation reference: none in RTM-IMP-CPM-001 §3.

Requirements in §3 without a test identifier: none.

# 8. Unverified Requirements

No requirement in §3 is unverified. TC-TRD-FR-002 and TC-TRD-IF-002 are the 2026-12-06 run of `g7_tc_trd_fr_002_and_if_002_reviewer_signs_family_create`: the reviewer signed `CreateGaussianMarket` and `OpenBook`, the market account existed with family Gaussian and a non-zero prior, a raw id of 32 bytes of `0x03` was refused with IdMismatch 6000, and a create at `close_ts` was refused with BadClock 6007. TC-RES-FR-007 is the same day's run of `g7_tc_res_fr_007_publication_reads_realized_liability_beside_comment_and_country`: `compute_begin`, which `begin_settle` calls, set `board.liability` to 13 from `parse_grid_exposure`. That figure is neither `evidence-RES-SRS-FR-007` nor `cf-ipcountry: DE`. QA Lead acceptance is still absent.

# 9. Change Impact Analysis

No product, system, subsystem, design, or interface requirement was changed in this phase. Version 1.3.0 fills the three result cells from the executions in §8. It does not reuse a Passed value from the commands recorded at Gate G6. QA Lead acceptance is still absent, and this matrix does not establish baseline G7.
