# Risk Capital Architecture Specification

**Document ID:** SUB-ARCH-RSK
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
| 1.0.0 | 2026-12-03 | Domain Architect | One pool per prediction market. |
| 1.0.1 | 2026-12-03 | Domain Architect | Close time consumed from Trading is IX-020. |
| 1.0.2 | 2026-12-03 | Domain Architect | Related-document pins follow the 1.0.2 correction set. The pool boundary is unchanged. |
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

Define the Risk Capital bounded context.

## 1.2 Scope

The single pool, its quotes, and the lock instruction. Not density and not surplus arithmetic.

## 1.3 References

SYS-FR-015, SYS-NFR-006, SYS-FR-012. BR-020, BR-021. A-001.

# 2. Subsystem Overview

## 2.1 Responsibilities

Open one pool when trading opens, accept every valid quote up to 64, rank only for reward, and lock collateral on that market alone.

## 2.2 Functional Capabilities

`open_book`, `quote`, `fill_next`, `cancel_unfilled`.

## 2.3 Boundaries

Does not price outcome sets. Does not draw collateral at settlement. Custody and the settlement instruction do that, citing BR-021 for the cap on the underwriter's loss.

## 2.4 Dependencies

Trading for market id and close time. Custody for the lock. Catalog only for the fact that the auction opens with approval.

# 3. Architecture Overview

## 3.1 Architecture Style

One on-chain aggregate per prediction market.

## 3.2 Architecture Principles

Admission is not rank. Isolation is per market. The auction closes with trading close.

## 3.3 Architecture Diagram

```mermaid
flowchart LR
    lp["Risk LP"] --> pool["RiskPool"]
    pool --> lock["Custody lock"]
    close["Trading close time"] --> pool
```

# 4. Internal Application Architecture

## 4.1 Component Inventory

| Component ID | Component | Responsibility | Dependencies |
|---|---|---|---|
| RSK-CMP-001 | Risk program | Pool aggregate | Vault CPI |
| RSK-CMP-002 | Quote admission | Accept or reject a quote | Cap of 64, close time |
| RSK-CMP-003 | Rank | Order quotes for later reward | Premium, then time |

## 4.2 Component Responsibilities

Admission and rank are separate. Rank never rejects a quote that admission accepted.

## 4.3 Component Relationships

A quote instruction updates the pool and calls custody to lock, in one transaction.

## 4.4 Internal Communication

Instructions and CPI. No PostgreSQL ownership.

# 5. Business Logic Architecture

## 5.1 Ubiquitous Language

Adopted from PRD-CPM-001 §4.6: open the risk auction, trading close.

| Term | Definition |
|---|---|
| Risk pool | The single underwriting pool of one prediction market. Not an attachment tower. |
| Quote | A Risk LP's offer: size and unit premium, with collateral locked. |
| Rank | Order used later for reward: cheaper unit premium, then earlier time. Not an admission test. |
| Locked collateral | USDC locked for this market only. It caps that underwriter's loss under BR-021. |

## 5.2 Domain Model

One RiskPool aggregate. Quotes are entities inside it.

## 5.3 Aggregates

| Aggregate | Consistency boundary | Invariants |
|---|---|---|
| RiskPool | All quotes of one market | At most 64 quotes. A valid quote joins. Rank does not gate joining. Collateral does not fund another market. No new quote at or after trading close. |

## 5.4 Entities and Value Objects

Quote entity: LP public key, size, premium, time, locked amount. Market id is the pool identity.

## 5.5 Domain Services

Admit or reject. Order the admitted quotes for reward. Do not compute the recovery rate.

## 5.6 Domain Events

| Event | Meaning |
|---|---|
| PoolOpened | The auction is open with trading. |
| QuoteJoined | Collateral is locked for this market. |
| QuoteRejected | Cap or close time. No lock. |
| AuctionLocked | Close time. No further quotes. |

## 5.7 Business Invariants

BR-020 and BR-021. C-006.

## 5.8 Workflows

BP-003 until the lock at close. Settlement draw is a custody action later, not a second pool.

## 5.9 State Machines

```mermaid
stateDiagram-v2
    [*] --> Closed
    Closed --> Open: open with trading
    Open --> Locked: trading close
    Open --> Open: quote joined
```

# 6. Data Architecture

## 6.1 Data Ownership

The pool and its quotes.

## 6.2 Data Entities

Risk program accounts. Locked USDC is custody's balance, referenced by amount.

## 6.3 Persistence Strategy

Settlement-chain accounts. This program is not the vault and is not delegated as the holder of withdrawal authority.

## 6.4 Data Lifecycle

The pool remains through settlement so reward order can be read. It does not accept quotes after lock.

# 7. External Interfaces

## 7.1 Provided Interfaces

`open_book`, `quote`, `fill_next`, `cancel_unfilled`. IX-005 and IX-008.

## 7.2 Consumed Interfaces

IX-009 custody lock. IX-020 reads close time from the trading market account on `open_book` and on `quote`. This context does not store a second close time.

## 7.3 Events

Account changes consumed by the read model as pool projections. The projection does not admit quotes.

## 7.4 External Integrations

EXT-002.

### Anti-corruption

IX-020 inbound close time is the timestamp on the trading market account, not a density. Outbound lock is an amount and a market id. Listing text is not stored.

# 8. Security Architecture

The Risk LP's wallet signs the quote. The session key of a trader cannot lock risk. SYS-NFR-005. Isolation is the control against cross-market draws.

# 9. Reliability and Error Handling

A rejected quote locks nothing. A failed CPI rolls the quote back with the chain transaction.

## 9.1 Test Strategy

| Case | Later evidence |
|---|---|
| One pool, rank does not reject | PAC-FR-015 |
| Two markets do not share drawable capital | PAC-NFR-006 |
| 65th quote rejected | PAC-NFR-006 |
| Quote after close rejected | PAC-FR-012 |

# 10. Deployment Mapping

`programs/risk` on the settlement chain.

# 11. Architecture Decisions

ADR-002. A-001 is a product assumption, kept by this one aggregate.

# 12. Requirements Allocation

Owner of SYS-FR-015 and SYS-NFR-006. Supporting SYS-FR-005, SYS-FR-012, and SYS-FR-014. Participant in the cross-subsystem SYS-NFR-002.

# 13. Open Issues

None. Surplus distribution is custody's requirement, citing BR-011.
