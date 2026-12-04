# Implementation Traceability Matrix

**Document ID:** RTM-IMP-CPM-001
**Version:** 1.0.2
**Status:** In Review
**Owner:** Software Engineer
**Author:** Software Engineer
**Reviewers:** Code Reviewer
**Created:** 2026-12-04
**Last Updated:** 2026-12-04

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-04 | Software Engineer | Subsystem requirement to the module in the working tree. |
| 1.0.1 | 2026-12-04 | Software Engineer | Pins API-CPM-001 1.0.3 and closes OI-IMP-001. Does not sign Gate P8. |
| 1.0.2 | 2026-12-04 | Software Engineer | Pins API-CPM-001 1.0.4. Does not sign Gate P8. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Software Engineer | Draft | 2026-12-04 |
| Technical Reviewer | Code Reviewer | Pending |  |
| Approver | Software Architect | Pending |  |

These code references are not a Gate G6 baseline. The gate review decides whether §8.4 is met.

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| RTM-DES-CPM-001 | Design Traceability Matrix | 1.0.4 |
| RTM-SUB-CPM-001 | Subsystem Requirement Traceability Matrix | 1.0.2 |
| TEST-CPM-001 | Test Specification | 1.0.3 |
| API-CPM-001 | API Specification | 1.0.4 |
| DB-CPM-001 | Database Design Specification | 1.0.2 |

# 1. Introduction

RTM-DES-CPM-001 maps each subsystem requirement to a design element and a test case. This matrix adds the implementation module. It does not change the design baseline and it does not execute TEST-CPM-001.

# 2. Traceability Model

The chain is subsystem requirement, design element in RTM-DES-CPM-001 §3, code module in §3 below, and the same test case id. Product and system identifiers stay in RTM-SUB-CPM-001.

A module reference means the requirement's approved design element is implemented in that file. It does not mean the test case passed.

# 3. Requirement Mapping

