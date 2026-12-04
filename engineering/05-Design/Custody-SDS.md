# Custody Software Design Specification

**Document ID:** SUB-SDS-CUS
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
| 1.0.0 | 2026-12-04 | Software Designer | User vault and market ledger from SUB-SRS-CUS and `programs/vault`. |
| 1.0.1 | 2026-12-04 | Software Designer | Closed OI-SDS-001. `compute_refund` and `refund_position` follow ALG-CUS-006. Added CUS-CMP-002 and CUS-CMP-004. |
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
| SUB-ARCH-CUS | Custody Architecture | 1.0.3 |
| SUB-SRS-CUS | Custody SRS | 1.0.0 |
| ICD-CPM-001 | Interface Control Document | 1.0.3 |
| DB-CPM-001 | Database Design Specification | 1.0.2 |
| SEC-CPM-001 | Security Specification | 1.0.4 |
| SUB-SDS-RES | Resolution Software Design Specification | 1.0.2 |
| SUB-SDS-TRD | Trading Software Design Specification | 1.0.3 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |

# 1. Introduction

## 1.1 Purpose

Define how Custody holds USDC, debits a fill, locks quote collateral, and pays only after Resolution allows a rate or a refund.

## 1.2 Scope

`programs/vault`. Deposit, withdraw, locks, the market ledger, fee claim, payout, refund, surplus, and the adjustment tap. This context does not choose the realized outcome.

## 1.3 References

SUB-ARCH-CUS §5.1. IX-007, IX-009, IX-013. BR-007, BR-008, BR-010, BR-011, BR-012, BR-014, BR-022 are cited and not copied.

# 2. Design Overview

## 2.1 Design Objectives

One user vault per wallet. One market ledger per market. Only the configured USDC mint. Payout uses one stored rate. Void and explicit failure credit cost paid and do not use that rate.

## 2.2 Design Principles

Domain functions in `settle.rs` and `accounting` enforce the rules. Instructions are application services. A screen cannot sign a withdraw. The mint compare is the USDC gate.

## 2.3 Architecture Constraints

The ledger is not delegated. PostgreSQL vault views are read-model copies and are not this aggregate. Surplus movements follow BR-011 without restating the split.

# 3. Software Structure

## 3.1 Package Structure

| Path | Role |
|---|---|
| `programs/vault/src/lib.rs` | Instructions and `UserVault` |
| `programs/vault/src/settle.rs` | Ledger domain services |
| `programs/vault/src/mint.rs` | USDC mint constant |
| `programs/vault/src/views.rs` | Account views used by settlement math |

## 3.2 Module Structure

`accounting::debit_available`, `lock_add`, and `credit` are domain services. `compute_begin` is the publication application of BR-008 onto the ledger. `payout` reads the stored field and does not call `recovery_rate`. Instructions in `lib.rs` are application services.

## 3.3 Component Structure

CUS-CMP-001 user vault. CUS-CMP-002 market ledger. CUS-CMP-003 payout and refund. CUS-CMP-004 fee claim.

## 3.4 Dependency Structure

Buy debit is invoked by Trading. Quote lock is invoked by Risk. Publication reads the resolution case and does not replace it. The mint is Circle USDC, selected by build feature. The program does not create that mint.

# 4. Detailed Component Design

## 4.1 Component Inventory

CUS-CMP-001 through CUS-CMP-004.

## 4.2 Component Responsibilities

### CUS-CMP-001: UserVault

**Purpose:** One wallet's USDC buckets.

**Responsibilities:** Deposit, withdraw available, lock, and release. Refuse a withdraw of locked funds. Refuse a non-USDC mint.

**Inputs:** Owner signature and an amount.

**Outputs:** Updated buckets, or `VaultError`.

**Dependencies:** The mint constant.

**Public Interfaces:** `deposit`, `withdraw`, `reserve`, `release`, `lock_trade`, `unlock_trade`, bond instructions.

**Internal Processing:** ALG-CUS-001.

**Data Access:** `UserVault` account and the vault token account.

**State Management:** Amounts, not a market lifecycle.

**Error Handling:** `WrongMint`, `NotOwner`, `InsufficientAvailable`, `ZeroAmount`.

**Security Considerations:** SEC-003. The owner signature is required. The operations screen does not build these instructions.

