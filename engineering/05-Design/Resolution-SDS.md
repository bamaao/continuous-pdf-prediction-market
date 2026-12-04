# Resolution Software Design Specification

**Document ID:** SUB-SDS-RES
**Version:** 1.0.2
**Status:** Baselined
**Owner:** Software Architect
**Author:** Software Designer
**Reviewers:** Design Reviewer
**Created:** 2026-12-04
**Last Updated:** 2026-12-04

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-04 | Software Designer | Resolution case from SUB-SRS-RES, `programs/resolution`, and the evidence blob route. |
| 1.0.1 | 2026-12-04 | Software Designer | Added the RES-CMP-002 component block. A-G5-006. |
| 1.0.2 | 2026-12-04 | Software Designer | Related-document pins updated. A-G5-008. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Software Architect | Approved | 2026-12-04 |
| Technical Reviewer | Design Reviewer | Complete | 2026-12-04 |
| Approver | Software Architect | Approved | 2026-12-04 |

G5-CPM-001 1.8.0 approves this text. The approval does not change the body and does not open a new version.

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| SUB-ARCH-RES | Resolution Architecture | 1.0.3 |
| SUB-SRS-RES | Resolution SRS | 1.0.2 |
| ICD-CPM-001 | Interface Control Document | 1.0.3 |
| DB-CPM-001 | Database Design Specification | 1.0.2 |
| SUB-SDS-CUS | Custody Software Design Specification | 1.0.2 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |

# 1. Introduction

## 1.1 Purpose

Define the resolution case, the stored phase byte, and the point at which one recovery rate may be written.

## 1.2 Scope

Committee submit, challenge, vote, finalize, platform write, and platform void. Evidence bytes are a blob. The keeper checkpoint is not a resolution command. SUB-ARCH-TRD owns that command.

## 1.3 References

SUB-ARCH-RES §5.1. IX-011, IX-012, IX-019, IX-023. BR-007, BR-008, BR-009, BR-013, BR-014, BR-015 are cited and not copied.

# 2. Design Overview

## 2.1 Design Objectives

One case per market. One published rate for every winner, or a void or explicit failure that does not use that rate. No oracle write. Comments and country headers do not change the case.

## 2.2 Design Principles

`programs/resolution/src/machine.rs` is a pure function from a case snapshot and an event to an effect. Instructions apply the effect and then write the account. The machine does not call the vault.

## 2.3 Architecture Constraints

IX-023 reads market id, outcome domain, and report window from the trading market account. Density is not copied onto the case. The rate number is stored on the market ledger by the publication step in SUB-SDS-CUS. This context decides whether publication is allowed.

# 3. Software Structure

## 3.1 Package Structure

| Path | Role |
|---|---|
| `programs/resolution/src/machine.rs` | Domain state machine |
| `programs/resolution/src/lib.rs` | Instruction application service |
| `crates/services/readpath/src/api.rs` | Evidence blob HTTP port |

## 3.2 Module Structure

The machine has no Anchor types. The program adapts accounts into a `Case` snapshot, calls `apply`, and writes `phase` and the outcome fields.

## 3.3 Component Structure

RES-CMP-001 case instructions. RES-CMP-002 evidence blob. RES-CMP-003 is the decision that a rate may be published. The arithmetic of BR-008 is `crates/math` `recovery_rate`, invoked only by the custody publication step.

## 3.4 Dependency Structure

Reads the trading market account. Does not own the board. Evidence HTTP does not write the case.

# 4. Detailed Component Design

## 4.1 Component Inventory

RES-CMP-001, RES-CMP-002, RES-CMP-003.

## 4.2 Component Responsibilities

### RES-CMP-001: Resolution case

**Purpose:** Move one market's case.

**Responsibilities:** Enforce window, committee membership, and the machine. Persist one phase byte.

**Inputs:** Outcome, evidence hash, member or platform signature, clock, trading market account.

**Outputs:** Updated case, or `ResError` and no phase change.

**Dependencies:** IX-023 on open.

**Public Interfaces:** `open`, `submit_result`, `challenge`, `vote`, `finalize`, `void_resolution`, `admin_submit_result`, `admin_void_resolution`.

**Internal Processing:** ALG-RES-001.

**Data Access:** The resolution account. DB-CPM-001.

**State Management:** The phase byte in §5.8.

