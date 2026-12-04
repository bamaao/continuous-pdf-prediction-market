# Trading Architecture Specification

**Document ID:** SUB-ARCH-TRD
**Version:** 1.0.4
**Status:** Baselined
**Owner:** Subsystem Architect
**Author:** Domain Architect
**Reviewers:** Architecture Reviewer
**Created:** 2026-12-03
**Last Updated:** 2026-12-04

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-03 | Domain Architect | Trading book, trading session, and receipted fills. |
| 1.0.1 | 2026-12-03 | Domain Architect | Outbound close time is IX-020. Outbound domain and window are IX-023. The custody debit is IX-007. |
| 1.0.2 | 2026-12-03 | Domain Architect | Related-document pins follow the 1.0.2 correction set. The trading boundary is unchanged. |
| 1.0.3 | 2026-12-03 | Domain Architect | Related-document pins follow the 1.0.3 correction set. No other statement changed. |
| 1.0.4 | 2026-12-03 | Domain Architect | Delta for B-G4-003. The keeper checkpoint is a Trading command: language, workflow, provided interface, keeper authority, and the SYS-IF-007 limb. IX-025 is that interaction. The 1.0.3 approval does not cover this delta. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | System Architect | Approved | 2026-12-04 |
| Technical Reviewer | Architecture Reviewer | Complete | 2026-12-04 |
| Approver | System Architect | Approved | 2026-12-04 |

The 1.0.3 approval covered the previous text. G4-CPM-001 1.6.0 approves this 1.0.4 delta. The approval does not change the architecture text and does not open a new version.

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| SYS-DEC-CPM-001 | System Decomposition Specification | 1.0.3 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |
| ADR-CPM-001 | Architecture Decision Records | 1.0.3 |
| SUB-ARCH-ACC | Participant Access Architecture | 1.0.3 |

# 1. Introduction

## 1.1 Purpose

Define the Trading bounded context.

## 1.2 Scope

Family, density, buys, close, trading session, the receipt, and the keeper checkpoint of a delegated book. Not the query credential and not the recovery rate.

## 1.3 References

SYS-FR-003, SYS-FR-007 through SYS-FR-013, SYS-FR-028, SYS-NFR-001, SYS-NFR-003, SYS-NFR-010, and the keeper-checkpoint limb of SYS-IF-007. BR-002, BR-003, BR-004, BR-005, BR-006, BR-023. ADR-001, ADR-003, ADR-005, ADR-007. IX-025.

# 2. Subsystem Overview

## 2.1 Responsibilities

Lock the family, seed the prior, rewrite the density on buys, reject sells, stop at the close time, ignore theoretical maximum liability when the buy is payable, keep a receipted fill across one trading-node crash, and accept a keeper checkpoint of a delegated book. That checkpoint records the book on the settlement chain. It does not define a fill.

## 2.2 Functional Capabilities

Create by family, delegate the book, buy by mask or Skellam set, session open and revoke, keeper checkpoint, close.

## 2.3 Boundaries

Does not rank risk quotes, does not store listing prose, does not write the recovery rate, does not issue the query JWT.

## 2.4 Dependencies

Catalog parameters. Custody for the debit. Fast path and settlement chain. Math crate.

# 3. Architecture Overview

## 3.1 Architecture Style

An on-chain aggregate, delegated to the fast path for buys. The gateway is a forwarder outside the aggregate.

## 3.2 Architecture Principles

The receipt defines the fill. Sells reject. One family for the life of the market. Session buys are the only session commands. The keeper checkpoint is a keeper command, not a session command.

## 3.3 Architecture Diagram

```mermaid
flowchart LR
    gw["Gateway forwarder"] --> book["MarketBook"]
    session["TradingSession"] --> book
    keeper["Keeper checkpoint"] --> book
    book --> cus["Custody debit"]
    book --> receipt["Receipt"]
```

# 4. Internal Application Architecture

## 4.1 Component Inventory

| Component ID | Component | Responsibility | Dependencies |
|---|---|---|---|
| TRD-CMP-001 | Market program | Aggregates and instructions | Math, vault CPI, session-keys |
| TRD-CMP-002 | Fast-path delegation | Execute buys under the 10 ms class | MagicBlock |
| TRD-CMP-003 | Nonce guard | Accept only the next nonce | Fill nonce account |
| TRD-CMP-004 | Gateway | Forward signed bytes | Fast-path RPC. No keys |

