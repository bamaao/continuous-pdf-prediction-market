# Custody Architecture Specification

**Document ID:** SUB-ARCH-CUS
**Version:** 1.0.3
**Status:** Baselined
**Owner:** Subsystem Architect
**Author:** Domain Architect
**Reviewers:** Architecture Reviewer
**Created:** 2026-12-03
**Last Updated:** 2026-12-03

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-03 | Domain Architect | USDC vault and market ledgers. Formulas stay in BR-CPM-001. |
| 1.0.1 | 2026-12-03 | Domain Architect | IX-007 debits the payer for the cost and the fee. |
| 1.0.2 | 2026-12-03 | Domain Architect | Related-document pins follow the 1.0.2 correction set. The debit is unchanged. |
| 1.0.3 | 2026-12-03 | Domain Architect | Related-document pins follow the 1.0.3 correction set. No other statement changed. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | System Architect | Approved | 2026-12-03 |
| Technical Reviewer | Architecture Reviewer | Complete | 2026-12-03 |
| Approver | System Architect | Approved | 2026-12-03 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| SYS-DEC-CPM-001 | System Decomposition Specification | 1.0.3 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |
| ADR-CPM-001 | Architecture Decision Records | 1.0.3 |

# 1. Introduction

## 1.1 Purpose

Define the Custody bounded context.

## 1.2 Scope

USDC balances, locks, fees, payout, refund, surplus pots, and the adjustment tap. Not pricing and not the recovery-rate definition.

## 1.3 References

SYS-FR-002, SYS-FR-021, SYS-FR-022, SYS-FR-023, SYS-FR-024. BR-008, BR-010, BR-011, BR-012, BR-022. ADR-004. C-001.

# 2. Subsystem Overview

## 2.1 Responsibilities

Hold USDC, move only available funds on withdraw, lock what other contexts ask to lock, pay winners at the published rate, refund cost paid on void or explicit failure, and keep fees for the platform.

## 2.2 Functional Capabilities

Deposit, withdraw, reserve, trade lock, bonds, fee claim, payout, refund, surplus and cover movements, adjustment tap.

## 2.3 Boundaries

Does not decide the outcome, does not recompute the recovery rate, does not rank quotes, does not show the operations screen.

## 2.4 Dependencies

Circle USDC mint. Published instructions from Trading, Risk, and Resolution.

# 3. Architecture Overview

## 3.1 Architecture Style

On-chain vault program. Not delegated to the fast path.

## 3.2 Architecture Principles

USDC only. Conform to published amounts and the published rate. The operations screen has no withdraw instruction here.

## 3.3 Architecture Diagram

```mermaid
flowchart TB
    user["User vault"] --> mint["USDC mint"]
    book["Market ledger"] --> mint
    trd["Trading debit"] --> book
    rsk["Risk lock"] --> user
    res["Rate or refund"] --> book
```

# 4. Internal Application Architecture

## 4.1 Component Inventory

| Component ID | Component | Responsibility | Dependencies |
|---|---|---|---|
| CUS-CMP-001 | User vault | Available and locked balances of one wallet | USDC |
| CUS-CMP-002 | Market ledger | Trading revenue, fees, surplus pots, tap, cover | Published instructions |
| CUS-CMP-003 | Payout | Apply the published rate or the refund | Resolution case |
| CUS-CMP-004 | Fee claim | Platform claim of the fee ledger | Platform key |

## 4.2 Component Responsibilities

CUS-CMP-003 multiplies by the rate it is given. It does not calculate a new rate. The definition remains BR-008.

## 4.3 Component Relationships

A fill's debit and a payout are chain transactions with the caller context. They are atomic with that caller instruction.

## 4.4 Internal Communication

CPI from the other programs, and direct signed instructions for deposit, withdraw, and fee claim.

# 5. Business Logic Architecture

## 5.1 Ubiquitous Language

Adopted from PRD-CPM-001 §4.6: face, cost paid, recovery rate, users first. This context does not redefine them.

| Term | Definition |
|---|---|
| User vault | The person's USDC balance inside the product: available, plus amounts locked for trades, quotes, or bonds. |
| Available | USDC that withdraw may move. |
| Market ledger | The USDC accounts of one prediction market: trading revenue, fee ledger, surplus pots, adjustment tap, cover pool. |
| Fee ledger | Fees from fills. The platform's. Not a source for the adjustment pool or the cover pool by themselves. |
| Published rate | The single recovery rate written by Resolution before payout. Custody applies it. |

## 5.2 Domain Model

UserVault per wallet. MarketLedger per prediction market. They are separate aggregates so one market's lock does not rewrite another market's ledger.

