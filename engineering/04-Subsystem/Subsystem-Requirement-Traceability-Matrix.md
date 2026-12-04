# Subsystem Requirement Traceability Matrix

**Document ID:** RTM-SUB-CPM-001
**Version:** 1.0.2
**Status:** Baselined
**Owner:** Requirements Lead
**Author:** Requirements Engineer
**Reviewers:** Requirements Reviewer
**Created:** 2026-12-03
**Last Updated:** 2026-12-04

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-03 | Requirements Engineer | Phase 4 trace from the baselined system requirements to the eight subsystem SRS documents. Design references are subsystem-architecture sections. Software design identifiers are not assigned. |
| 1.0.1 | 2026-12-03 | Requirements Engineer | Closed B-G4-001 in the trace. SYS-IF-007 names the keeper checkpoint on Trading. SYS-OP-001 is traced to the same three actions. |
| 1.0.2 | 2026-12-03 | Requirements Engineer | Closed B-G4-003 and B-G4-005 in the trace. The keeper checkpoint is IX-025 on SUB-ARCH-TRD 1.0.4. PAC-CPM-001 1.0.2 does not execute that limb. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Requirements Lead | Approved | 2026-12-04 |
| Technical Reviewer | Requirements Reviewer | Complete | 2026-12-04 |
| Approver | Requirements Lead | Approved | 2026-12-04 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| SYS-REQ-CPM-001 | System Requirements Specification | 1.0.3 |
| SUB-SRS-ACC | Participant Access SRS | 1.0.0 |
| SUB-SRS-CAT | Market Catalog SRS | 1.0.0 |
| SUB-SRS-TRD | Trading SRS | 1.0.2 |
| SUB-SRS-RSK | Risk Capital SRS | 1.0.0 |
| SUB-SRS-CUS | Custody SRS | 1.0.0 |
| SUB-SRS-RES | Resolution SRS | 1.0.2 |
| SUB-SRS-READ | Market Read Model SRS | 1.0.1 |
| SUB-SRS-NTF | Notification SRS | 1.0.1 |
| PAC-CPM-001 | Product Acceptance Criteria | 1.0.2 |

---

# 1. Introduction

This matrix traces each in-scope system requirement to the subsystem SRS that states the software behavior. It is the Phase 4 subsystem RTM. It is not the Phase 7 verification matrix, and it does not assign SDS identifiers.

# 2. Traceability Model

Product identifier to system identifier remains SYS-REQ-CPM-001 §9. This matrix starts at the system identifier.

A primary row is the owner named in that allocation. A supporting row states only the allocated supporting duty. A constraint row is a rule that every SRS must obey and that no subsystem owns as a behavior.

Architecture references for seven contexts remain the baselined SUB-ARCH documents at 1.0.3. Trading is SUB-ARCH-TRD 1.0.4 for the keeper-checkpoint delta, and that command is IX-025. G4-CPM-001 1.6.0 approves that delta. The 1.0.3 approval did not. The SRS section that carries the requirement is named in that SRS §11. Those tables are the detailed SRS-to-architecture trace. This matrix does not copy every SRS identifier into a second grid.

# 3. Requirement Mapping