**Related SRS Requirements:** CUS-SRS-FR-001, CUS-SRS-FR-010, CUS-SRS-FR-012, CUS-SRS-FR-013, CUS-SRS-IF-001, CUS-SRS-IF-004.

**Related Test Cases:** TC-CUS-FR-001, TC-CUS-FR-010, TC-CUS-FR-012, TC-CUS-FR-013, TC-CUS-IF-001, TC-CUS-IF-004.

### CUS-CMP-003: Payout and refund

**Purpose:** Apply the published rate, or refund cost paid.

**Responsibilities:** Pay a winner from `Board.rho_raw` only. On void or explicit failure, credit cost paid and do not read or write a recovery rate.

**Inputs:** The case phase and the position.

**Outputs:** A user-vault credit and a claim record, or an error.

**Dependencies:** RES-CMP-003 for the winner path. BR-014 for the refund path.

**Public Interfaces:** `begin_settle`, `begin_refund`, `payout`, `payout_skellam`, `refund_position`.

**Internal Processing:** ALG-CUS-004 and ALG-CUS-006.

**Data Access:** `Board`, `Claim`, position, resolution account.

**State Management:** Board phase idle, settled, or refund.

**Error Handling:** `NotFinalized`, `RefundsDue`, `AlreadyClaimed`, `NoSurplus`.

**Security Considerations:** A second claim does not pay twice.

**Related SRS Requirements:** CUS-SRS-FR-005, CUS-SRS-FR-006, CUS-SRS-FR-011, CUS-SRS-IF-002.

**Related Test Cases:** TC-CUS-FR-005, TC-CUS-FR-006, TC-CUS-FR-011, TC-CUS-IF-002.

### CUS-CMP-002: Market ledger

**Purpose:** One board per market.

**Responsibilities:** Hold `rho_raw`, phase, fees, and the settlement figures. Publication writes the rate once. The refund path does not write `rho_raw`.

**Inputs:** A synced market account and a resolution case.

**Outputs:** Board phase settled or refund. A refund leaves the fee ledger in place.

**Dependencies:** ALG-CUS-004 and ALG-CUS-006. `recovery_rate` is called only by publication.

**Public Interfaces:** `begin_settle` and `begin_refund`.

**Internal Processing:** `compute_begin` for the rate. `compute_refund` for the refund phase.

**Data Access:** The board account. Not a projection row.

**State Management:** Idle, then settled or refund. A second publication hits `AlreadySettled`.

**Error Handling:** `NotFinalized`, `RefundsDue`, `BoardNotSynced`, `DirtyWide`.

**Security Considerations:** The rate is not a client argument.

**Related SRS Requirements:** CUS-SRS-FR-005, CUS-SRS-FR-006, CUS-SRS-FR-011.

**Related Test Cases:** TC-CUS-FR-005, TC-CUS-FR-006, TC-CUS-FR-011.

### CUS-CMP-004: Fee claim

**Purpose:** Move accrued fees to the platform vault.

**Responsibilities:** ALG-CUS-007. The claim does not credit the adjustment tap or the cover pool.

**Inputs:** Platform signature and a board in the settled or refund phase.

**Outputs:** `fees_accrued` moved to platform available.

**Dependencies:** The platform key on the market.

**Public Interfaces:** `claim_fees`.

**Internal Processing:** Require the platform signer, credit the platform vault, set the ledger fees to zero.

**Data Access:** The board and the platform user vault.

**State Management:** Allowed after settle and after refund. Rejected while idle.

**Error Handling:** `NotFinalized` while the board is idle.

**Security Considerations:** SEC-003. A non-platform signer is rejected.

**Related SRS Requirements:** CUS-SRS-FR-007.

**Related Test Cases:** TC-CUS-FR-007.

## 4.3 Component Interfaces

IX-007 is `credit_trade` or `credit_er_trade` for cost and fee. The payer's available or trade-pending decreases. Custody does not reprice. IX-009 is `reserve` of the quote capacity. IX-013 is publication, payout, refund, and surplus. The rate argument of IX-013 is the stored `rho_raw`, not a client-supplied rate.

## 4.4 Processing Logic

### ALG-CUS-001: Deposit and withdraw

**Purpose:** CUS-SRS-FR-001 and CUS-SRS-FR-013.

**Inputs:** Amount, owner signature, mint.

**Outputs:** Available increased or decreased.

