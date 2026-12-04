# Risk Capital Software Design Specification

**Document ID:** SUB-SDS-RSK
**Version:** 1.0.1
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
| 1.0.0 | 2026-12-04 | Software Designer | Single risk pool and quote admission from SUB-SRS-RSK and `programs/risk`. |
| 1.0.1 | 2026-12-04 | Software Designer | Related-document pins updated. A-G5-008. |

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
| SUB-ARCH-RSK | Risk Capital Architecture | 1.0.3 |
| SUB-SRS-RSK | Risk Capital SRS | 1.0.0 |
| ICD-CPM-001 | Interface Control Document | 1.0.3 |
| DB-CPM-001 | Database Design Specification | 1.0.2 |
| SUB-SDS-CUS | Custody Software Design Specification | 1.0.2 |
| SUB-SDS-TRD | Trading Software Design Specification | 1.0.3 |

# 1. Introduction

## 1.1 Purpose

Define how one risk pool admits quotes without using rank as an admission test.

## 1.2 Scope

`open_book` and `quote` on `programs/risk`. Rank for later reward is recorded and does not reject. Coverage is not read. The recovery rate is not computed here.

## 1.3 References

SUB-ARCH-RSK §5.1. IX-005, IX-008, IX-009, IX-020. BR-020 and BR-021 are cited and not copied.

# 2. Design Overview

## 2.1 Design Objectives

One pool per market. At most 64 live quotes. Collateral locks on that market only. No quote at or after trading close.

## 2.2 Design Principles

Admission and rank are separate functions. The pool never delegates. Session keys are not the LP signer.

## 2.3 Architecture Constraints

The close time is read from the trading market account inside the risk instruction. Risk does not store a second close time. IX-020.

# 3. Software Structure

## 3.1 Package Structure

| Path | Role |
|---|---|
| `programs/risk/src/lib.rs` | Instructions and accounts |
| `programs/risk/src/matching.rs` | Rank and take, not admission |

## 3.2 Module Structure

The program module is the application service. `matching.rs` is the domain service for reward order. Account structs are the aggregate storage.

## 3.3 Component Structure

RSK-CMP-001 pool and quote instruction. RSK-CMP-002 rank in `matching.rs`. Custody lock is IX-009, not a risk aggregate.

## 3.4 Dependency Structure

Reads `Market` from the trading program. CPI `vault::reserve` for the collateral. Does not call the catalog database.

# 4. Detailed Component Design

## 4.1 Component Inventory

RSK-CMP-001, RSK-CMP-002.

## 4.2 Component Responsibilities

### RSK-CMP-001: Quote admission

**Purpose:** Open the pool and join a quote.

**Responsibilities:** Check the trading account clock, enforce 64, lock collateral, store the quote.

**Inputs:** Market account, capacity, premium, LP signature.

**Outputs:** Quote account and a reserved user vault, or an error and no lock.

**Dependencies:** IX-020, IX-009.

**Public Interfaces:** `open_book`, `quote`. IX-005, IX-008.

**Internal Processing:** ALG-RSK-001.

**Data Access:** `RiskBook`, `Layer`, `Quote`, `LpSeat`. DB-CPM-001 chain accounts.

**State Management:** One book per market. Quote slots live in the layer arrays of length 64.

**Error Handling:** `BookFull`, `Locked`, `BadSize`, `BadLayer`. A rejected quote does not call `reserve`.

**Security Considerations:** The LP signature is the authority. A trading session is not an account on this instruction.

**Related SRS Requirements:** RSK-SRS-FR-001, RSK-SRS-FR-002, RSK-SRS-FR-004, RSK-SRS-FR-005, RSK-SRS-FR-006, RSK-SRS-IF-001, RSK-SRS-IF-002.

**Related Test Cases:** TC-RSK-FR-001, TC-RSK-FR-002, TC-RSK-FR-004, TC-RSK-FR-005, TC-RSK-FR-006, TC-RSK-IF-001, TC-RSK-IF-002.

### RSK-CMP-002: Rank

**Purpose:** Order admitted quotes for later reward.

**Responsibilities:** Sort by cheaper unit premium, then earlier time. Never return a reject of a quote that admission stored.

**Inputs:** Admitted quote views.