| System ID | Owner | SRS coverage | Acceptance named in the SRS |
|---|---|---|---|
| SYS-FR-001 | SUB-ACC | ACC-SRS-FR-001, FR-002, FR-003 | PAC-FR-001 |
| SYS-FR-002 | SUB-CUS | CUS-SRS-FR-001 | PAC-FR-002 |
| SYS-FR-003 | SUB-TRD | TRD-SRS-FR-001 | PAC-FR-003 |
| SYS-FR-004 | SUB-CAT | CAT-SRS-FR-001. SUB-ACC supplies the public key in ACC-SRS-FR-004 | PAC-FR-004 |
| SYS-FR-005 | SUB-CAT | CAT-SRS-FR-002. SUB-TRD creates trading state in TRD-SRS-FR-002. SUB-RSK opens the pool in RSK-SRS-FR-001 | PAC-FR-005 |
| SYS-FR-006 | SUB-CAT | CAT-SRS-FR-003 | PAC-FR-006 |
| SYS-FR-007 | SUB-TRD | TRD-SRS-FR-003. SUB-CAT carries the reviewed family in CAT-SRS-FR-004 | PAC-FR-007 |
| SYS-FR-008 | SUB-TRD | TRD-SRS-FR-004 | PAC-FR-008 |
| SYS-FR-009 | SUB-TRD | TRD-SRS-FR-005. SUB-CUS debits cost and fee in CUS-SRS-FR-002 | PAC-FR-009 |
| SYS-FR-010 | SUB-TRD | TRD-SRS-FR-006. SUB-READ preview is READ-SRS-FR-007 | PAC-FR-010 |
| SYS-FR-011 | SUB-TRD | TRD-SRS-FR-007 | PAC-FR-011 |
| SYS-FR-012 | SUB-TRD | TRD-SRS-FR-008. SUB-RSK rejects new quotes in RSK-SRS-FR-006 | PAC-FR-012 |
| SYS-FR-013 | SUB-TRD | TRD-SRS-FR-009. SUB-RES uses realized liability in RES-SRS-FR-007. SUB-CUS pays the published decision in CUS-SRS-FR-011 | PAC-FR-013 |
| SYS-FR-014 | SUB-READ | READ-SRS-FR-001. SUB-TRD ignores coverage in TRD-SRS-FR-014. SUB-RSK supplies facts and does not admit buys in RSK-SRS-FR-007 | PAC-FR-014 |
| SYS-FR-015 | SUB-RSK | RSK-SRS-FR-002, FR-003, FR-004, FR-005. SUB-CUS holds the lock in CUS-SRS-FR-003 | PAC-FR-015 |
| SYS-FR-016 | SUB-RES | RES-SRS-FR-001 | PAC-FR-016 |
| SYS-FR-017 | SUB-RES | RES-SRS-FR-002, FR-003. SUB-CUS moves the bond in CUS-SRS-FR-004 | PAC-FR-017 |
| SYS-FR-018 | SUB-RES | RES-SRS-FR-004. SUB-CUS refuses payout before the rate in CUS-SRS-FR-005 | PAC-FR-018 |
| SYS-FR-019 | SUB-RES | RES-SRS-FR-005. SUB-CUS applies the published rate in CUS-SRS-FR-005 | PAC-FR-019 |
| SYS-FR-020 | SUB-RES | RES-SRS-FR-006. SUB-CUS refunds cost paid in CUS-SRS-FR-006 | PAC-FR-020 |
| SYS-FR-021 | SUB-CUS | CUS-SRS-FR-007 | PAC-FR-021 |
| SYS-FR-022 | SUB-CUS | CUS-SRS-FR-008, citing BR-011 | PAC-FR-022 |
| SYS-FR-023 | SUB-CUS | CUS-SRS-FR-009, citing BR-012 | PAC-FR-023 |
| SYS-FR-024 | SUB-CUS | CUS-SRS-FR-010 | PAC-FR-024 |
| SYS-FR-025 | SUB-CAT | CAT-SRS-FR-005 | PAC-FR-025 |
| SYS-FR-026 | SUB-CAT | CAT-SRS-FR-006. SUB-READ supplies liveness in READ-SRS-FR-005 | PAC-FR-026 |
| SYS-FR-027 | SUB-READ | READ-SRS-FR-002 | PAC-FR-027 |
| SYS-FR-028 | SUB-TRD | TRD-SRS-FR-010. SUB-READ keeps the journal in READ-SRS-FR-004 | PAC-FR-028 |
| SYS-FR-029 | SUB-READ | READ-SRS-FR-003. SUB-NTF records the heartbeat and inbox in NTF-SRS-FR-001 and FR-002. SUB-CUS refuses a screen withdraw in CUS-SRS-FR-013 | PAC-FR-029 |
| SYS-FR-030 | SUB-CAT | CAT-SRS-FR-010. SUB-READ displays locale and cover in READ-SRS-FR-006 | PAC-FR-030 |
| SYS-NFR-001 | SUB-TRD | TRD-SRS-NFR-001 | PAC-NFR-001 |
| SYS-NFR-002 | SUB-CUS, SUB-RES, SUB-RSK | CUS-SRS-NFR-001, RES-SRS-NFR-001, RSK-SRS-NFR-001. None of the three owns the class alone | PAC-NFR-002 |
| SYS-NFR-003 | SUB-TRD | TRD-SRS-NFR-002. SUB-CAT carries the requested size in CAT-SRS-FR-004 | PAC-NFR-003 |
| SYS-NFR-005 | Split | Session and loss cap: TRD-SRS-FR-001. Fee claim and vault withdraw: CUS-SRS-FR-013. Platform timeout: RES-SRS-FR-003. Live-listing gate: CAT-SRS-FR-008 | PAC-NFR-005 |
| SYS-NFR-006 | SUB-RSK | RSK-SRS-FR-004, FR-005. SUB-CUS isolates balances in CUS-SRS-FR-012. SUB-TRD isolates density in TRD-SRS-FR-012 | PAC-NFR-006 |
| SYS-NFR-007 | Split | Identity: CAT-SRS-FR-007. Presentation: READ-SRS-FR-009. Outcome set: TRD-SRS-FR-013 | PAC-NFR-007 |
| SYS-NFR-009 | SUB-CAT and SUB-RES | CAT-SRS-FR-009 and RES-SRS-FR-008 | PAC-NFR-009 |
| SYS-NFR-010 | SUB-TRD | TRD-SRS-FR-011. SUB-READ publishes the projection in READ-SRS-FR-008 | PAC-NFR-010 |
| SYS-NFR-013 | SUB-READ | READ-SRS-FR-010. SUB-NTF presents absence in NTF-SRS-FR-003 and NTF-SRS-NFR-001 | PAC-NFR-013 |
| SYS-IF-001 | SUB-ACC | ACC-SRS-IF-001 | PAC-FR-001 |
| SYS-IF-003 | SUB-TRD | TRD-SRS-IF-005 | PAC-NFR-001, PAC-FR-028 |
| SYS-IF-004 | SUB-CUS | CUS-SRS-IF-004 | PAC-FR-024 |
| SYS-IF-005 | SUB-CAT | CAT-SRS-IF-003 | PAC-FR-025 |
| SYS-IF-007 | SUB-TRD for close and the keeper checkpoint. SUB-NTF for the alert and the heartbeat | TRD-SRS-FR-008 accepts close. TRD-SRS-FR-015 and TRD-SRS-IF-006 accept the keeper checkpoint, which is IX-025 and is not the criterion that a fill exists. NTF-SRS-FR-002 and NTF-SRS-IF-002 accept the alert. NTF-SRS-IF-001 accepts the heartbeat. READ-SRS-FR-003 and READ-SRS-IF-003 do not expose those writes. Resolution does not accept the checkpoint | Close, alert, heartbeat, and the screen prohibition name PAC-FR-029 where the SRS already did. The checkpoint limb has no scenario in PAC-CPM-001 1.0.2. Trading SRS §12 |
| SYS-OP-001 | ACT-007 through the keeper interface. SUB-READ keeps the screen read-only | The same three actions as SYS-IF-007: TRD-SRS-FR-008, TRD-SRS-FR-015, NTF-SRS-FR-002. READ-SRS-FR-003 exposes none of them | PAC-FR-029 covers the read-only screen. The keeper-checkpoint command itself has no scenario in PAC-CPM-001 1.0.2 |

