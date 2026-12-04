# Design Traceability Matrix

**Document ID:** RTM-DES-CPM-001
**Version:** 1.0.4
**Status:** Baselined
**Owner:** Software Designer
**Author:** Software Designer
**Reviewers:** Design Reviewer
**Created:** 2026-12-04
**Last Updated:** 2026-12-04

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-04 | Software Designer | Subsystem requirement to SDS, interface, and test case. |
| 1.0.1 | 2026-12-04 | Software Designer | Template sections 2 through 9. OI-SDS-003 is the keeper-signer gap. |
| 1.0.2 | 2026-12-04 | Software Designer | §7 states that no subsystem requirement lacks a source requirement. |
| 1.0.3 | 2026-12-04 | Software Designer | OI-SDS-001, OI-SDS-002, and OI-SDS-003 are closed. Their rows are removed from §4 and §9. |
| 1.0.4 | 2026-12-04 | Software Designer | Related-document pins updated. A-G5-008. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Software Designer | Approved | 2026-12-04 |
| Technical Reviewer | Design Reviewer | Complete | 2026-12-04 |
| Approver | Software Architect | Approved | 2026-12-04 |

G5-CPM-001 1.8.0 approves this text. The approval does not change the body and does not open a new version.

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| RTM-SUB-CPM-001 | Subsystem Requirement Traceability Matrix | 1.0.2 |
| TEST-CPM-001 | Test Specification | 1.0.3 |

# 1. Introduction

RTM-SUB-CPM-001 traces system requirements to subsystem requirements. This matrix traces those subsystem requirements to the design and to a test case. It does not replace the subsystem matrix.

# 2. Traceability Model

RTM-SUB-CPM-001 owns the link from system requirements to subsystem requirements. This matrix owns the link from each subsystem requirement to a design element and a test case. Implementation references are recorded as not yet baselined, because Gate G6 has not been established. A code path that contradicts the design is an open design gap in §9. It is not an implementation mapping that approves that path.

The columns are the subsystem requirement, the SDS section, the test case, and a note. Product and system identifiers stay in RTM-SUB-CPM-001 and are not copied here.

# 3. Requirement Mapping