**Preconditions:** The mint equals `USDC_MINT`. Withdraw amount is covered by available after locks.

**Algorithm:**

1. Compare the mint to `USDC_MINT`. Mainnet and devnet constants live in `mint.rs`. A mismatch is `WrongMint`.
2. Deposit credits available.
3. Withdraw debits available only. `reserved`, `trade_pending`, and `bond` are not available.
4. No HTTP route in the Market API submits this instruction.

**Complexity:** One token transfer and one account update.

**Failure Conditions:** The errors in §4.2. No bucket moves on failure.

**Security Considerations:** SEC-003.

**Test Requirements:** TC-CUS-FR-001, TC-CUS-FR-013.

### ALG-CUS-004: Publish one rate

**Purpose:** CUS-SRS-FR-005 and RES-SRS-FR-004. The rule is BR-008. This algorithm does not restate the formula.

**Inputs:** A resolution case, the market, the grid, the risk book, and an idle board.

**Outputs:** `Board.rho_raw` set once, board phase settled. Or an error and an unchanged rate.

**Preconditions:** Case phase is Finalized, `refunds_due` is false, market status is the settled status, and board revenue, fees, and cost basis match the market. RES-CMP-003.

**Algorithm:**

1. Refuse any other case phase.
2. Call `crates/math` `recovery_rate` once. Store the result on `Board.rho_raw`.
3. Do not store a per-ticket rate.
4. `payout` and `payout_skellam` read `rho_raw` and call `payout_floor`. They do not call `recovery_rate`.
5. A second `begin_settle` hits `AlreadySettled`.

**Complexity:** One ledger transaction.

**Failure Conditions:** `NotFinalized`, `RefundsDue`, `BoardNotSynced`, `DirtyWide`. No rate is written.

**Security Considerations:** The rate is not a client argument.

**Test Requirements:** TC-CUS-FR-005, TC-RES-FR-004.

### ALG-CUS-006: Refund cost paid

**Purpose:** CUS-SRS-FR-006. The commercial rule is BR-014.

**Inputs:** A void or explicit-failure case, and each position's cost paid.

**Outputs:** Available credited by that position's cost paid. `Board.rho_raw` is not written by this path. `recovery_rate` is not called.

**Preconditions:** The case is Failed or Voided and `refunds_due` is set. The market is void. The board is idle and synced.

**Algorithm:**

1. Refuse a Finalized case on this path.
2. Do not call `recovery_rate`.
3. Do not copy a winner rate onto the board.
4. For each position, credit `cost_paid` once. A second refund hits the claim record.
5. Leave the fee ledger claimable by the platform. The claim does not move the adjustment tap or the cover pool.

**Complexity:** One credit per position.

**Failure Conditions:** Wrong phase. Already claimed. No partial rate is stored.

**Security Considerations:** The credit is not a winner payout.

**Test Requirements:** TC-CUS-FR-006.

### ALG-CUS-007: Fee claim

**Purpose:** CUS-SRS-FR-007.

**Inputs:** Platform signature.

**Outputs:** Fee ledger decreased, platform available increased. Tap and cover pool unchanged.

**Preconditions:** Board phase is settled or refund. Refund includes void. A non-platform signer is rejected.

**Algorithm:**

1. Require the platform signer.
2. Credit `fees_accrued` to the platform vault and set the ledger fees to zero.
3. Do not credit `AdjustPool` or `LossPool` from this function.

**Complexity:** One transfer.

**Failure Conditions:** `NotFinalized` while the board is still idle. That rejection keeps the ledger aligned with the market account. The acceptance that matters for the requirement is the claim after void, which is the refund phase.

**Security Considerations:** SEC-003.

**Test Requirements:** TC-CUS-FR-007.

# 5. Domain and Business Logic Design

## 5.1 Domain Model

UserVault and MarketLedger. SUB-ARCH-CUS §5.2.

## 5.2 Aggregates

### AGG-CUS-001: UserVault

**Consistency Boundary:** One wallet's buckets.

**Ubiquitous Language Terms:** User vault. Available.

**Entities:** Bond lock. Claim record, so a second claim does not pay twice.

**Value Objects:** USDC minor units.

**Invariants:** Withdraw cannot take locked funds. Only USDC. A lock for market A is not available to market B.