| Requirement | Code |
|---|---|
| ACC-SRS-FR-001 | `packages/sdk/src/siws.ts` `buildSiwsMessage`; `apps/web/src/app/api/siws/verify/route.ts` |
| ACC-SRS-FR-002 | `packages/sdk/src/siws.ts` `verifySiws` |
| ACC-SRS-FR-003 | `apps/web/src/app/api/siws/logout/route.ts` |
| ACC-SRS-FR-004 | `crates/services/readpath/src/domain/review.rs` applicant public key. The JWT is not a field on the application |
| ACC-SRS-IF-001 | `apps/web/src/app/api/siws/challenge/route.ts`, `verify/route.ts` |
| ACC-SRS-IF-002 | `apps/web/src/app/api/me/route.ts` |
| ACC-SRS-NFR-001 | `packages/sdk/src/siws.ts` `jwtCannotSpend` |
| CAT-SRS-FR-001 | `crates/services/readpath/src/domain/review.rs` `ListingApplication` |
| CAT-SRS-FR-002 | `crates/services/readpath/src/domain/review.rs` review transition |
| CAT-SRS-FR-003 | `crates/services/readpath/src/domain/review.rs` `duplicate_key` |
| CAT-SRS-FR-004 | `crates/services/readpath/src/domain/listing.rs` |
| CAT-SRS-FR-005 | `crates/services/readpath/src/domain/review.rs` `region_blocked` |
| CAT-SRS-FR-006 | `crates/services/readpath/src/domain/comment.rs` |
| CAT-SRS-FR-007 | `crates/services/readpath/src/domain/listing.rs` |
| CAT-SRS-FR-008 | `crates/services/readpath/src/domain/locale.rs` |
| CAT-SRS-FR-009 | `crates/services/readpath/src/domain/listing.rs` |
| CAT-SRS-FR-010 | `crates/services/readpath/src/domain/listing.rs` |
| CAT-SRS-IF-001 | `crates/services/readpath/src/api.rs` `put_application`, `list_applications` |
| CAT-SRS-IF-002 | `crates/services/readpath/src/api.rs` `review_application` |
| CAT-SRS-IF-003 | `crates/services/readpath/src/api.rs` `put_listing`, `listing_one` |
| CAT-SRS-IF-004 | `crates/services/readpath/src/api.rs` `list_comments`, `put_comment` |
| CAT-SRS-NFR-001 | `crates/services/readpath/src/api.rs` `REVIEWER_PUBKEYS` |
| TRD-SRS-FR-001 | `programs/market/src/state.rs` market account |
| TRD-SRS-FR-002 | `programs/market/src/lib.rs` create instructions |
| TRD-SRS-FR-003 | `programs/market/src/lib.rs` and `crates/math` |
| TRD-SRS-FR-004 | `crates/services/readpath/src/compose.rs` `interval_n` |
| TRD-SRS-FR-005 | `programs/market/src/lib.rs` buy path and `crates/math` |
| TRD-SRS-FR-006 | `programs/market/src/lib.rs` `open_interval` |
| TRD-SRS-FR-007 | `programs/market/src/session.rs` |
| TRD-SRS-FR-008 | `programs/market/src/lib.rs` buy checks |
| TRD-SRS-FR-009 | `programs/market/src/lib.rs` fill path |
| TRD-SRS-FR-010 | `crates/services/gateway/src/lib.rs` |
| TRD-SRS-FR-011 | `programs/market/src/lib.rs` |
| TRD-SRS-FR-012 | `programs/market/src/state.rs` |
| TRD-SRS-FR-013 | `programs/market/src/lib.rs` position mask or ticket |
| TRD-SRS-FR-014 | `programs/market/src/lib.rs` |
| TRD-SRS-FR-015 | `programs/market/src/lib.rs` `commit_book`, `require_keeper` |
| TRD-SRS-IF-001 | `programs/market/src/session.rs` |
| TRD-SRS-IF-002 | `programs/market/src/lib.rs` create instructions |
| TRD-SRS-IF-003 | `programs/market/src/lib.rs` buy instruction |
| TRD-SRS-IF-004 | `programs/market/src/session.rs` |
| TRD-SRS-IF-005 | `crates/services/gateway/src/lib.rs` `/v1/submit`, `/v1/receipt` |
| TRD-SRS-IF-006 | `programs/market/src/lib.rs` `commit_book` |
| TRD-SRS-NFR-001 | `programs/market/src/lib.rs` |
| TRD-SRS-NFR-002 | `programs/market/src/lib.rs` |
| RSK-SRS-FR-001 | `programs/risk/src/lib.rs` |
| RSK-SRS-FR-002 | `programs/risk/src/matching.rs` |
| RSK-SRS-FR-003 | `programs/risk/src/matching.rs` |
| RSK-SRS-FR-004 | `programs/risk/src/lib.rs` `MAX_QUOTES` |
| RSK-SRS-FR-005 | `programs/risk/src/lib.rs` quote lock, vault CPI |
| RSK-SRS-FR-006 | `programs/risk/src/matching.rs` |
| RSK-SRS-FR-007 | `programs/risk/src/lib.rs` |
| RSK-SRS-IF-001 | `programs/risk/src/lib.rs` `open_book` |
| RSK-SRS-IF-002 | `programs/risk/src/lib.rs` `quote` |
| RSK-SRS-NFR-001 | `programs/risk/src/lib.rs` |
| CUS-SRS-FR-001 | `programs/vault/src/settle.rs` ledger debit and credit |
| CUS-SRS-FR-002 | `programs/vault/src/lib.rs` buy CPI |
| CUS-SRS-FR-003 | `programs/vault/src/lib.rs` reserve |
| CUS-SRS-FR-004 | `programs/vault/src/lib.rs` bond instructions |
| CUS-SRS-FR-005 | `programs/vault/src/settle.rs` publication |
| CUS-SRS-FR-006 | `programs/vault/src/settle.rs` `compute_refund`, `refund_position_inner` |
| CUS-SRS-FR-007 | `programs/vault/src/settle.rs` surplus and cover |
| CUS-SRS-FR-008 | `programs/vault/src/settle.rs` |
| CUS-SRS-FR-009 | `programs/vault/src/lib.rs` `set_tap` |
| CUS-SRS-FR-010 | `programs/vault/src/mint.rs` and `WrongMint` |
| CUS-SRS-FR-011 | `programs/vault/src/settle.rs` |
| CUS-SRS-FR-012 | `programs/vault/src/lib.rs` `UserVault` |
| CUS-SRS-FR-013 | `programs/vault/src/settle.rs` |
| CUS-SRS-IF-001 | `programs/vault/src/lib.rs` deposit, withdraw |
| CUS-SRS-IF-002 | `programs/vault/src/lib.rs` payout |
| CUS-SRS-IF-003 | `programs/vault/src/lib.rs` `claim_fees` |
| CUS-SRS-IF-004 | `programs/vault/src/mint.rs` |
| CUS-SRS-NFR-001 | `programs/vault/src/settle.rs` |
| RES-SRS-FR-001 | `programs/resolution/src/machine.rs` |
| RES-SRS-FR-002 | `programs/resolution/src/machine.rs` |
| RES-SRS-FR-003 | `programs/resolution/src/machine.rs` |
| RES-SRS-FR-004 | `programs/resolution/src/lib.rs` publication gate. Arithmetic stays in custody |
| RES-SRS-FR-005 | `programs/resolution/src/lib.rs` |
| RES-SRS-FR-006 | `programs/resolution/src/lib.rs` |
| RES-SRS-FR-007 | `programs/resolution/src/lib.rs` |
| RES-SRS-FR-008 | `programs/resolution/src/lib.rs` |
| RES-SRS-IF-001 | `programs/resolution/src/lib.rs` `submit_result` |
| RES-SRS-IF-002 | `programs/resolution/src/lib.rs` `challenge`, `vote` |
| RES-SRS-IF-003 | `programs/resolution/src/lib.rs` admin instructions |
| RES-SRS-IF-004 | `programs/resolution/src/lib.rs` publication gate |
| RES-SRS-NFR-001 | `programs/resolution/src/machine.rs` |
| READ-SRS-FR-001 | `crates/services/readpath/src/store.rs` |
| READ-SRS-FR-002 | `crates/services/readpath/src/api.rs` market info and listing read |
| READ-SRS-FR-003 | `crates/services/readpath/src/api.rs` `ops_status` |
| READ-SRS-FR-004 | `crates/journal/src/lib.rs` `append` |
| READ-SRS-FR-005 | `crates/services/readpath/src/indexer.rs` |
| READ-SRS-FR-006 | `crates/services/readpath/src/store.rs` |
| READ-SRS-FR-007 | `crates/services/quote/src/lib.rs` and `crates/math` |
| READ-SRS-FR-008 | `crates/services/readpath/src/indexer.rs` |
| READ-SRS-FR-009 | `crates/services/readpath/src/domain/locale.rs` with the catalog row |
| READ-SRS-FR-010 | `crates/services/readpath/src/api.rs` owner and ops reads |
| READ-SRS-IF-001 | `crates/services/readpath/src/api.rs` `/v1/markets` |
| READ-SRS-IF-002 | `crates/services/readpath/src/api.rs` market info routes |
| READ-SRS-IF-003 | `crates/services/readpath/src/api.rs` `/v1/markets/{market}/preview` |
| READ-SRS-IF-004 | `crates/journal/src/lib.rs` |
| READ-SRS-NFR-001 | `crates/services/readpath/src/store.rs` |
| NTF-SRS-FR-001 | `crates/notify/src/lib.rs` `write_heartbeat`, `read_heartbeat` |
| NTF-SRS-FR-002 | `crates/notify/src/lib.rs` `append_event` |
| NTF-SRS-FR-003 | `crates/notify/src/lib.rs` `read_heartbeat` |
| NTF-SRS-FR-004 | `crates/notify/src/lib.rs` |
| NTF-SRS-IF-001 | `crates/services/readpath/src/api.rs` `/v1/notify` |
| NTF-SRS-IF-002 | `crates/notify/src/lib.rs` `append_event` |
| NTF-SRS-NFR-001 | `crates/notify/src/lib.rs` `read_heartbeat` returns `None` when the file is absent |