**Error Handling:** `BadPhase`, `NotReporter`, `NotAdmin`, `BadWindow`, `BondNotLocked`, `MustVoid`. A rejected instruction does not publish a rate.

**Security Considerations:** Submit, challenge, and vote require a committee member. Platform write and platform void require `signer == market.platform`.

**Related SRS Requirements:** RES-SRS-FR-001, RES-SRS-FR-002, RES-SRS-FR-003, RES-SRS-FR-006, RES-SRS-IF-001, RES-SRS-IF-002, RES-SRS-IF-003.

**Related Test Cases:** TC-RES-FR-001, TC-RES-FR-002, TC-RES-FR-003, TC-RES-FR-006, TC-RES-IF-001, TC-RES-IF-002, TC-RES-IF-003.

### RES-CMP-003: Publication gate

**Purpose:** Allow one rate only for a final outcome that is not void and not an explicit failure.

**Responsibilities:** Expose `phase == Finalized` and `refunds_due == false` as the only gate the ledger publication may pass. Refuse a second rate.

**Inputs:** The case account.

**Outputs:** The gate. The number is written by custody `begin_settle`, once.

**Dependencies:** SUB-SDS-CUS ALG-CUS-004.

**Public Interfaces:** The case fields read by `compute_begin`.

**Internal Processing:** No second call to `recovery_rate` lives in this program.

**Data Access:** Read of the case. No write of `rho`.

**State Management:** Finalized is terminal in the machine.

**Error Handling:** Any other phase fails custody publication with `NotFinalized` or `RefundsDue`.

**Security Considerations:** The gate is an account field, not a client argument.

**Related SRS Requirements:** RES-SRS-FR-004, RES-SRS-FR-005, RES-SRS-FR-007, RES-SRS-IF-004.

**Related Test Cases:** TC-RES-FR-004, TC-RES-FR-005, TC-RES-FR-007, TC-RES-IF-004.

### RES-CMP-002: Evidence blob

**Purpose:** Store evidence bytes and return the hash a case may cite.

**Responsibilities:** Accept the bytes on the evidence route. Return the hash. Do not open a case and do not write the outcome.

**Inputs:** Raw bytes for a market.

**Outputs:** `{ "hash": "hex" }` or the stored bytes for that hash.

**Dependencies:** None on the case account. The case stores the hash, not the bytes.

**Public Interfaces:** API-RES-001. IX-019.

**Internal Processing:** The same bytes return the same hash. A second post does not open a second case.

**Data Access:** The blob store. Not the resolution account.

**State Management:** Content addressed. No case transition.

**Error Handling:** An unknown hash on read is 404.

**Security Considerations:** The blob is not the outcome. RES-SRS-FR-008.

**Related SRS Requirements:** RES-SRS-FR-008, RES-SRS-IF-001.

**Related Test Cases:** TC-RES-FR-008, TC-RES-IF-001.

## 4.3 Component Interfaces

IX-011 is submit, challenge, and vote. IX-012 is `admin_submit_result` and `admin_void_resolution`. IX-019 is `POST /v1/markets/{market}/evidence`. The hash may be cited by the case. The bytes are not the outcome. IX-023 is the account read inside `open`.

## 4.4 Processing Logic

### ALG-RES-001: Apply a case event

**Purpose:** Keep the architecture lifecycle and the stored byte aligned.

**Inputs:** Snapshot and one event.

**Outputs:** One effect, or a machine error string mapped to `BadPhase`.

**Preconditions:** The signer rule for that instruction has already passed.

**Algorithm:**

1. Terminal phases Finalized, Failed, and Voided reject every event.
2. Submit requires the report window: `close_ts <= now < report_deadline` and `now >= report_open_ts`, and phase Open. Effect BecomeProposed. The instruction stores Proposed, the outcome, and the evidence hash.
3. Challenge requires Proposed and an open challenge window. Effect BecomeVoting. The instruction stores Voting.
4. Vote records one ballot while Voting and `now < vote_end`. It does not by itself finalize.
5. Finalize selects the event from the stored phase. A reached threshold finalizes that side. Neither threshold at `vote_end` returns AwaitAdmin.
6. AwaitAdmin stores phase Open again, sets `report_deadline` to now, and clears the proposal. That stored Open, with the window already closed, is WaitingForPlatform. It is not a seventh phase byte.
7. AdminSubmit and AdminVoid require phase Open, `report_deadline <= now < grace_end`, and the platform signer. AdminSubmit stores Finalized and `slash_due`. AdminVoid stores Voided, `refunds_due`, and `slash_due` false. Bond amounts follow BR-015 and are not restated here.
8. ReportTimeout after the grace stores Failed, `refunds_due`, and `slash_due` only when nobody submitted.
9. A committee void follows the machine's Void event. After `close_ts` the committee void is rejected. The platform void is step 7.