**Domain Events:** Deposited, Withdrawn, Locked, Released.

**Repository Contract:** User vault PDA. No SQL repository.

**Related SRS Requirements:** CUS-SRS-FR-001, CUS-SRS-FR-010, CUS-SRS-FR-012, CUS-SRS-FR-013.

### AGG-CUS-002: MarketLedger

**Consistency Boundary:** One market's pots: trading revenue, fee ledger, surplus pots, adjustment tap, cover pool.

**Ubiquitous Language Terms:** Market ledger. Fee ledger. Published rate.

**Entities:** Board, board tap, claim.

**Value Objects:** Amounts. `rho_raw` after ALG-CUS-004 only.

**Invariants:** Fees are platform-claimable and do not themselves fill the tap or the cover pool. Surplus moves only as BR-011 states. The tap stays inside BR-012. Payout before a published rate pays nothing. Void and explicit failure refund cost paid and do not use the rate.

**Domain Events:** FeeClaimed, WinnerPaid, CostRefunded, SurplusMoved.

**Repository Contract:** Board PDA, AdjustPool, LossPool, BoardTap, Claim PDA.

**Related SRS Requirements:** CUS-SRS-FR-002 through CUS-SRS-FR-011.

## 5.3 Entities and Value Objects

`UserVault` fields: owner, available, reserved, risk_pnl, bond, cover_paid, trade_pending. `Board.rho_raw` is the published rate after ALG-CUS-004 and is absent, as a used rate, on the refund path.

## 5.4 Domain Services

Debit available, lock, release, credit trading revenue, credit fees. `recovery_rate` is called only by ALG-CUS-004. `payout_floor` applies a rate it is given. Surplus functions `pay_surplus_lp_inner`, `pay_surplus_platform_inner`, and `pay_surplus_cover_inner` run only when the published rate is 1, as their `NoSurplus` check states, and they follow BR-011 without copying the split.

## 5.5 Application Services

The instruction handlers. They are not the domain rules. `begin_settle` is the application service that commits ALG-CUS-004. `begin_refund` and `refund_position` commit ALG-CUS-006.

## 5.6 Domain Events

WinnerPaid is a payout that read `rho_raw`. CostRefunded is ALG-CUS-006. SurplusMoved exists only when BR-011 says surplus exists. FeeClaimed does not emit a tap movement.

## 5.7 Business Invariants

BR-010, BR-011, BR-012, BR-022, and the payout precondition in BR-007. Quoted premium remains a cap on the no-draw surplus pot. This sentence cites the rule. It does not replace BR-011.

## 5.8 State Machines

User vault buckets move by amount. The board moves idle, then settled after ALG-CUS-004, or idle then refund after ALG-CUS-006. Surplus runs only from settled when the stored rate is 1.

## 5.9 Algorithms

ALG-CUS-001, ALG-CUS-004, ALG-CUS-006, ALG-CUS-007.

| Requirement | Design |
|---|---|
| CUS-SRS-FR-001 | ALG-CUS-001. |
| CUS-SRS-FR-002 | IX-007 debits the payer for cost and fee inside the buy transaction. |
| CUS-SRS-FR-003 | IX-009 reserves capacity on that market's quote. |
| CUS-SRS-FR-004 | Bond lock instructions. Slash and release follow BR-015 and are not restated. |
| CUS-SRS-FR-005 | ALG-CUS-004 then `payout_floor` of the stored rate. |
| CUS-SRS-FR-006 | ALG-CUS-006. |
| CUS-SRS-FR-007 | ALG-CUS-007. |
| CUS-SRS-FR-008 | Surplus instructions after a stored rate of 1. The split is BR-011. |
| CUS-SRS-FR-009 | `open_tap` and `set_tap`. The cap check is `TapCap` against the protocol maximum. The maximum is BR-012. |
| CUS-SRS-FR-010 | `WrongMint`. |
| CUS-SRS-FR-011 | Payout uses realized face and the one stored rate. It does not use a theoretical maximum as the paid amount. |
| CUS-SRS-FR-012 | A reserve is bound to the user vault and the market on the quote or the board. It is not a balance of another market. |
| CUS-SRS-FR-013 | ALG-CUS-001 step 4. |
| CUS-SRS-IF-001 | `deposit` and `withdraw`. |
| CUS-SRS-IF-002 | Publication, payout, refund, surplus. |
| CUS-SRS-IF-003 | `claim_fees`. |
| CUS-SRS-IF-004 | Mint compare. |
| CUS-SRS-NFR-001 | These instructions are outside the 10 ms fill budget, except the debit that is inside the buy transaction and is Trading's budget. |