# 4. Implementation Mapping

The implementation already exists. This matrix records where a reader can find the behavior. It does not approve that code, and it does not make the code a design specification. SDS identifiers are not issued at this baseline.

| Behavior | Location observed for this matrix | Status |
|---|---|---|
| Query credential routes | `apps/web/src/app/api/siws/` | Located. Not executed |
| Sell request changes nothing | `programs/market/src/lib.rs` `sell_set` calls `fill` with buy false, and `require_buy` returns `SellsClosed` | Located. Not executed |
| At most 64 quotes | `programs/risk/src/matching.rs` `MAX_QUOTES` is 64, checked in `programs/risk/src/lib.rs` | Located. Not executed |
| Heartbeat facts | `crates/notify/src/lib.rs` `Heartbeat` is slot, ts, last, market, ok. `Event` is ts, kind, market | Located. Not executed |
| Keeper checkpoint | `programs/market/src/lib.rs` `commit_book` is the instruction named in SUB-ARCH-TRD §7.1. IX-025 is the interaction. It records a delegated book and does not move vault USDC. The CLI keeper calls it. A fill does not wait for that commit | Located. Not executed. No PAC scenario |
| Trading book and session | `programs/market` | Unit named by SUB-ARCH-TRD §10. Not re-executed here |
| Custody movements | `programs/vault` | Unit named by SUB-ARCH-CUS §10. Not re-executed here |
| Resolution case | `programs/resolution` | Unit named by SUB-ARCH-RES §10. Not re-executed here |
| Projection, portfolio, operations read | `crates/services/readpath` | Unit named by SUB-ARCH-READ §10. Not re-executed here |
| Listing and review | Market API routes owned by Catalog in SUB-ARCH-CAT §7 | Not re-executed here |