**Outputs:** An order. Not an admission bit.

**Dependencies:** None on coverage.

**Public Interfaces:** `matching::rank`.

**Internal Processing:** Sort of quotes already on the layer.

**Data Access:** Read-only over quote views.

**State Management:** Does not clear `quote_live`.

**Error Handling:** Rank has no admission error.

**Security Considerations:** None beyond the stored quotes.

**Related SRS Requirements:** RSK-SRS-FR-003, RSK-SRS-FR-007.

**Related Test Cases:** TC-RSK-FR-003, TC-RSK-FR-007.

## 4.3 Component Interfaces

IX-009 passes the capacity as the lock amount. Custody does not reprice the premium. IX-020 reads `close_ts` and `risk_lock_ts` from the trading account passed into `open_book` and `quote`.

## 4.4 Processing Logic

### ALG-RSK-001: Admit a quote

**Purpose:** RSK-SRS-FR-002, RSK-SRS-FR-004, RSK-SRS-FR-006.

**Inputs:** Layer id, capacity, premium, profit-share bps, clock, market account.

**Outputs:** A live quote slot and a vault reserve, or an error before the CPI.

**Preconditions:** `open_book` has set `book.market` to this market. `d_unit` is positive. `risk_lock_ts` is at or before `close_ts`.

**Algorithm:**

1. Require layer id 0, the single pool layer. Any other layer is `BadLayer`.
2. Require capacity at least `d_unit` and premium greater than zero.
3. Require market status trading, `now < close_ts`, and `now < risk_lock_ts`. Otherwise `Locked`.
4. Find a free slot: a cancelled slot with nothing filled, else the next index. If 64 live slots are full, return `BookFull` and do not reserve.
5. CPI `vault::reserve` for `capacity` on this LP's user vault.
6. Store the quote: LP, capacity, premium, time, `cancelled=false`.
7. Rank is not consulted in steps 1 through 6.

**Complexity:** One transaction. The slot scan is at most 64.

**Failure Conditions:** Any require before step 5 leaves collateral unlocked. A CPI failure aborts the transaction.

**Security Considerations:** The lock amount is the capacity. It is not spent as a buy.

**Test Requirements:** TC-RSK-FR-002, TC-RSK-FR-004, TC-RSK-FR-006.

# 5. Domain and Business Logic Design

## 5.1 Domain Model

One RiskPool. Quotes are entities inside it. SUB-ARCH-RSK §5.2.

## 5.2 Aggregates

### AGG-RSK-001: RiskPool

**Consistency Boundary:** All quotes of one market, committed with the collateral lock.

**Ubiquitous Language Terms:** Risk pool. Quote. Rank. Locked collateral.

**Entities:** Quote: LP public key, size, premium, time, locked amount.

**Value Objects:** Market id, unit premium, layer id 0.

**Invariants:** At most 64 quotes. A valid quote joins. Rank does not gate joining. Collateral does not fund another market. No new quote at or after trading close.

**Domain Events:** PoolOpened, QuoteJoined, QuoteRejected, AuctionLocked.

**Repository Contract:** The book PDA, the layer account, and the quote PDA. There is no SQL repository.

**Related SRS Requirements:** RSK-SRS-FR-001 through RSK-SRS-FR-007.

## 5.3 Entities and Value Objects

`MAX_QUOTES` is 64. `POOL_LAYER` is 0. Unit premium is `premium / capacity` via `math::unit_premium`.

## 5.4 Domain Services

Admission checks in ALG-RSK-001. `matching::rank` orders for reward. Neither calls `recovery_rate`.

## 5.5 Application Services

`open_book` and `quote` are the instruction application services. They load accounts, call the domain checks, and commit. `fill_next` and `cancel_unfilled` are later pool maintenance. They are not a second admission rule and they use the same close-time gate.

## 5.6 Domain Events

PoolOpened on `open_book`. QuoteJoined when step 6 of ALG-RSK-001 commits. QuoteRejected on `BookFull` or `Locked` with no reserve. AuctionLocked is the clock gate, not a separate status byte on the book.

## 5.7 Business Invariants

BR-020 and BR-021. C-006. Coverage figures are not inputs.

## 5.8 State Machines