# 6. Data Design

## 6.1 Logical Data Model

The two aggregates. The claim entity is inside the ledger so one position pays once.

## 6.2 Physical Data Model

Chain accounts in DB-CPM-001. Column names on the board are the ledger fields. They are not a second vocabulary for face, cost paid, or recovery rate.

## 6.3 Database Schema

No PostgreSQL table is owned here.

## 6.4 Indexes and Constraints

One user vault per owner. One board per market. One claim per position.

## 6.5 Data Access Strategy

A payout loads the board, the claim, the position, and the user vault. It does not load a listing.

# 7. API and Interface Design

## 7.1 Internal APIs

`compute_begin` for ALG-CUS-004. `compute_refund` and `refund_position` follow ALG-CUS-006. `payout_floor` and the accounting helpers.

## 7.2 External APIs

Chain instructions. No custody HTTP API.

## 7.3 Events

Account changes. The read model may show a vault view. That view is not the aggregate.

## 7.4 Serialization

Anchor u64 amounts. `rho_raw` is an i128 stored on the board.

# 8. Error Handling

`WrongMint`, `InsufficientAvailable`, `NotFinalized`, `AlreadyClaimed`, `NoSurplus`, `TapCap`, `BoardNotSynced`. A failed payout does not mark the claim paid.

# 9. Security Design

SEC-003. Owner signature for deposit and withdraw. Platform signature for fee claim and for cover. CPI from Trading and Risk uses the vault authority PDA, not a browser cookie.

# 10. Concurrency and Transaction Design

The fill debit commits in the buy transaction. Publication commits in `begin_settle`. A claim record makes payout idempotent per position. Surplus pays a quote slot once, tracked by bits on the board.

# 11. Logging and Observability

Chain errors. Operations figures are read from projections, not from a second write in this program.

# 12. Configuration Management

`USDC_MINT` is a compile-time constant. Devnet is a feature. The default production constant is mainnet Circle USDC. `tap_cap_max` is copied from the protocol account.

# 13. Deployment Considerations

Settlement chain only. SUB-ARCH-CUS §10.

# 14. Design Traceability

| Requirement | Design element | Test |
|---|---|---|
| CUS-SRS-FR-001 | ALG-CUS-001 | TC-CUS-FR-001 |
| CUS-SRS-FR-002 | IX-007 | TC-CUS-FR-002 |
| CUS-SRS-FR-003 | IX-009 | TC-CUS-FR-003 |
| CUS-SRS-FR-004 | bond instructions | TC-CUS-FR-004 |
| CUS-SRS-FR-005 | ALG-CUS-004 | TC-CUS-FR-005 |
| CUS-SRS-FR-006 | ALG-CUS-006 | TC-CUS-FR-006 |
| CUS-SRS-FR-007 | ALG-CUS-007 | TC-CUS-FR-007 |
| CUS-SRS-FR-008 | §5.4 | TC-CUS-FR-008 |
| CUS-SRS-FR-009 | `set_tap` | TC-CUS-FR-009 |
| CUS-SRS-FR-010 | `WrongMint` | TC-CUS-FR-010 |
| CUS-SRS-FR-011 | §5.9 | TC-CUS-FR-011 |
| CUS-SRS-FR-012 | AGG-CUS-001 | TC-CUS-FR-012 |
| CUS-SRS-FR-013 | ALG-CUS-001 step 4 | TC-CUS-FR-013 |
| CUS-SRS-IF-001 | deposit, withdraw | TC-CUS-IF-001 |
| CUS-SRS-IF-002 | IX-013 | TC-CUS-IF-002 |
| CUS-SRS-IF-003 | `claim_fees` | TC-CUS-IF-003 |
| CUS-SRS-IF-004 | mint.rs | TC-CUS-IF-004 |
| CUS-SRS-NFR-001 | §5.9 | TC-CUS-NFR-001 |

# 15. Open Issues

None. OI-SDS-001 is closed. `compute_refund` sets the refund phase and does not call `recovery_rate`. `refund_position` credits `cost_paid`.