**Complexity:** One account write.

**Failure Conditions:** The machine error aborts. No partial outcome is stored.

**Security Considerations:** Platform key only on step 7.

**Test Requirements:** TC-RES-FR-001, TC-RES-FR-002, TC-RES-FR-003.

# 5. Domain and Business Logic Design

## 5.1 Domain Model

One ResolutionCase. SUB-ARCH-RES §5.2.

## 5.2 Aggregates

### AGG-RES-001: ResolutionCase

**Consistency Boundary:** Outcome, challenge, votes, and the published decision of one market.

**Ubiquitous Language Terms:** Resolution case. Waiting. Explicit failure. Void. Platform timeout. Report window. Realized outcome.

**Entities:** Vote ballots.

**Value Objects:** Realized outcome, evidence hash, published rate. The rate is absent on this account. Its single stored number is `Board.rho_raw` after publication.

**Invariants:** No oracle write. Submission only in the window and only by a committee member. A missed threshold waits. One rate for all winners, or void or explicit failure that does not use the rate. Comments and country headers are not fields.

**Domain Events:** OutcomeSubmitted, Challenged, Voted, WaitingForPlatform, RatePublished, Voided, ExplicitlyFailed.

**Repository Contract:** One resolution PDA per market. `open` fails if the case exists. There is no SQL repository.

**Related SRS Requirements:** RES-SRS-FR-001 through RES-SRS-FR-008.

## 5.3 Entities and Value Objects

Stored `Phase`: Open 0, Proposed 1, Voting 2, Finalized 3, Failed 4, Voided 5.

| Architecture name | Stored phase |
|---|---|
| Case opened, and WaitingForPlatform after AwaitAdmin | Open |
| Submitted | Proposed |
| Challenged and voting | Voting |
| Rate may be published | Finalized, `refunds_due` false |
| Explicit failure | Failed, `refunds_due` true |
| Void | Voided, `refunds_due` true |

## 5.4 Domain Services

`machine::apply`. The rate function `recovery_rate` is BR-008's implementation and is not called in this crate. RES-CMP-003 is the domain decision that publication is allowed. It is distinct from the custody application service that writes the number.

## 5.5 Application Services

Each instruction in §4.2 loads accounts, checks the signer, calls `apply`, and writes fields. Evidence upload is a separate application service and does not call `apply`.

## 5.6 Domain Events

WaitingForPlatform is the AwaitAdmin effect, stored as Open with the report deadline set to now. RatePublished is not a resolution instruction. It is the successful custody publication that passed RES-CMP-003. ExplicitlyFailed is phase Failed. Voided is phase Voided.

## 5.7 Business Invariants

BR-007, BR-008, BR-009, BR-013, BR-014, BR-015. A-003. This section does not restate the rate formula or the bond split.

## 5.8 State Machines

```mermaid
stateDiagram-v2
    [*] --> Open
    Open --> Proposed: committee submit
    Proposed --> Voting: challenge
    Voting --> Finalized: threshold met
    Voting --> Open: AwaitAdmin stored as WaitingForPlatform
    Open --> Finalized: platform writes
    Open --> Voided: platform voids
    Open --> Failed: grace elapsed
    Finalized --> [*]
    Failed --> [*]
    Voided --> [*]
```

The diagram uses the stored byte. WaitingForPlatform is the Open state entered from Voting by step 6 of ALG-RES-001.

## 5.9 Algorithms

ALG-RES-001.