## 4.2 Component Responsibilities

TRD-CMP-001 owns the rules, including the keeper-checkpoint instruction. CMP-CLI submits that instruction and holds no aggregate. TRD-CMP-004 owns none of the state.

## 4.3 Component Relationships

A buy is one transaction across the book, the nonce, the position, and the custody debit.

## 4.4 Internal Communication

Instructions and cross-program calls. The gateway uses RPC, not a shared database.

# 5. Business Logic Architecture

## 5.1 Ubiquitous Language

Adopted unchanged from PRD-CPM-001 §4.6: prediction market, prior, fill, face, trading close, soft solvency. Coverage is not a term this context acts on. It is display, owned by the read model.

| Term | Definition |
|---|---|
| Market book | The aggregate of family, prior, density, and close time for one prediction market. |
| Trading session | On-chain limit: remaining budget, allowed instructions, term, revoke. Not the query credential. |
| Receipt | Evidence the fast path accepted the buy. A settlement-chain checkpoint is not a receipt. |
| Keeper checkpoint | The commit of a delegated market book onto the settlement chain, submitted by the keeper. It records that book. It does not create a position, define a fill, move USDC, or close trading. A settlement-chain checkpoint in the receipt rule is this same commit, used only as a negative criterion. |
| Outcome set | The set the buyer purchased. Face of an ordinary hitting share is 1, equal to the share count before the recovery rate. |
| Rejected sell | A sell instruction that returns an error and changes nothing. |

## 5.2 Domain Model

MarketBook and TradingSession are separate aggregates. A buy updates the book and checks the session in one transaction.

## 5.3 Aggregates

| Aggregate | Consistency boundary | Invariants |
|---|---|---|
| MarketBook | One market's family, density, and the effect of one fill | Family immutable. Sell changes nothing. At and after close, buys fail and density is frozen. A payable buy is not rejected for theoretical maximum liability. A keeper checkpoint records a delegated book and does not create a fill, freeze the density, close trading, or move USDC. |
| TradingSession | One session account | Buys only, within budget and term. Revoke stops further session buys. Disconnect of a query credential is invisible here. The session cannot submit a keeper checkpoint. |

Position is an entity updated in the buy transaction. It is not a separate pricing aggregate.

## 5.4 Entities and Value Objects

Distribution family, grid size, close time, nonce, and outcome set are value objects. A position entity records the set and the cost paid for later claim or refund. Cost paid is the product term from PRD §4.6.

## 5.5 Domain Services

Price the next buy from the current density using `crates/math`. Debit remaining session budget. Reject a sell. The recovery rate is not computed here.

## 5.6 Domain Events

| Event | Meaning |
|---|---|
| MarketCreated | Family and prior are fixed. |
| FillReceipted | A buy is a fill. Density includes it. |
| SellRejected | No state change. |
| TradingClosed | Density frozen. New buys fail. |
| SessionRevoked | Further session buys fail. |
| KeeperCheckpointRecorded | A delegated book is recorded on the settlement chain. Positions and the close time are unchanged. |

## 5.7 Business Invariants

BR-002, BR-003, BR-004, BR-005, BR-006, BR-023. Grid default 256, with 512 and 1024 accepted, below 32 warned or rejected, and 8 not the default. SYS-NFR-003.

## 5.8 Workflows

Create, delegate, buy, keeper checkpoint, close. Replay after a crash uses the journal in the read model and the receipts here. SYS-FR-028. The keeper checkpoint is not that replay.

## 5.9 State Machines

```mermaid
stateDiagram-v2
    [*] --> NotLive
    NotLive --> TradingOpen: signed create
    TradingOpen --> TradingClosed: close time
    TradingClosed --> TradingClosed: late buy rejected
```

```mermaid
stateDiagram-v2
    [*] --> NoSession
    NoSession --> Live: wallet opens session
    Live --> Revoked: wallet revokes
```

# 6. Data Architecture

## 6.1 Data Ownership

Market book, trading session, positions, and receipts. The fill journal file or table is owned by the read model.