| Requirement | Design | Test | Note |
|---|---|---|---|
| ACC-SRS-FR-001 | SUB-SDS-ACC §14 | TC-ACC-FR-001 |  |
| ACC-SRS-FR-002 | SUB-SDS-ACC §14 | TC-ACC-FR-002 |  |
| ACC-SRS-FR-003 | SUB-SDS-ACC §14 | TC-ACC-FR-003 |  |
| ACC-SRS-FR-004 | SUB-SDS-ACC §14 | TC-ACC-FR-004 |  |
| ACC-SRS-IF-001 | SUB-SDS-ACC §14 | TC-ACC-IF-001 |  |
| ACC-SRS-IF-002 | SUB-SDS-ACC §14 | TC-ACC-IF-002 |  |
| ACC-SRS-NFR-001 | SUB-SDS-ACC §14 | TC-ACC-NFR-001 |  |
| CAT-SRS-FR-001 | SUB-SDS-CAT §14 | TC-CAT-FR-001 |  |
| CAT-SRS-FR-002 | SUB-SDS-CAT §14 | TC-CAT-FR-002 |  |
| CAT-SRS-FR-003 | SUB-SDS-CAT §14 | TC-CAT-FR-003 |  |
| CAT-SRS-FR-004 | SUB-SDS-CAT §14 | TC-CAT-FR-004 |  |
| CAT-SRS-FR-005 | SUB-SDS-CAT §14 | TC-CAT-FR-005 |  |
| CAT-SRS-FR-006 | SUB-SDS-CAT §14 | TC-CAT-FR-006 |  |
| CAT-SRS-FR-007 | SUB-SDS-CAT §14 | TC-CAT-FR-007 |  |
| CAT-SRS-FR-008 | SUB-SDS-CAT §14 | TC-CAT-FR-008 |  |
| CAT-SRS-FR-009 | SUB-SDS-CAT §14 | TC-CAT-FR-009 |  |
| CAT-SRS-FR-010 | SUB-SDS-CAT §14 | TC-CAT-FR-010 |  |
| CAT-SRS-IF-001 | SUB-SDS-CAT §14 | TC-CAT-IF-001 |  |
| CAT-SRS-IF-002 | SUB-SDS-CAT §14 | TC-CAT-IF-002 |  |
| CAT-SRS-IF-003 | SUB-SDS-CAT §14 | TC-CAT-IF-003 |  |
| CAT-SRS-IF-004 | SUB-SDS-CAT §14 | TC-CAT-IF-004 |  |
| CAT-SRS-NFR-001 | SUB-SDS-CAT §14 | TC-CAT-NFR-001 |  |
| TRD-SRS-FR-001 | SUB-SDS-TRD §14 | TC-TRD-FR-001 |  |
| TRD-SRS-FR-002 | SUB-SDS-TRD §14 | TC-TRD-FR-002 |  |
| TRD-SRS-FR-003 | SUB-SDS-TRD §14 | TC-TRD-FR-003 |  |
| TRD-SRS-FR-004 | SUB-SDS-TRD §14 | TC-TRD-FR-004 |  |
| TRD-SRS-FR-005 | SUB-SDS-TRD §14 | TC-TRD-FR-005 |  |
| TRD-SRS-FR-006 | SUB-SDS-TRD §14 | TC-TRD-FR-006 |  |
| TRD-SRS-FR-007 | SUB-SDS-TRD §14 | TC-TRD-FR-007 |  |
| TRD-SRS-FR-008 | SUB-SDS-TRD §14 | TC-TRD-FR-008 |  |
| TRD-SRS-FR-009 | SUB-SDS-TRD §14 | TC-TRD-FR-009 |  |
| TRD-SRS-FR-010 | SUB-SDS-TRD §14 | TC-TRD-FR-010 |  |
| TRD-SRS-FR-011 | SUB-SDS-TRD §14 | TC-TRD-FR-011 |  |
| TRD-SRS-FR-012 | SUB-SDS-TRD §14 | TC-TRD-FR-012 |  |
| TRD-SRS-FR-013 | SUB-SDS-TRD §14 | TC-TRD-FR-013 |  |
| TRD-SRS-FR-014 | SUB-SDS-TRD §14 | TC-TRD-FR-014 |  |
| TRD-SRS-FR-015 | SUB-SDS-TRD §14 | TC-TRD-FR-015 |  |
| TRD-SRS-IF-001 | SUB-SDS-TRD §14 | TC-TRD-IF-001 |  |
| TRD-SRS-IF-002 | SUB-SDS-TRD §14 | TC-TRD-IF-002 |  |
| TRD-SRS-IF-003 | SUB-SDS-TRD §14 | TC-TRD-IF-003 |  |
| TRD-SRS-IF-004 | SUB-SDS-TRD §14 | TC-TRD-IF-004 |  |
| TRD-SRS-IF-005 | SUB-SDS-TRD §14 | TC-TRD-IF-005 |  |
| TRD-SRS-IF-006 | SUB-SDS-TRD §14 | TC-TRD-IF-006 |  |
| TRD-SRS-NFR-001 | SUB-SDS-TRD §14 | TC-TRD-NFR-001 |  |
| TRD-SRS-NFR-002 | SUB-SDS-TRD §14 | TC-TRD-NFR-002 |  |
| RSK-SRS-FR-001 | SUB-SDS-RSK §14 | TC-RSK-FR-001 |  |
| RSK-SRS-FR-002 | SUB-SDS-RSK §14 | TC-RSK-FR-002 |  |
| RSK-SRS-FR-003 | SUB-SDS-RSK §14 | TC-RSK-FR-003 |  |
| RSK-SRS-FR-004 | SUB-SDS-RSK §14 | TC-RSK-FR-004 |  |
| RSK-SRS-FR-005 | SUB-SDS-RSK §14 | TC-RSK-FR-005 |  |
| RSK-SRS-FR-006 | SUB-SDS-RSK §14 | TC-RSK-FR-006 |  |
| RSK-SRS-FR-007 | SUB-SDS-RSK §14 | TC-RSK-FR-007 |  |
| RSK-SRS-IF-001 | SUB-SDS-RSK §14 | TC-RSK-IF-001 |  |
| RSK-SRS-IF-002 | SUB-SDS-RSK §14 | TC-RSK-IF-002 |  |
| RSK-SRS-NFR-001 | SUB-SDS-RSK §14 | TC-RSK-NFR-001 |  |
| CUS-SRS-FR-001 | SUB-SDS-CUS §14 | TC-CUS-FR-001 |  |
| CUS-SRS-FR-002 | SUB-SDS-CUS §14 | TC-CUS-FR-002 |  |
| CUS-SRS-FR-003 | SUB-SDS-CUS §14 | TC-CUS-FR-003 |  |
| CUS-SRS-FR-004 | SUB-SDS-CUS §14 | TC-CUS-FR-004 |  |
| CUS-SRS-FR-005 | SUB-SDS-CUS §14 | TC-CUS-FR-005 |  |
| CUS-SRS-FR-006 | SUB-SDS-CUS §14 | TC-CUS-FR-006 |  |
| CUS-SRS-FR-007 | SUB-SDS-CUS §14 | TC-CUS-FR-007 |  |
| CUS-SRS-FR-008 | SUB-SDS-CUS §14 | TC-CUS-FR-008 |  |
| CUS-SRS-FR-009 | SUB-SDS-CUS §14 | TC-CUS-FR-009 |  |
| CUS-SRS-FR-010 | SUB-SDS-CUS §14 | TC-CUS-FR-010 |  |
| CUS-SRS-FR-011 | SUB-SDS-CUS §14 | TC-CUS-FR-011 |  |
| CUS-SRS-FR-012 | SUB-SDS-CUS §14 | TC-CUS-FR-012 |  |
| CUS-SRS-FR-013 | SUB-SDS-CUS §14 | TC-CUS-FR-013 |  |
| CUS-SRS-IF-001 | SUB-SDS-CUS §14 | TC-CUS-IF-001 |  |
| CUS-SRS-IF-002 | SUB-SDS-CUS §14 | TC-CUS-IF-002 |  |
| CUS-SRS-IF-003 | SUB-SDS-CUS §14 | TC-CUS-IF-003 |  |
| CUS-SRS-IF-004 | SUB-SDS-CUS §14 | TC-CUS-IF-004 |  |
| CUS-SRS-NFR-001 | SUB-SDS-CUS §14 | TC-CUS-NFR-001 |  |
| RES-SRS-FR-001 | SUB-SDS-RES §14 | TC-RES-FR-001 |  |
| RES-SRS-FR-002 | SUB-SDS-RES §14 | TC-RES-FR-002 |  |
| RES-SRS-FR-003 | SUB-SDS-RES §14 | TC-RES-FR-003 |  |
| RES-SRS-FR-004 | SUB-SDS-RES §14 | TC-RES-FR-004 |  |
| RES-SRS-FR-005 | SUB-SDS-RES §14 | TC-RES-FR-005 |  |
| RES-SRS-FR-006 | SUB-SDS-RES §14 | TC-RES-FR-006 |  |
| RES-SRS-FR-007 | SUB-SDS-RES §14 | TC-RES-FR-007 |  |
| RES-SRS-FR-008 | SUB-SDS-RES §14 | TC-RES-FR-008 |  |
| RES-SRS-IF-001 | SUB-SDS-RES §14 | TC-RES-IF-001 |  |
| RES-SRS-IF-002 | SUB-SDS-RES §14 | TC-RES-IF-002 |  |
| RES-SRS-IF-003 | SUB-SDS-RES §14 | TC-RES-IF-003 |  |
| RES-SRS-IF-004 | SUB-SDS-RES §14 | TC-RES-IF-004 |  |
| RES-SRS-NFR-001 | SUB-SDS-RES §14 | TC-RES-NFR-001 |  |
| READ-SRS-FR-001 | SUB-SDS-READ §14 | TC-READ-FR-001 |  |
| READ-SRS-FR-002 | SUB-SDS-READ §14 | TC-READ-FR-002 |  |
| READ-SRS-FR-003 | SUB-SDS-READ §14 | TC-READ-FR-003 |  |
| READ-SRS-FR-004 | SUB-SDS-READ §14 | TC-READ-FR-004 |  |
| READ-SRS-FR-005 | SUB-SDS-READ §14 | TC-READ-FR-005 |  |
| READ-SRS-FR-006 | SUB-SDS-READ §14 | TC-READ-FR-006 |  |
| READ-SRS-FR-007 | SUB-SDS-READ §14 | TC-READ-FR-007 |  |
| READ-SRS-FR-008 | SUB-SDS-READ §14 | TC-READ-FR-008 |  |
| READ-SRS-FR-009 | SUB-SDS-READ §14 | TC-READ-FR-009 |  |
| READ-SRS-FR-010 | SUB-SDS-READ §14 | TC-READ-FR-010 |  |
| READ-SRS-IF-001 | SUB-SDS-READ §14 | TC-READ-IF-001 |  |
| READ-SRS-IF-002 | SUB-SDS-READ §14 | TC-READ-IF-002 |  |
| READ-SRS-IF-003 | SUB-SDS-READ §14 | TC-READ-IF-003 |  |
| READ-SRS-IF-004 | SUB-SDS-READ §14 | TC-READ-IF-004 |  |
| READ-SRS-NFR-001 | SUB-SDS-READ §14 | TC-READ-NFR-001 |  |
| NTF-SRS-FR-001 | SUB-SDS-NTF §14 | TC-NTF-FR-001 |  |
| NTF-SRS-FR-002 | SUB-SDS-NTF §14 | TC-NTF-FR-002 |  |
| NTF-SRS-FR-003 | SUB-SDS-NTF §14 | TC-NTF-FR-003 |  |
| NTF-SRS-FR-004 | SUB-SDS-NTF §14 | TC-NTF-FR-004 |  |
| NTF-SRS-IF-001 | SUB-SDS-NTF §14 | TC-NTF-IF-001 |  |
| NTF-SRS-IF-002 | SUB-SDS-NTF §14 | TC-NTF-IF-002 |  |
| NTF-SRS-NFR-001 | SUB-SDS-NTF §14 | TC-NTF-NFR-001 |  |