| Requirement | Design |
|---|---|
| RES-SRS-FR-001 | Submit in the window by a member, with a bond lock. IX-023 on open. |
| RES-SRS-FR-002 | Challenge, vote, and AwaitAdmin. A missed threshold is not Failed. |
| RES-SRS-FR-003 | AdminSubmit and AdminVoid after the deadline, platform signer only. |
| RES-SRS-FR-004 | RES-CMP-003. One write of the rate on the ledger, before payout. |
| RES-SRS-FR-005 | The case does not store a per-ticket rate. Publication writes one `rho_raw`. |
| RES-SRS-FR-006 | Failed and Voided set `refunds_due` and do not pass RES-CMP-003. |
| RES-SRS-FR-007 | Realized liability is an input of the later publication. This program does not price it. |
| RES-SRS-FR-008 | No comment or country field on the case. Evidence bytes are not the outcome. |
| RES-SRS-IF-001 | `submit_result`. |
| RES-SRS-IF-002 | `challenge` and `vote`. |
| RES-SRS-IF-003 | `admin_submit_result` and `admin_void_resolution`. |
| RES-SRS-IF-004 | The publication gate read by custody. |
| RES-SRS-NFR-001 | These instructions are not on the 10 ms fill budget. |

# 6. Data Design

## 6.1 Logical Data Model

ResolutionCase as §5.2. The rate value object is stored on the market ledger, which is custody's aggregate. This is one number, not a second case.

## 6.2 Physical Data Model

Resolution account fields include phase, votes, deadlines, proposer, challenger, outcomes, evidence hash, `refunds_due`, `slash_due`. DB-CPM-001.

## 6.3 Database Schema

No PostgreSQL table is owned here. `resolution_proj` is a read-model copy. Evidence bytes may be stored as a blob by the Market API and are not the case.

## 6.4 Indexes and Constraints

One case per market. One vote account per voter per case. `ballot.cast` rejects a second vote.

## 6.5 Data Access Strategy

Instructions load the case and the trading market account together. They do not load listing rows.

# 7. API and Interface Design

## 7.1 Internal APIs

`machine::apply`.

## 7.2 External APIs

Chain instructions and API-RES-001 for evidence bytes.

## 7.3 Events

Account changes. An inbox kind may be appended by the keeper. The kind is not the rate.

## 7.4 Serialization

Anchor outcome enum. Evidence hash is 32 bytes. The blob is outside the account.

# 8. Error Handling

Machine errors become `ResError::BadPhase` or `AwaitingAdmin`. Signer failures become `NotReporter` or `NotAdmin`. None of these writes `rho_raw`.

# 9. Security Design

Committee membership and the platform key. SEC-CPM-001. A trading session is not a signer of these instructions.

# 10. Concurrency and Transaction Design

One case account is the consistency boundary of a dispute step. Publication of the rate is a later custody transaction that reads this account. A second `open` does not create a second case.

# 11. Logging and Observability

Chain errors. The read model projects the phase. The projection is not the case.

# 12. Configuration Management

Windows are copied from the trading market at `open` via IX-023. They are not a second configured close time.

# 13. Deployment Considerations

Settlement chain. Evidence HTTP is the Market API. SUB-ARCH-RES §10.

# 14. Design Traceability

| Requirement | Design element | Test |
|---|---|---|
| RES-SRS-FR-001 | ALG-RES-001 step 2 | TC-RES-FR-001 |
| RES-SRS-FR-002 | ALG-RES-001 steps 3 to 6 | TC-RES-FR-002 |
| RES-SRS-FR-003 | ALG-RES-001 step 7 | TC-RES-FR-003 |
| RES-SRS-FR-004 | RES-CMP-003 | TC-RES-FR-004 |
| RES-SRS-FR-005 | §5.3 | TC-RES-FR-005 |
| RES-SRS-FR-006 | §5.3 | TC-RES-FR-006 |
| RES-SRS-FR-007 | §5.9 | TC-RES-FR-007 |
| RES-SRS-FR-008 | §5.9 | TC-RES-FR-008 |
| RES-SRS-IF-001 | `submit_result` | TC-RES-IF-001 |
| RES-SRS-IF-002 | `challenge`, `vote` | TC-RES-IF-002 |
| RES-SRS-IF-003 | admin instructions | TC-RES-IF-003 |
| RES-SRS-IF-004 | publication gate | TC-RES-IF-004 |
| RES-SRS-NFR-001 | §5.9 | TC-RES-NFR-001 |

# 15. Open Issues

None in this context. The refund of cost paid on void and explicit failure is custody ALG-CUS-006. The publication arithmetic is custody ALG-CUS-004 under this gate.