# 4. Implementation Mapping

§3 is the implementation mapping. 108 subsystem requirements each have one code reference. The three design gaps closed in RTM-DES-CPM-001 1.0.4 were read again in this working tree:

| Check | Where |
|---|---|
| Refund does not use a recovery rate | `compute_refund` sets `board.liability` from `cost_basis` and `board.phase` to the refund phase. It does not call `recovery_rate`. `refund_position_inner` credits `pos.cost_paid` |
| Interval grid | `interval_n` defaults an omitted `n` to 256 and rejects values outside 32 through 1024. `open_interval` rejects `n` outside 32 through `MAX_N` |
| Checkpoint signer | `commit_book` calls `require_keeper`. The authority must equal `Protocol.keeper` |

`open_board` still accepts `n` from 2 through `MAX_N`. Interval creates go through `open_interval`, which applies the 32 floor first. That is not a reopening of the interval gap.

# 5. Verification Mapping

Each requirement keeps the test case in RTM-DES-CPM-001. Every case in TEST-CPM-001 is Not Executed. That status is unchanged.

Separate from those cases, the tree contains unit tests and `tests/settle-flow`. A gate review records which of those commands were run. This matrix does not record a pass.

# 6. Coverage Analysis

108 subsystem requirements are in §3. 108 code references are named. Zero requirements in §3 lack a module. Zero requirements lack a design reference in RTM-DES-CPM-001. Zero requirements lack a test-case id. All 108 test cases are unexecuted.

`POST /v1/tickets` is API-READ-009 in API-CPM-001 1.0.4. It is the set index, not a new subsystem requirement. A body that does not yield a `set_hash` is rejected.

# 7. Unallocated Requirements

Subsystem requirements without a source requirement: none. RTM-DES-CPM-001 §7 already states that, and this matrix adds no subsystem requirement.

Requirements in §3 without a design reference: none.

Requirements in §3 without an implementation reference: none.

Requirements in §3 without a test-case id: none.

Implemented behavior without an approved API or requirement row: none. `POST /v1/tickets` is API-READ-009.

# 8. Unverified Requirements

All 108 requirements are unverified against TEST-CPM-001. Execution of those cases is Phase 7.

Unit and integration commands named in DEV-STD-CPM-001 §8 are a Phase 6 definition-of-done input. Their results belong in the gate review, not in a claim that the 108 cases passed.

# 9. Change Impact Analysis

| ID | Impact |
|---|---|
| OI-IMP-001 | Closed in API-CPM-001 1.0.4 as API-READ-009. The route writes the set index and does not spend. A body that does not yield a `set_hash` is HTTP 400. |
| OI-IMP-002 | The local fmt and clippy commands in CICD-CPM-001 §3 exited 0 on 2026-12-04. A workflow still does not run them. |
| OI-IMP-003 | The code references were read from the working tree. The commit that follows this correction is the revision a later review can pin. |
| OI-IMP-004 | Closed by G6-CPM-001 1.1.0. Both migrate functions ran on PostgreSQL 17 and created the thirteen public tables. |