```mermaid
stateDiagram-v2
    [*] --> Closed
    Closed --> Open: open_book
    Open --> Locked: now >= close_ts or risk_lock_ts
    Open --> Open: quote joined
```

Locked is the trading account clock, not a stored pool phase.

## 5.9 Algorithms

ALG-RSK-001. `matching::rank` is specified as: sort admitted quotes by ascending unit premium, then ascending time. It is not called by `quote`.

| Requirement | Design |
|---|---|
| RSK-SRS-FR-001 | `open_book` binds the book to the trading market. IX-005 carries IX-020. |
| RSK-SRS-FR-002 | ALG-RSK-001 steps 1 through 6. |
| RSK-SRS-FR-003 | RSK-CMP-002 does not reject. |
| RSK-SRS-FR-004 | `free_slot` returns `BookFull` at 64. |
| RSK-SRS-FR-005 | `reserve` locks that LP's vault for this instruction's market. The quote account stores that market id. |
| RSK-SRS-FR-006 | Step 3. |
| RSK-SRS-FR-007 | No coverage account is an input of `quote`. |
| RSK-SRS-IF-001 | `open_book`. |
| RSK-SRS-IF-002 | `quote`. |
| RSK-SRS-NFR-001 | These instructions are settlement-chain transactions. They are not on the 10 ms fill budget. |

# 6. Data Design

## 6.1 Logical Data Model

RiskPool with up to 64 Quote entities.

## 6.2 Physical Data Model

Chain accounts in DB-CPM-001. `quote_live`, `quote_keys`, `quote_cap`, `quote_ts`, and `unit_premia` are arrays of length 64 on the layer. That layout is the aggregate, not a second model.

## 6.3 Database Schema

No PostgreSQL table is owned here. `quote_proj` is a read-model copy.

## 6.4 Indexes and Constraints

The 64-slot arrays are the cap. A cancelled quote with `filled == 0` may reuse a slot. That reuse does not exceed 64 live quotes.

## 6.5 Data Access Strategy

One Solana transaction loads the market, the book, the layer, the quote, the seat, and the user vault.

# 7. API and Interface Design

## 7.1 Internal APIs

`free_slot`, `matching::rank`, `math::unit_premium`.

## 7.2 External APIs

Chain instructions. No catalog HTTP route admits a quote.

## 7.3 Events

Account changes. The read model may project them. The projection is not admission.

## 7.4 Serialization

Anchor accounts. Amounts are u64 USDC minor units.

# 8. Error Handling

`RiskError::BookFull`, `Locked`, `BadSize`, `BadLayer`, `WrongBook`. Each aborts before or with the CPI so no partial lock remains.

# 9. Security Design

LP signature. Session is not authority, as the program module states. SEC-CPM-001.

# 10. Concurrency and Transaction Design

The quote instruction and the vault reserve commit together. A second signature does not add two quotes. IX-008 idempotency is one signature, one quote account.

# 11. Logging and Observability

Chain logs on error. No heartbeat is written here.

# 12. Configuration Management

Program id and seeds `risk`, `layer`, `quote`, `seat`. No environment allowlist.

# 13. Deployment Considerations

Settlement chain only. The risk program is not delegated. SUB-ARCH-RSK §10.

# 14. Design Traceability

| Requirement | Design element | Test |
|---|---|---|
| RSK-SRS-FR-001 | §5.9 | TC-RSK-FR-001 |
| RSK-SRS-FR-002 | ALG-RSK-001 | TC-RSK-FR-002 |
| RSK-SRS-FR-003 | RSK-CMP-002 | TC-RSK-FR-003 |
| RSK-SRS-FR-004 | `MAX_QUOTES` | TC-RSK-FR-004 |
| RSK-SRS-FR-005 | IX-009 | TC-RSK-FR-005 |
| RSK-SRS-FR-006 | ALG-RSK-001 step 3 | TC-RSK-FR-006 |
| RSK-SRS-FR-007 | §5.9 | TC-RSK-FR-007 |
| RSK-SRS-IF-001 | `open_book` | TC-RSK-IF-001 |
| RSK-SRS-IF-002 | `quote` | TC-RSK-IF-002 |
| RSK-SRS-NFR-001 | §5.9 | TC-RSK-NFR-001 |

# 15. Open Issues

None in this context.
