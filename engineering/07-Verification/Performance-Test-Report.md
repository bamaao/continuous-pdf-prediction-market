# Performance Test Report

**Document ID:** PERF-RPT-CPM-001
**Version:** 1.1.0
**Status:** In Review
**Owner:** Performance Tester
**Author:** Performance Tester
**Reviewers:** QA Lead
**Created:** 2026-12-05
**Last Updated:** 2026-12-05

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-05 | Performance Tester | No fill-budget or grid measurement was taken. |
| 1.1.0 | 2026-12-05 | Performance Tester | Records the fill sample and keeps the grid result. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Performance Tester | Draft | 2026-12-05 |
| Technical Reviewer | QA Lead | Pending |  |
| Approver | QA Lead | Pending |  |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| TEST-CPM-001 | Test Specification | 1.0.3 |
| PAC-CPM-001 | Product Acceptance Criteria | 1.0.2 |
| TER-CPM-001 | Test Execution Report | 1.0.0 |

# 1. Introduction

Applicable performance requirements are the ones the baselined test specification keeps in scope. TEST-CPM-001 §3.2 keeps the fill budget and the grid rule. It leaves other performance numbers out of this verification.

# 2. In-scope measurements

| Case | Requirement | Acceptance row | Criterion | Measurement | Result |
|---|---|---|---|---|---|
| TC-TRD-NFR-001 | TRD-SRS-NFR-001 | PAC-NFR-001 | Fast-path receipted fill under 10 milliseconds, excluding the person's network outside that path | 6.37µs per call, 20 calls, n=256, `Instant`, debug profile. `commit_book` gate sample 1.11µs, measured apart from the fill | Passed |
| TC-TRD-NFR-002 | TRD-SRS-NFR-002 | PAC-NFR-003 | Omitted one-dimensional grid is 256. A grid below 32 does not open. 512 and 1024 are accepted | `interval_n`: omitted 256, 512 and 1024 accepted, 8 and 31 rejected | Passed |

The fill sample is the mean of 20 `lmsr_update` calls on a uniform prior of 256 atoms. It excludes the person's network and excludes `commit_book`. The build is the debug test profile, not a release build.

# 3. Requirements that reject a 10 millisecond fail

RSK-SRS-NFR-001, RES-SRS-NFR-001, and CUS-SRS-NFR-001 say the settlement-chain actions they cover are not required to finish within 10 milliseconds. PAC-NFR-002 says a settlement, vote, or transfer test that fails for exceeding 10 milliseconds is not a valid failure of that class. The cases TC-RSK-NFR-001, TC-RES-NFR-001, and TC-CUS-NFR-001 were not executed. This report does not treat "not measured" as proof that they sit outside the budget. The classification is already in the SRS. The execution is still open.

# 4. Kinds with no case in this specification

| Kind | Disposition |
|---|---|
| Load | No case in TEST-CPM-001. Not run |
| Stress | No case in TEST-CPM-001. Not run |
| Reliability | No monthly availability percentage is a pass condition. PAC-NFR-004. Not run as a test |
| Recovery | `scripts/monthly-durability-drill.md` defines four steps and an empty record table. This phase added no row |
| Compatibility | No case in TEST-CPM-001. Not run |

# 5. Exit

Methodology §9.4 item 4 has both in-scope measurements on the workspace test host. The fill number is a debug-profile sample. QA Lead acceptance is still absent.