## 6.2 Data Entities

Program accounts for the market, grid shards, session, and nonce.

## 6.3 Persistence Strategy

Chain accounts. The book may be delegated to the fast path. Custody accounts stay on the settlement chain. The debit crosses by CPI.

## 6.4 Data Lifecycle

The book remains after close for settlement inputs. Session ends at revoke or term. Receipts remain the definition of fills. A keeper checkpoint records the delegated book and does not replace a receipt.

# 7. External Interfaces

## 7.1 Provided Interfaces

Create-by-family instructions, `buy_set`, `buy_skellam_set`, delegate instructions, session instructions, and the keeper-checkpoint instruction (`commit_book`). `sell_set` and `sell_skellam_set` reject. The keeper-checkpoint instruction accepts a delegated book and the keeper signature. It refuses a book that is not delegated, a trading session, and an operations-screen request. IX-025 is this instruction.

## 7.2 Consumed Interfaces

Vault CPI for cost and fee. Catalog parameters on create. Fast-path RPC through the gateway.

## 7.3 Events

The domain events in §5.6 become account changes. The read model translates them. Notification may receive a kind and a market id, without density.

## 7.4 External Integrations

EXT-002 and EXT-003.

### Anti-corruption

Inbound from catalog: the parameter set in IX-004, not application status names. Outbound to custody: IX-007 debits the payer for the cost and the fee. Density is not sent. Outbound to resolution: IX-023 reads market id, outcome domain, and report window from this market account. Density is not copied. Outbound to risk: IX-020 reads market id and close time from this market account. Risk does not keep a second close time.

# 8. Security Architecture

Chain signatures authorize create, session changes, buys, and the keeper checkpoint. The keeper checkpoint requires the keeper signature. A session signature cannot withdraw, create, lock risk, report, or submit the keeper checkpoint. The operations screen cannot submit it. The gateway holds no key. Fills are public. SYS-NFR-005, SYS-NFR-010, and the keeper-checkpoint limb of SYS-IF-007.

# 9. Reliability and Error Handling

A buy either receipts or it does not. Crash of one trading node after a receipt is recovered by journal replay. An old nonce does not double-apply. A sell error is a full reject.

## 9.1 Test Strategy

| Case | Later evidence |
|---|---|
| Five families and a refused family change | PAC-FR-007 |
| Second buy of a popular set costs at least as much | PAC-FR-010 |
| Sell leaves inventory | PAC-FR-011 |
| Buy at or after close fails | PAC-FR-012 |
| High theoretical liability does not reject a payable buy | PAC-FR-013 |
| Receipt survives one node crash and does not wait for a checkpoint | PAC-FR-028 |
| Fast-path measurement under 10 ms, excluding the person's network outside the path | PAC-NFR-001 |
| Grid defaults and floors | PAC-NFR-003 |
| Session cannot withdraw | PAC-NFR-005 |
| Keeper checkpoint records a delegated book, refuses a book that is not delegated, refuses a trading session, stays off the operations screen, and does not create a fill or move USDC | No scenario in PAC-CPM-001 1.0.2 runs this procedure |

# 10. Deployment Mapping

`programs/market` and the fast path. `trading-gateway` forwards. The keeper may submit close and the keeper checkpoint, and is not part of the aggregate. Close remains the close-time rule. The keeper checkpoint is the `commit_book` instruction, not close.

# 11. Architecture Decisions

ADR-001, ADR-003, ADR-005, ADR-007.

# 12. Requirements Allocation

Owner of SYS-FR-003, SYS-FR-007, SYS-FR-008, SYS-FR-009, SYS-FR-010, SYS-FR-011, SYS-FR-012, SYS-FR-013, SYS-FR-028, SYS-NFR-001, SYS-NFR-003, SYS-NFR-010, and the keeper-checkpoint limb of SYS-IF-007. Supporting SYS-FR-005, SYS-FR-014, and SYS-NFR-006. Supporting SYS-OP-001 only for accepting that keeper command. The operations screen remains read-only in Market Read Model. Alert remains Notification. Resolution does not accept this command.

# 13. Open Issues

None inside this context. Journal storage location is the read model's data, with this context still owning the receipt.