## 5.3 Aggregates

| Aggregate | Consistency boundary | Invariants |
|---|---|---|
| UserVault | One wallet's USDC buckets | Withdraw cannot take locked funds. Only USDC. A lock for market A is not available to market B. |
| MarketLedger | One market's pots | Fees are platform-claimable and do not themselves fill the tap or the cover pool. Surplus moves only as BR-011 states. The tap stays inside BR-012. Payout before a published rate pays nothing. Void and explicit failure refund cost paid and do not use the rate. |

## 5.4 Entities and Value Objects

Amounts are value objects in USDC minor units. A bond lock is an entity on the user vault. A claim record is an entity so a second claim does not pay twice.

## 5.5 Domain Services

Debit available, lock, release, credit trading revenue, credit fees, apply published rate, refund cost paid, run the surplus movements required by BR-011 without restating the split here.

## 5.6 Domain Events

| Event | Meaning |
|---|---|
| Deposited / Withdrawn | Available balance changed. |
| Locked / Released | A bucket changed and available changed. |
| FeeClaimed | Fee ledger decreased. Other pots unchanged by that claim. |
| WinnerPaid | One rate applied. |
| CostRefunded | Cost paid returned. Rate not used. |
| SurplusMoved | Only when the published rate is 1 and BR-011 says surplus exists. |

## 5.7 Business Invariants

BR-010, BR-011, BR-012, BR-022, and the payout precondition in BR-007. Quoted premium is a cap on the no-draw surplus pot. When liability exceeds trading revenue that pot is zero. No other ledger is drawn. This sentence cites the G1 rule. It does not replace BR-011.

## 5.8 Workflows

Deposit and withdraw. Fill debit as a supporting step of a buy. Settlement movements after Resolution publishes the decision. Fee claim at any time, including after void.

## 5.9 State Machines

User vault buckets move by amount, not by a market lifecycle. The market ledger follows the resolution decision: unpaid, rate published, void or explicit failure, surplus either moved or recorded as zero.

# 6. Data Architecture

## 6.1 Data Ownership

User vaults and market ledgers. Chain token accounts.

## 6.2 Data Entities

The aggregates above. PostgreSQL may cache a view in the read model. That view is not this aggregate.

## 6.3 Persistence Strategy

Solana accounts and SPL token accounts. Not delegated to the fast path.

## 6.4 Data Lifecycle

Balances persist until withdrawn or paid. A rebuild of projections does not rewrite these accounts. SYS-OP-002.

# 7. External Interfaces

## 7.1 Provided Interfaces

Vault instructions listed in SYS-DEC-CPM-001 for SUB-CUS. IX-007, IX-009, IX-013.

## 7.2 Consumed Interfaces

USDC mint SYS-IF-004. Published rate or refund from Resolution.

## 7.3 Events

Account changes for the read model. No balances are written into the notification record.

## 7.4 External Integrations

EXT-002 and EXT-004.

### Anti-corruption

IX-007 inbound cost and fee are amounts. Custody debits the payer's USDC for those amounts. The movement is not a credit to the payer. Inbound lock is an amount. Inbound settlement is the published decision. This context does not import density, rank, or listing text. It conforms to those amounts and to the rate.

# 8. Security Architecture

The wallet signs deposit and withdraw. The platform key signs fee claim. A trading session cannot withdraw. The operations screen is not a signer of any instruction in this program. SYS-NFR-005.

# 9. Reliability and Error Handling

A failed instruction moves nothing. A second claim pays nothing more. A non-USDC mint is rejected.

## 9.1 Test Strategy

| Case | Later evidence |
|---|---|
| Deposit and withdraw of available only | PAC-FR-002 |
| Fees claimable after void and not used as the tap | PAC-FR-021 |
| Surplus cases including a zero premium when liability exceeds trading revenue | PAC-FR-022 and PAC-NUM-009 |
| Tap cap | PAC-FR-023 |
| USDC only | PAC-FR-024 |
| Settlement tests do not use the 10 ms budget | PAC-NFR-002 |
| Screen cannot withdraw | PAC-FR-029 |

# 10. Deployment Mapping

`programs/vault` on the settlement chain only.

# 11. Architecture Decisions

ADR-001 and ADR-004.

# 12. Requirements Allocation

Owner of SYS-FR-002, SYS-FR-021, SYS-FR-022, SYS-FR-023, and SYS-FR-024. Supporting the buy debit, risk lock, bonds, payout, refund, and the operations-screen refusal. Participant in SYS-NFR-002.

# 13. Open Issues

None. The rate formula is not open. It is BR-008.