# 4. Implementation Mapping

No implementation reference is baselined by this matrix. Gate G6 is not established. The three gaps that were open in 1.0.2 are closed:

| ID | Where it closed |
|---|---|
| OI-SDS-001 | `compute_refund` does not call `recovery_rate`. `refund_position` credits `cost_paid`. |
| OI-SDS-002 | `interval_n` defaults an omitted interval grid to 256 and rejects `n` below 32. `open_interval` rejects `n` below 32. |
| OI-SDS-003 | `commit_book` accepts `Protocol.keeper` and refuses every other signer. |

No open code gap remains in this matrix. Closing an issue does not by itself establish Gate G6.

# 5. Verification Mapping

Each requirement in §3 has exactly one test case. Every case in TEST-CPM-001 is Not Executed. Verification coverage means a case with expected results exists. It does not mean the case passed.

# 6. Coverage Analysis

108 subsystem requirements are in §3. 108 test cases are named. Zero requirements have an open implementation gap. Zero requirements lack a design reference. Zero requirements lack a test case.

# 7. Unallocated Requirements

Subsystem requirements without a source requirement: none. Every requirement in §3 is a baselined SRS identifier, and each of those SRS statements cites a system requirement. RTM-SUB-CPM-001 is the allocation from system requirements to these identifiers. This matrix does not find a subsystem requirement whose source is empty.

Requirements in §3 without a design reference: none.

System requirements that this matrix does not re-allocate: they stay in RTM-SUB-CPM-001. This document does not add a subsystem requirement that RTM-SUB-CPM-001 does not already trace.

# 8. Unverified Requirements

None lack a test case. All 108 cases are unverified in the sense that they are Not Executed. That execution gap is Phase 7. It is not a missing case.

# 9. Change Impact Analysis

No open change remains in this section. OI-SDS-001, OI-SDS-002, and OI-SDS-003 were removed when the modules matched the design. Those identifiers are not reused.