A passing PAC scenario is not claimed for any row.

# 5. Verification Mapping

Every SRS requirement in §3 names a PAC scenario, except the keeper-checkpoint limb of SYS-IF-007 and SYS-OP-001. That limb's expected results are AC-TRD-020 and AC-TRD-021. PAC-CPM-001 1.0.2 has no scenario that runs them. Trading SRS §12 records the gap. None of the named scenarios was executed for this matrix. Verification coverage is planned, not demonstrated.

# 6. Coverage Analysis

SYS-FR-001 through SYS-FR-030 each have a primary SRS statement. Each supporting subsystem named in SYS-REQ-CPM-001 §9 has a supporting statement in §3 of this matrix. SYS-NFR-001, SYS-NFR-002, SYS-NFR-003, SYS-NFR-005, SYS-NFR-006, SYS-NFR-007, SYS-NFR-009, SYS-NFR-010, and SYS-NFR-013 have SRS statements.

Counted from the requirement headings in the eight SRS documents: 71 functional requirements, 28 interface requirements, and 9 non-functional requirements. The added identifiers are TRD-SRS-FR-015 and TRD-SRS-IF-006. Interface and non-functional identifiers are included in each SRS §11. The functional inventories in §3.1 are the functional subset of that count.

# 7. Unallocated Requirements

These system requirements stay allocated as the system specification already states. They are not missing subsystem behavior.

| System ID | Why it has no single subsystem owner |
|---|---|
| SYS-NFR-004 | The system specification owns the prohibition. Every SRS §2.5 repeats that it introduces no monthly availability percentage. |
| SYS-NFR-008 | Documentation rule. Each SRS §7 cites BR-CPM-001 and does not restate a formula. |
| SYS-NFR-011 | No subsystem owns a conformance number. Every SRS §2.5 states none. |
| SYS-NFR-012 | The web client is a deployment unit. SYS-IF-006 remains its requirement. |
| SYS-IF-002 | Each of Trading, Risk Capital, Custody, and Resolution states that its own settlement-chain actions are outside the fill budget. No new owner is created. |
| SYS-IF-006 | The client is not a subsystem. Screens call the subsystem that owns the data. |

# 8. Unverified Requirements

Every row in §3 is unverified at this baseline. The acceptance identifier is the planned evidence. Executing it belongs to a later verification gate.

# 9. Change Impact Analysis

SUB-ARCH-TRD is 1.0.4 and SYS-INT-CPM-001 is 1.0.4 for IX-025. The other seven architectures remain 1.0.3. G4-CPM-001 1.6.0 approves those two deltas. A later change to a system requirement requires a change to the SRS row in §3 and to the SRS that states it. A later SDS must cite the SRS identifier and must not invent a behavior that has no row here.
