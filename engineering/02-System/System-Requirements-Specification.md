# System Requirements Specification

**Document ID:** SYS-REQ-CPM-001
**Version:** 1.0.3
**Status:** Baselined
**Owner:** System Engineering Lead
**Author:** Requirements Engineer
**Reviewers:** Requirements Reviewer
**Created:** 2026-12-03
**Last Updated:** 2026-12-03

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-03 | Requirements Engineer | System requirements translated from baseline G1. Behavior stays in the product documents. This specification states what the whole system must do and where it is allocated. |
| 1.0.1 | 2026-12-03 | Requirements Engineer | Closed A-G2-006. SYS-FR-026 names SUB-READ as the supporting subsystem for the indexed-live fact. |
| 1.0.2 | 2026-12-03 | Requirements Engineer | Closed the remaining part of A-G2-008. SYS-FR-030 names SUB-READ as the supporting subsystem for display. |
| 1.0.3 | 2026-12-03 | Requirements Engineer | Closed A-G2-011. §4.3 names the heartbeat record and the inbox record separately. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | System Engineering Lead | Approved | 2026-12-03 |
| Technical Reviewer | Requirements Reviewer | Complete | 2026-12-03 |
| Approver | System Engineering Lead | Approved | 2026-12-03 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| PRD-CPM-001 | Product Requirements Document | 1.0.2 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |
| UC-CPM-001 | Use Case Specification | 1.0.2 |
| UJ-CPM-001 | User Journey Specification | 1.0.1 |
| PAC-CPM-001 | Product Acceptance Criteria | 1.0.2 |
| SYS-CTX-CPM-001 | System Context Specification | 1.0.3 |
| SYS-DEC-CPM-001 | System Decomposition Specification | 1.0.3 |
| ENG-METH-STD-001 | Product-to-Engineering Development Methodology & Documentation Standard | 1.1.0 |
| ENG-DOC-STD-001 | Engineering Document Templates & Standards | 1.1.0 |

# 1. Introduction

## 1.1 Purpose

Translate the baselined product requirements into requirements of the complete system. These requirements are the input to architecture and subsystem allocation.

## 1.2 Scope

In-scope product requirements are PRD-FR-001 through PRD-FR-030 and PRD-NFR-001 through PRD-NFR-013. Won't Have items in PRD §3.2 are out of scope and are not given system requirements. This document does not choose a persistence schema, an aggregate boundary, or a software layer. Those belong to the architecture and the later design documents.

## 1.3 System Overview

The system identifies a person by wallet, holds USDC in a vault, opens a prediction market only after review, sells outcome sets while trading is open, underwrites each market with one risk pool, and settles from one recovery rate or from a refund of cost paid. A browser client and a CLI are inside the system. Wallets, Solana, MagicBlock, and the USDC mint are outside it. The context is specified in SYS-CTX-CPM-001.

## 1.4 Definitions

The words in PRD-CPM-001 §4.6 are the product language. This document uses them with those meanings. In particular, coverage is not the recovery rate, a prediction market is not a board, and cost paid is not face.

System identifiers:

| Prefix | Meaning |
|---|---|
| SYS-FR | System functional requirement |
| SYS-NFR | System non-functional requirement |
| SYS-IF | System interface requirement |
| SYS-CON | System constraint |
| SYS-OP | System operational requirement |

## 1.5 References

PRD-CPM-001 1.0.2 is the product authority. BR-CPM-001 1.0.2 is the rule authority. PAC-CPM-001 1.0.2 is the acceptance authority. This specification cites those identifiers and does not restate commercial formulas.

# 2. System Context

## 2.1 System Boundary

The boundary in SYS-CTX-CPM-001 §3 is the system boundary for these requirements. Inside it: the web client, the CLI and keeper, the Market API and indexer, the trading gateway, the quote library, the notification log, and the four programs. Outside it: wallets, the Solana cluster, the MagicBlock fast path, the Circle USDC mint, and an optional country header.

## 2.2 External Actors

ACT-001 Trader, ACT-002 Applicant, ACT-003 Reviewer, ACT-004 Risk LP, ACT-005 Committee member, ACT-006 Platform operator, ACT-007 Keeper. Definitions and interfaces are SYS-CTX-CPM-001 §4.

## 2.3 External Systems

EXT-001 Wallet, EXT-002 Solana, EXT-003 MagicBlock fast path, EXT-004 Circle USDC, EXT-005 country header. Definitions are SYS-CTX-CPM-001 §5.

## 2.4 Context Diagram

```mermaid
flowchart LR
    people["Trader, Applicant, Reviewer, Risk LP, Committee, Operator, Keeper"]
    wallet["Wallet"]
    sys["System under these requirements"]
    chain["Solana and USDC mint"]
    fast["MagicBlock fast path"]
    geo["Country header"]

    people --> wallet
    wallet --> sys
    people --> sys
    geo --> sys
    sys --> chain
    sys --> fast
```

The diagram is the same boundary as SYS-CTX-CPM-001 §6, reduced to the elements these requirements depend on.

# 3. System Functional Requirements

## 3.1 Functional Requirement Inventory

| ID | Name | Priority | Source | Owner |
|---|---|---|---|---|
| SYS-FR-001 | Wallet identity | Must | PRD-FR-001 | SUB-ACC |
| SYS-FR-002 | Deposit and withdraw USDC | Must | PRD-FR-002 | SUB-CUS |
| SYS-FR-003 | Bounded trading session | Must | PRD-FR-003 | SUB-TRD |
| SYS-FR-004 | Apply to create a prediction market | Must | PRD-FR-004 | SUB-CAT |
| SYS-FR-005 | Review opens trading and the risk auction | Must | PRD-FR-005 | SUB-CAT |
| SYS-FR-006 | One market per event | Must | PRD-FR-006 | SUB-CAT |
| SYS-FR-007 | Lock the distribution family | Must | PRD-FR-007 | SUB-TRD |
| SYS-FR-008 | Initialize and rewrite the density | Must | PRD-FR-008 | SUB-TRD |
| SYS-FR-009 | Buy probability; face is 1 | Must | PRD-FR-009 | SUB-TRD |
| SYS-FR-010 | Popular sets become more expensive | Must | PRD-FR-010 | SUB-TRD |
| SYS-FR-011 | Sells are closed | Must | PRD-FR-011 | SUB-TRD |
| SYS-FR-012 | Trading close stops both markets | Must | PRD-FR-012 | SUB-TRD |
| SYS-FR-013 | Soft solvency | Must | PRD-FR-013 | SUB-TRD |
| SYS-FR-014 | Coverage is display only | Must | PRD-FR-014 | SUB-READ |
| SYS-FR-015 | Underwrite one market in one pool | Must | PRD-FR-015 | SUB-RSK |
| SYS-FR-016 | Committee writes the realized outcome | Must | PRD-FR-016 | SUB-RES |
| SYS-FR-017 | Challenge, vote, and platform timeout | Must | PRD-FR-017 | SUB-RES |
| SYS-FR-018 | One recovery rate before any payout | Must | PRD-FR-018 | SUB-RES |
| SYS-FR-019 | Same rate for every winner | Must | PRD-FR-019 | SUB-RES |
| SYS-FR-020 | Void and failed resolution refund cost paid | Must | PRD-FR-020 | SUB-RES |
| SYS-FR-021 | Fees belong only to the platform | Must | PRD-FR-021 | SUB-CUS |
| SYS-FR-022 | Surplus split | Must | PRD-FR-022 | SUB-CUS |
| SYS-FR-023 | Capped adjustment pool | Must | PRD-FR-023 | SUB-CUS |
| SYS-FR-024 | USDC is the only value unit | Must | PRD-FR-024 | SUB-CUS |
| SYS-FR-025 | Region block | Must | PRD-FR-025 | SUB-CAT |
| SYS-FR-026 | Comments on a live market | Must | PRD-FR-026 | SUB-CAT |
| SYS-FR-027 | Portfolio and public result | Must | PRD-FR-027 | SUB-READ |
| SYS-FR-028 | A receipted fill survives a single-node crash | Must | PRD-FR-028 | SUB-TRD |
| SYS-FR-029 | Operations visibility without custody | Must | PRD-FR-029 | SUB-READ |
| SYS-FR-030 | Optional display translation and cover image | Could | PRD-FR-030 | SUB-CAT |

Priority Must corresponds to PRD Must Have. Priority Could corresponds to PRD Could Have. No requirement has two priorities.

## 3.2 System Behaviors

### SYS-FR-001: Wallet identity

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-001
**Verification Method:** Test

**Requirement:**

The system MUST identify a person by wallet public key. The system MUST NOT offer a username and password account.

**Rationale:**

Custody, trading authority, and resolution signatures are the same key the person already controls.

**Preconditions:**

The person has a wallet that can sign.

**Expected Behavior:**

1. The person connects a wallet through EXT-001.
2. The person signs a SIWS message and receives a query credential.
3. Later product actions attribute to that public key.

**Postconditions:**

The query credential is bound to that public key. Disconnecting the wallet ends the local query session and does not revoke a trading session.

**Failure Conditions:**

A rejected signature yields no query credential. A credential whose purpose is not query is not a query credential.

**Acceptance Criteria:**

PAC-FR-001. The query credential cannot spend.

**Allocation:** Primary owner SUB-ACC. Supporting subsystems use the same public key and do not create an account password.

### SYS-FR-002: Deposit and withdraw USDC

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-002
**Verification Method:** Test

**Requirement:**

The system MUST accept a USDC deposit into the person's vault and a withdrawal of available USDC back to the person's token account. The system MUST NOT withdraw an amount that is locked for a trade, a quote, or a bond.

**Rationale:**

The person funds the product from a wallet they control and can take unencumbered funds out.

**Preconditions:**

SYS-FR-001. The asset is USDC under SYS-FR-024.

**Expected Behavior:**

The wallet signs the deposit or withdrawal on the settlement chain. Available balance changes by that amount.

**Postconditions:**

Locked amounts stay locked. The operations screen is not a withdrawal path.

**Failure Conditions:**

A withdrawal larger than available USDC fails and moves nothing.

**Acceptance Criteria:**

PAC-FR-002.

**Allocation:** Primary owner SUB-CUS.

### SYS-FR-003: Bounded trading session

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-003
**Verification Method:** Test

**Requirement:**

The system MUST let the wallet open a trading session limited by remaining budget, allowed instructions, and term. The session MUST be usable for buys only. The wallet MUST be able to revoke it. Revocation MUST NOT depend on disconnecting the query session.

**Rationale:**

In-play signing needs a bound narrower than the wallet's full authority.

**Preconditions:**

A funded vault.

**Expected Behavior:**

The wallet signs session open, renew, or revoke on chain. A buy signed by the session signer debits the remaining budget.

**Postconditions:**

The session cannot withdraw, create a market, lock risk, or report. After revoke, further session buys fail.

**Failure Conditions:**

A session buy beyond the remaining budget or outside the allowed instructions fails.

**Acceptance Criteria:**

PAC-FR-003. PAC-NFR-005 covers the negative cases.

**Allocation:** Primary owner SUB-TRD. SUB-ACC does not own this session.

### SYS-FR-004: Apply to create a prediction market

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-004
**Verification Method:** Test

**Requirement:**

The system MUST accept an application that names one distribution family, the prior, the outcome domain, the trading close time, the report-open time, the resolution rule, and canonical English title, event, and description. An application MUST NOT be a live prediction market.

**Rationale:**

Review happens before traders can buy or risk capital can lock.

**Preconditions:**

The applicant has a query credential. Close time is in the future at submission.

**Expected Behavior:**

The system stores a pending application. The lobby does not list it as a live market.

**Postconditions:**

The application is pending, or it is refused as a duplicate under SYS-FR-006.

**Failure Conditions:**

A missing canonical English identity or an unsupported family is rejected.

**Acceptance Criteria:**

PAC-FR-004.

**Allocation:** Primary owner SUB-CAT. Supporting SUB-ACC for the applicant public key.

### SYS-FR-005: Review opens trading and the risk auction

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-005
**Verification Method:** Test

**Requirement:**

The system MUST let an allowlisted reviewer approve, reject, or mark duplicate. Approve MUST create the prediction market, show it in the lobby, and open the risk auction together. The reviewer wallet MUST sign creation. Protocol fee, platform identity, report window, challenge window, committee bond, and the risk-surplus share MUST be copied from the protocol. The applicant MUST NOT set them. A market whose platform identity is not the official protocol MUST NOT appear as a live market.

**Rationale:**

Trading and tail underwriting start together. Protocol economics do not vary by applicant.

**Preconditions:**

A pending application. Current time is before the locked trading close. Committee bond is greater than zero.

**Expected Behavior:**

Approval records the decision and the reviewer signs the on-chain create. Trading and the risk auction open together.

**Postconditions:**

The market is tradable and its risk auction is open, or the application remains unopened.

**Failure Conditions:**

If the close time has passed, creation fails and no live market appears. A rejected or duplicate application does not become a market.

**Acceptance Criteria:**

PAC-FR-005.

**Allocation:** Primary owner SUB-CAT for the review decision and the lobby gate. Supporting SUB-TRD creates the trading state. Supporting SUB-RSK opens the one pool. The signature on creation is the reviewer's wallet on the settlement chain.

### SYS-FR-006: One market per event

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-006
**Verification Method:** Test

**Requirement:**

The system MUST refuse a second application that names the same event key. The system MUST NOT open two live prediction markets for that event.

**Rationale:**

One event has one density and one pool.

**Preconditions:**

An application or a live market already holds the event key.

**Expected Behavior:**

The later application is marked duplicate or rejected.

**Postconditions:**

At most one live market exists for the event key.

**Failure Conditions:**

A race that would create two markets MUST leave one market and MUST NOT leave two live markets.

**Acceptance Criteria:**

PAC-FR-006.

**Allocation:** Primary owner SUB-CAT.

### SYS-FR-007: Lock the distribution family

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-007
**Verification Method:** Test

**Requirement:**

The system MUST support Skellam, Gaussian, lognormal, Dirichlet, and Bernoulli. The family chosen on the application MUST be immutable after the market opens. The system MUST NOT retarget a market by changing family.

**Rationale:**

Settlement and the density are defined only for the family that was reviewed.

**Preconditions:**

SYS-FR-005 has opened the market.

**Expected Behavior:**

Buys and settlement use that family. A request to change family fails.

**Postconditions:**

The family is unchanged.

**Failure Conditions:**

An unknown family never opens.

**Acceptance Criteria:**

PAC-FR-007.

**Allocation:** Primary owner SUB-TRD. SUB-CAT supplies the reviewed choice and does not store a second family.

### SYS-FR-008: Initialize and rewrite the density

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-008
**Verification Method:** Test

**Requirement:**

The system MUST initialize the density from the reviewed prior and MUST rewrite it when a buy fills. The system MUST NOT rewrite it from an oracle or from a sell.

**Rationale:**

The price path is the fill path.

**Preconditions:**

The market is open for trading.

**Expected Behavior:**

Creation writes the prior. Each accepted buy updates the density.

**Postconditions:**

The density matches the prior plus accepted buys.

**Failure Conditions:**

A rejected buy does not change the density.

**Acceptance Criteria:**

PAC-FR-008.

**Allocation:** Primary owner SUB-TRD.

### SYS-FR-009: Buy probability; face is 1

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-009
**Verification Method:** Test

**Requirement:**

While trading is open, the system MUST sell an outcome set for a cost in USDC. Face MUST be 1 USDC per ordinary hitting share before the recovery rate. Share count and face are equal for that ordinary share. The buyer MUST receive a position that can be claimed after settlement.

**Rationale:**

The product sells probability, not a parimutuel ticket with a different face.

**Preconditions:**

Trading is open. The buyer can pay cost and fee from the vault or the trading session.

**Expected Behavior:**

The signed buy debits cost into trading revenue and fee into the fee ledger, and records the position.

**Postconditions:**

The position exists. Inventory is not reduced by a sell.

**Failure Conditions:**

Insufficient available USDC or a closed market rejects the buy and posts no position.

**Acceptance Criteria:**

PAC-FR-009. Numeric examples in PAC-NUM follow BR-009: face is the position face, and PRD-FR-009 sets that face equal to the share count.

**Allocation:** Primary owner SUB-TRD. Supporting SUB-CUS moves USDC and does not set the price.

### SYS-FR-010: Popular sets become more expensive

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-010
**Verification Method:** Test

**Requirement:**

After a buy of an outcome set, the system MUST price the next buy of that set at least as high, using the density rewrite. The system MUST NOT leave the price unchanged by ignoring the fill.

**Rationale:**

Demand moves the density.

**Preconditions:**

Two buys of the same set, both accepted, with no other density change between them.

**Expected Behavior:**

The second cost is computed from the density that includes the first fill.

**Postconditions:**

The density includes both fills.

**Failure Conditions:**

If the second buy is rejected, the first fill still stands.

**Acceptance Criteria:**

PAC-FR-010.

**Allocation:** Primary owner SUB-TRD. SUB-READ may display the preview and is not the pricing authority.

### SYS-FR-011: Sells are closed

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-011
**Verification Method:** Test

**Requirement:**

The system MUST NOT sell an existing position at the live price. A sell instruction MUST NOT change density or inventory. Inventory stays until settlement claim, refund, or void.

**Rationale:**

A-002 and BR-002. The baseline has no sell.

**Preconditions:**

The trader holds a position.

**Expected Behavior:**

A sell request is rejected.

**Postconditions:**

Position, density, and USDC balances are unchanged by that request.

**Failure Conditions:**

The sell itself is the failure. It must not be partially applied.

**Acceptance Criteria:**

PAC-FR-011.

**Allocation:** Primary owner SUB-TRD.

### SYS-FR-012: Trading close stops both markets

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-012
**Verification Method:** Test

**Requirement:**

At the trading close time locked on the application, the system MUST stop buys and MUST stop new risk quotes. The density MUST freeze. The risk auction MUST NOT remain open after that time.

**Rationale:**

C-006. One close time ends price discovery and new underwriting.

**Preconditions:**

The market was opened with an absolute close time.

**Expected Behavior:**

A buy or a new quote at or after close fails. Existing positions and existing locked quotes remain.

**Postconditions:**

Density is the close density. No new risk capital is accepted.

**Failure Conditions:**

A late transaction does not extend the close time.

**Acceptance Criteria:**

PAC-FR-012.

**Allocation:** Primary owner SUB-TRD for buys and the frozen density. Supporting SUB-RSK rejects new quotes. The keeper may submit the close on time; the rule still holds if a buy arrives after the time.

### SYS-FR-013: Soft solvency

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-013
**Verification Method:** Test

**Requirement:**

The system MUST NOT reject a payable buy because theoretical maximum liability exceeds locked capital. Settlement MUST use realized liability.

**Rationale:**

BR-004. Coverage is not an admission test.

**Preconditions:**

The buy is otherwise valid and payable.

**Expected Behavior:**

The buy fills. Coverage may be displayed as below the theoretical maximum.

**Postconditions:**

The position exists. Settlement later follows SYS-FR-018.

**Failure Conditions:**

An unpaid buy is still rejected. That rejection is not a solvency rejection.

**Acceptance Criteria:**

PAC-FR-013.

**Allocation:** Primary owner SUB-TRD. Supporting SUB-RES and SUB-CUS apply realized liability at settlement.

### SYS-FR-014: Coverage is display only

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-014
**Verification Method:** Test

**Requirement:**

The system MUST display coverage while trading is open. Coverage MUST NOT accept or reject a buy, and MUST NOT be used as the recovery rate.

**Rationale:**

Traders need the display. Settlement uses a different number.

**Preconditions:**

A live market with a readable book.

**Expected Behavior:**

The client shows coverage from locked capital and theoretical maximum liability. The buy path ignores it.

**Postconditions:**

No balance changes because coverage was displayed.

**Failure Conditions:**

If coverage cannot be computed, the display fails visibly and the buy path still follows SYS-FR-013.

**Acceptance Criteria:**

PAC-FR-014.

**Allocation:** Primary owner SUB-READ. Supporting SUB-TRD and SUB-RSK supply the inputs. SUB-TRD enforces the non-rejection rule.

### SYS-FR-015: Underwrite one market in one pool

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-015
**Verification Method:** Test

**Requirement:**

The system MUST keep one risk pool per prediction market. A quote MUST lock collateral for that market only. Every valid quote joins the pool. Rank MUST decide reward order and MUST NOT decide admission. One market MUST accept at most 64 quotes. Locked collateral of one market MUST NOT increase drawable capital of another.

**Rationale:**

A-001 and BR-020. Isolation is PRD-NFR-006.

**Preconditions:**

The risk auction is open and the close time has not passed.

**Expected Behavior:**

The Risk LP locks USDC against one market. The pool records the quote.

**Postconditions:**

Collateral is locked on that market until settlement draws it under the rules or releases it.

**Failure Conditions:**

A 65th quote is rejected. A quote after close is rejected. Collateral does not move to another market's pool.

**Acceptance Criteria:**

PAC-FR-015. PAC-NFR-006.

**Allocation:** Primary owner SUB-RSK. Supporting SUB-CUS holds the locked USDC.

### SYS-FR-016: Committee writes the realized outcome

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-016
**Verification Method:** Test

**Requirement:**

Inside the report window, a committee member MUST be able to submit the realized outcome with evidence. The system MUST NOT accept an oracle update as that outcome.

**Rationale:**

C-003 and BR-013.

**Preconditions:**

Trading is closed. The report window is open. The member is on the committee.

**Expected Behavior:**

`submit_result` records the outcome and the evidence reference.

**Postconditions:**

The outcome is submitted and may still be challenged under SYS-FR-017.

**Failure Conditions:**

A submission outside the window, or from a non-member, fails and does not write the outcome.

**Acceptance Criteria:**

PAC-FR-016.

**Allocation:** Primary owner SUB-RES.

### SYS-FR-017: Challenge, vote, and platform timeout

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-017
**Verification Method:** Test

**Requirement:**

The system MUST support challenge and vote on a submitted outcome. If the vote reaches neither side's threshold, the system MUST wait for the platform. The system MUST NOT automatically mark that case a failed resolution. After the report deadline with no agreed result, only the platform MUST write the outcome, which slashes the bond, or void, which does not slash the bond.

**Rationale:**

A-003 and BR-015.

**Preconditions:**

An outcome was submitted, or the report window ended without an agreed result.

**Expected Behavior:**

Challenge and vote update the case. Platform timeout is a platform key, not a committee key.

**Postconditions:**

The case is agreed, waiting, platform-written, or void. It is not silently failed.

**Failure Conditions:**

A non-platform signer cannot execute platform timeout.

**Acceptance Criteria:**

PAC-FR-017.

**Allocation:** Primary owner SUB-RES. Supporting SUB-CUS locks and slashes or releases bonds.

### SYS-FR-018: Write one recovery rate before any payout

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-018
**Verification Method:** Test

**Requirement:**

When the outcome is final and is not void or failed, the system MUST write liability, payable capital, and one recovery rate before any winner claim. The rate MUST be the rate defined by BR-008. The system MUST NOT pay a winner before that rate exists.

**Rationale:**

Users first. One rate is the settlement.

**Preconditions:**

A final non-void outcome.

**Expected Behavior:**

Settlement computation completes, then claims are accepted.

**Postconditions:**

The rate is stored once for that market.

**Failure Conditions:**

A claim that arrives before the rate is written fails and pays nothing.

**Acceptance Criteria:**

PAC-FR-018. PAC-NUM checks that cite BR-008.

**Allocation:** Primary owner SUB-RES for writing the rate. Supporting SUB-CUS refuses payout before the rate and then pays against it.

### SYS-FR-019: Same rate for every winner

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-019
**Verification Method:** Test

**Requirement:**

The system MUST apply that single recovery rate to every hitting share. The system MUST NOT pay winners in arrival order or with a per-ticket rate.

**Rationale:**

BR-009. Arrival rank is not a payout rank.

**Preconditions:**

SYS-FR-018 has written the rate. Two winners claim.

**Expected Behavior:**

Each claim multiplies hitting face by the same rate.

**Postconditions:**

Both claims used one rate.

**Failure Conditions:**

A second rate cannot be written for a subset of winners.

**Acceptance Criteria:**

PAC-FR-019.

**Allocation:** Primary owner SUB-RES. Supporting SUB-CUS applies the published rate and does not recompute a different one.

### SYS-FR-020: Void and failed resolution refund cost paid

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-020
**Verification Method:** Test

**Requirement:**

If the market is void, or if resolution has explicitly failed, the system MUST refund each trader the cost paid for the position. The system MUST NOT use the recovery rate on that path. A vote that merely missed both thresholds is not an explicit failure.

**Rationale:**

BR-014 and A-003.

**Preconditions:**

Void or an explicit failed resolution.

**Expected Behavior:**

The refund returns cost paid, not a live mark.

**Postconditions:**

The trader's cost is credited. No winner payout uses a recovery rate.

**Failure Conditions:**

A refund claim on a market that is neither void nor explicitly failed fails.

**Acceptance Criteria:**

PAC-FR-020.

**Allocation:** Primary owner SUB-RES for the void or failed decision. Supporting SUB-CUS moves the refund.

### SYS-FR-021: Fees belong only to the platform

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-021
**Verification Method:** Test

**Requirement:**

The fee taken on a fill MUST be credited to the platform fee ledger. The platform MUST be able to claim fees at any time, including after a void. Fees MUST NOT fund the adjustment pool or the cover pool by themselves.

**Rationale:**

BR-010.

**Preconditions:**

A fill charged a fee, or fees have accrued.

**Expected Behavior:**

The platform key claims the fee ledger.

**Postconditions:**

The fee ledger decreases by the claim. Other pots are unchanged by that claim.

**Failure Conditions:**

A non-platform signer cannot claim fees.

**Acceptance Criteria:**

PAC-FR-021.

**Allocation:** Primary owner SUB-CUS.

### SYS-FR-022: Surplus split

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-022
**Verification Method:** Test

**Requirement:**

The system MUST distribute surplus only when the recovery rate is 1 and trading revenue exceeds realized liability, and only by the split in BR-011. If the recovery rate is below 1, surplus MUST be zero. The quoted premium MUST be a cap on the no-draw surplus pot. When liability exceeds trading revenue, that pot is zero and the premium credit is zero. No other ledger is drawn to pay a quoted premium.

**Rationale:**

BR-011. G1 action A-G1-005.

**Preconditions:**

Settlement figures exist.

**Expected Behavior:**

The system either runs the BR-011 split or records zero surplus.

**Postconditions:**

Pots match that rule. No auxiliary premium ledger appears.

**Failure Conditions:**

A surplus claim when the rate is below 1 pays nothing.

**Acceptance Criteria:**

PAC-FR-022. PAC-NUM-001 through PAC-NUM-009, including a quoted premium of zero when liability exceeds trading revenue.

**Allocation:** Primary owner SUB-CUS. SUB-RES publishes the rate. The formula is not restated here.

### SYS-FR-023: Capped adjustment pool

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-023
**Verification Method:** Test

**Requirement:**

The system MUST keep the platform adjustment tap inside the cap defined by BR-012. The tap MUST be attributable per market. Fees alone MUST NOT fill the pool.

**Rationale:**

The adjustment pool is a capped tap, not a second fee ledger.

**Preconditions:**

A market ledger exists.

**Expected Behavior:**

Funding and use of the tap stop at the cap.

**Postconditions:**

The pool balance does not exceed the cap.

**Failure Conditions:**

A tap above the cap fails.

**Acceptance Criteria:**

PAC-FR-023.

**Allocation:** Primary owner SUB-CUS.

### SYS-FR-024: USDC is the only value unit

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-024
**Verification Method:** Test

**Requirement:**

Bookkeeping, collateral, fees, payout, and surplus MUST use Circle SPL USDC only. SOL MUST pay network fees only. The system MUST NOT swap another coin into USDC inside the product and MUST NOT settle in another asset.

**Rationale:**

C-001.

**Preconditions:**

Any value movement.

**Expected Behavior:**

Instructions move USDC. Network fees may be SOL.

**Postconditions:**

No other asset is credited as proceeds.

**Failure Conditions:**

A non-USDC mint is rejected for deposit, collateral, and payout.

**Acceptance Criteria:**

PAC-FR-024.

**Allocation:** Primary owner SUB-CUS. Every other subsystem that moves value calls Custody.

### SYS-FR-025: Region block

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-025
**Verification Method:** Test

**Requirement:**

The system MUST hide a listing from a client whose classified country is on that listing's block list. When the country cannot be classified, the default MUST be allow. Fail-closed MUST be an operator switch and MUST apply only when the block list is non-empty. Settlement, fills, and custody MUST NOT change because of the region decision.

**Rationale:**

BR-018, including the G1 closure of unclassified behavior.

**Preconditions:**

A listing with a block list, and a request that may carry EXT-005.

**Expected Behavior:**

A matching country does not see the listing. An empty block list hides nothing. A missing country hides nothing unless the operator switch is on and the list is non-empty.

**Postconditions:**

On-chain positions are unchanged by the hide.

**Failure Conditions:**

A malformed region code on the listing is rejected at edit time.

**Acceptance Criteria:**

PAC-FR-025.

**Allocation:** Primary owner SUB-CAT.

### SYS-FR-026: Comments on a live market

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-026
**Verification Method:** Test

**Requirement:**

The system MUST accept a comment on a live prediction market from an identified wallet. A comment MUST NOT change density, collateral, fees, or settlement. The system MUST NOT accept a comment on a market that is not live.

**Rationale:**

BR-019.

**Preconditions:**

The market is open and indexed as live. The commenter has a wallet identity.

**Expected Behavior:**

The comment is stored and listed.

**Postconditions:**

Capital figures are unchanged.

**Failure Conditions:**

A comment on an unknown or not-yet-live market is refused.

**Acceptance Criteria:**

PAC-FR-026.

**Allocation:** Primary owner SUB-CAT. Supporting SUB-READ supplies the liveness fact that the market id is indexed. The comment does not write the projection.

### SYS-FR-027: Portfolio and public result

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-027
**Verification Method:** Test

**Requirement:**

The system MUST show a person their positions, vault cash, and estimated coverage, and MUST show the public result of a market after it is known. The portfolio MUST NOT be a second trading book.

**Rationale:**

The person can see claims and cash without a private ledger.

**Preconditions:**

The person has a wallet public key. Projections or chain reads are available.

**Expected Behavior:**

The client reads positions and vault for that key, and the public resolution when present.

**Postconditions:**

The read does not move USDC.

**Failure Conditions:**

A stale projection is labeled by its lag and is not presented as the fill receipt.

**Acceptance Criteria:**

PAC-FR-027.

**Allocation:** Primary owner SUB-READ. Supporting SUB-CUS, SUB-TRD, and SUB-RES are the sources. The read model does not own the balances.

### SYS-FR-028: A receipted fill survives a single-node crash

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-028
**Verification Method:** Test

**Requirement:**

Once a fill is receipted, the system MUST NOT drop it because one trading node crashes. Replaying the fill journal MUST restore the density. A settlement-chain checkpoint MUST NOT be the criterion that the fill exists. A buy that was never receipted MUST NOT be a position.

**Rationale:**

C-007 and BR-023.

**Preconditions:**

A buy has a receipt from the fast trading path.

**Expected Behavior:**

After the trading node stops, replay restores the fill and the density.

**Postconditions:**

The trader's shares and the density match the journal of receipted fills.

**Failure Conditions:**

Loss of an unreceipted request creates no position and no debit.

**Acceptance Criteria:**

PAC-FR-028.

**Allocation:** Primary owner SUB-TRD. Supporting SUB-READ stores the fill journal used for replay and claim display. The journal is not a second authority above the receipt.

### SYS-FR-029: Operations visibility without custody

**Type:** Functional
**Priority:** Must
**Source:** PRD-FR-029
**Verification Method:** Test

**Requirement:**

The operations screen MUST show index lag, coverage, vault identity, adjustment-pool balance, cover-pool balance and its claim window, keeper heartbeat, and per-market adjustment taps by market name. The screen MUST NOT withdraw the vault. Keeper actions that close, checkpoint, or alert MUST run through the keeper interface, not through that screen.

**Rationale:**

Operators need health without a custody key in the browser.

**Preconditions:**

The system is running.

**Expected Behavior:**

The screen reads those figures. No withdraw control is present. The keeper uses the CLI.

**Postconditions:**

Using the screen does not move USDC.

**Failure Conditions:**

A missing heartbeat is shown as not healthy. It does not grant withdraw.

**Acceptance Criteria:**

PAC-FR-029.

**Allocation:** Primary owner SUB-READ for the screen's data. Supporting SUB-NTF for the heartbeat record. The keeper is ACT-007 and is not a subsystem. SUB-CUS refuses a withdraw that originates from the screen.

### SYS-FR-030: Optional display translation and cover image

**Type:** Functional
**Priority:** Could
**Source:** PRD-FR-030
**Verification Method:** Test

**Requirement:**

The system MAY store optional BCP-47 strings for title, event, and description, and MAY store an optional cover image as listing metadata. Display MUST prefer the user's locale, then a parent locale, then English. Non-English text MUST be labeled as a translation and MUST be switchable back to English. Search MUST match canonical English and the requested locale. Canonical English MUST NOT change after the market is open. Locale strings and the cover MUST NOT create a second market and MUST NOT enter payable capital.

**Rationale:**

A readable card must not fork settlement.

**Preconditions:**

Canonical English already identifies the event.

**Expected Behavior:**

A matching locale sees the translation, labeled, with a control for English.

**Postconditions:**

The live market count and capital figures are unchanged.

**Failure Conditions:**

A write that would alter canonical English after open is rejected.

**Acceptance Criteria:**

PAC-FR-030.

**Allocation:** Primary owner SUB-CAT. Supporting SUB-READ displays the locale and the cover through IX-015. The translation does not write the projection's capital fields. This requirement is not a substitute for any Must requirement.

## 3.3 Business Workflows

The system workflows are the product processes BP-001 through BP-005. Use cases UC-001 through UC-008 remain the actor workflows. This specification does not add a workflow the product does not have.

| Workflow | System requirements |
|---|---|
| BP-001 Open a prediction market | SYS-FR-004, SYS-FR-005, SYS-FR-006, SYS-FR-007 |
| BP-002 Trade | SYS-FR-002, SYS-FR-003, SYS-FR-008, SYS-FR-009, SYS-FR-010, SYS-FR-011, SYS-FR-012, SYS-FR-013, SYS-FR-014 |
| BP-003 Underwrite | SYS-FR-015, SYS-FR-012 |
| BP-004 Resolve and settle | SYS-FR-016, SYS-FR-017, SYS-FR-018, SYS-FR-019, SYS-FR-020 |
| BP-005 Surplus and fees | SYS-FR-021, SYS-FR-022, SYS-FR-023 |

## 3.4 State Transitions

| Object | States the system must distinguish | Authority |
|---|---|---|
| Application | Pending, rejected, duplicate, approved | SUB-CAT |
| Prediction market trading | Not live, trading open, trading closed, density frozen | SUB-TRD |
| Risk auction | Closed, open, locked at trading close | SUB-RSK |
| Resolution case | None, submitted, challenged, voted, waiting for platform, final outcome, void, explicit failure | SUB-RES |
| Query credential | Absent, valid, ended by disconnect | SUB-ACC |
| Trading session | Absent, live, revoked | SUB-TRD |

A waiting vote is not an explicit failure. An application is not a live market. Trading closed is not the same state as the report window.

## 3.5 Exception Handling

| Condition | System behavior | Requirement |
|---|---|---|
| Sell request | Reject, no state change | SYS-FR-011 |
| Buy after close | Reject | SYS-FR-012 |
| Buy while theoretical liability is high, and the buy is payable | Accept | SYS-FR-013 |
| Close time already passed at approval | Do not open | SYS-FR-005 |
| Vote misses both thresholds | Wait for platform | SYS-FR-017 |
| Country header absent | Allow, unless the operator fail-closed switch is on and the block list is non-empty | SYS-FR-025 |
| Trading node crash after receipt | Replay journal | SYS-FR-028 |
| Unreceipted buy | No position | SYS-FR-028 |
| Operations screen withdraw | Not provided | SYS-FR-029 |

# 4. System Interface Requirements

## 4.1 User Interfaces

### SYS-IF-006: Web client

**Type:** Interface
**Priority:** Must
**Source:** PRD-NFR-012, PRD §8
**Verification Method:** Test

**Requirement:**

The system MUST provide the human workflows through one Next.js client, including browser, PWA, in-wallet browser, and the official Android TWA. The system MUST NOT require a store application.

**Rationale:**

C-002 and PRD-NFR-012.

**Preconditions:**

A current browser or the TWA shell.

**Expected Behavior:**

The same client reaches lobby, market, auctions, portfolio, create, review, committee entry, and the read-only operations screen.

**Postconditions:**

No store billing account is created.

**Failure Conditions:**

N/A — the absence of a store client is the requirement, not a runtime error.

**Acceptance Criteria:**

PAC-NFR-012.

**Allocation:** The client is a deployment unit, not a subsystem. Each screen calls the subsystem that owns the data.

### SYS-IF-007: CLI and keeper

**Type:** Interface
**Priority:** Must
**Source:** PRD-FR-029
**Verification Method:** Test

**Requirement:**

The system MUST expose keeper close, checkpoint, and alert through the CLI. Those writes MUST NOT be exposed on the operations screen.

**Rationale:**

The browser session is not a custody or lifecycle key.

**Preconditions:**

An operator key for the keeper.

**Expected Behavior:**

The CLI submits the chain instructions and writes the heartbeat.

**Postconditions:**

The operations screen can show the heartbeat and still cannot withdraw.

**Failure Conditions:**

A screen request to withdraw or to close is not an interface of the screen.

**Acceptance Criteria:**

PAC-FR-029.

**Allocation:** ACT-007 uses SUB-TRD and SUB-RES interfaces. SUB-NTF records the heartbeat. SUB-READ displays it.

## 4.2 External System Interfaces

| ID | External system | The system must |
|---|---|---|
| SYS-IF-001 | EXT-001 Wallet | Request signatures for SIWS, deposits, session changes, buys, risk, and resolution. Never receive the private key. |
| SYS-IF-002 | EXT-002 Solana | Submit signed settlement-chain transactions and read accounts. |
| SYS-IF-003 | EXT-003 MagicBlock | Submit signed fast-path buys and receive the receipt that defines the fill. |
| SYS-IF-004 | EXT-004 USDC | Move only this mint for value. |
| SYS-IF-005 | EXT-005 Country header | Read an optional country. Absence is unclassified, not a country code. |

### SYS-IF-001: Wallet

**Type:** Interface
**Priority:** Must
**Source:** PRD-FR-001
**Verification Method:** Test

**Requirement:**

The system MUST request signatures from EXT-001 and MUST NOT take custody of the private key.

**Rationale:**

The person signs. The system attributes.

**Preconditions:**

A Wallet Standard session in the client.

**Expected Behavior:**

Sign-in, spend, and revoke prompts are wallet prompts.

**Postconditions:**

The system holds signatures and public keys, not secret keys.

**Failure Conditions:**

User rejection stops the action.

**Acceptance Criteria:**

PAC-FR-001.

**Allocation:** SUB-ACC for SIWS. The signing subsystem for each spend is the owner of that action.

### SYS-IF-002: Settlement chain

**Type:** Interface
**Priority:** Must
**Source:** PRD-NFR-002
**Verification Method:** Test

**Requirement:**

Create, custody, risk lock, resolution, and settlement MUST be settlement-chain transactions. They MUST NOT be required to meet the 10 millisecond fill budget.

**Rationale:**

PRD-NFR-002.

**Preconditions:**

A configured Solana RPC.

**Expected Behavior:**

The client or keeper submits a signed transaction and waits for cluster confirmation.

**Postconditions:**

The account change is the settlement-chain account change.

**Failure Conditions:**

A dropped transaction does not change accounts. The client may resubmit the same signed transaction. There is no product-specified automatic retry count.

**Acceptance Criteria:**

PAC-NFR-002.

**Allocation:** SUB-TRD, SUB-RSK, SUB-CUS, and SUB-RES for their own instructions.

### SYS-IF-003: Fast trading path

**Type:** Interface
**Priority:** Must
**Source:** PRD-NFR-001, PRD-FR-028
**Verification Method:** Test

**Requirement:**

A receipted buy MUST be accepted on the fast trading path. The receipt, not a later settlement-chain checkpoint, MUST establish the fill.

**Rationale:**

C-007.

**Preconditions:**

The book is delegated and the session or wallet can sign.

**Expected Behavior:**

The gateway forwards the signed transaction. The path returns a receipt.

**Postconditions:**

The fill is durable under SYS-FR-028.

**Failure Conditions:**

No receipt means no fill.

**Acceptance Criteria:**

PAC-NFR-001 and PAC-FR-028.

**Allocation:** Primary owner SUB-TRD. The gateway is the forwarder and is not an owner of fills.

### SYS-IF-004: USDC mint

**Type:** Interface
**Priority:** Must
**Source:** PRD-FR-024
**Verification Method:** Inspection

**Requirement:**

Value instructions MUST name the Circle USDC mint configured for that cluster.

**Rationale:**

C-001.

**Preconditions:**

The mint address is configured.

**Expected Behavior:**

Token accounts for deposit, lock, fee, payout, and surplus use that mint.

**Postconditions:**

No other mint is a vault asset.

**Failure Conditions:**

A different mint is rejected.

**Acceptance Criteria:**

PAC-FR-024.

**Allocation:** SUB-CUS.

### SYS-IF-005: Country header

**Type:** Interface
**Priority:** Must
**Source:** PRD-FR-025
**Verification Method:** Test

**Requirement:**

The system MUST read the region only from the optional headers named in SYS-CTX-CPM-001 EXT-005, or from the operator default when that default is configured. The system MUST NOT require an embedded GeoIP database.

**Rationale:**

The implemented classification input is the header. The product does not name a GeoIP vendor.

**Preconditions:**

A listing read.

**Expected Behavior:**

A present country code is normalized. An empty or `xx` header is unclassified.

**Postconditions:**

SYS-FR-025 applies.

**Failure Conditions:**

Header absence follows the allow default.

**Acceptance Criteria:**

PAC-FR-025.

**Allocation:** SUB-CAT.

## 4.3 Communication Interfaces

| Path | Mechanism | Owner of the payload |
|---|---|---|
| Person to query API | HTTPS JSON under `/v1` | The subsystem that owns the resource |
| Person to live display | WebSocket on the Market API | SUB-READ |
| Person to fast path | Signed transaction via the trading gateway | SUB-TRD |
| Person or keeper to settlement | Signed Solana transaction | The program context |
| Heartbeat | Notification log record: slot, time, last action, market, and ok | SUB-NTF |
| Inbox | Notification log record `{ts, kind, market}` | SUB-NTF |

Request and response fields for each HTTP route are an interface-control concern of Phase 5. This specification requires the paths to exist for the behaviors above and requires that a query response is not a fill receipt.

## 4.4 Protocol Requirements

| Protocol | Requirement |
|---|---|
| HTTPS | Query and catalog traffic from the client. |
| WebSocket | Display push. A push is not a receipt. |
| Solana transaction | Settlement-chain writes. |
| Ephemeral-rollup transaction | Fast-path buys. |
| SIWS | Query sign-in. The signed statement's purpose is query. |
| SPL token | USDC movements. |

No product requirement selects a message-broker protocol. This specification does not add one.

# 5. System Non-Functional Requirements

## 5.1 Performance

### SYS-NFR-001: Fast-path trade latency

**Type:** Non-functional
**Priority:** Must
**Source:** PRD-NFR-001
**Verification Method:** Test

**Requirement:**

The fast trading path MUST complete a receipted fill in under 10 milliseconds, excluding the person's network outside that path.

**Rationale:**

The in-play path is a different class from settlement.

**Preconditions:**

The product's stated trading workload.

**Expected Behavior:**

Measured fill latency on that path is below 10 ms.

**Postconditions:**

The measurement excludes the person's network outside the path.

**Failure Conditions:**

A measurement that includes the person's external network is not evidence for this requirement.

**Acceptance Criteria:**

PAC-NFR-001.

**Allocation:** Primary owner SUB-TRD. The gateway forward is inside the path. The browser's network to the gateway is outside it when it is the person's network beyond the path boundary defined by the product.

### SYS-NFR-002: Settlement latency class

**Type:** Non-functional
**Priority:** Must
**Source:** PRD-NFR-002
**Verification Method:** Test

**Requirement:**

Settlement, committee votes, and fund transfers MUST run on the settlement chain and MUST NOT be required to meet the 10 millisecond fill target.

**Rationale:**

Those actions are L1 actions.

**Preconditions:**

A settlement or vote test.

**Expected Behavior:**

The test uses cluster confirmation, not the fill budget.

**Postconditions:**

N/A — the requirement constrains the pass condition.

**Failure Conditions:**

A test that fails settlement for exceeding 10 ms is an invalid test of this requirement.

**Acceptance Criteria:**

PAC-NFR-002.

**Allocation:** Cross-subsystem. SUB-CUS, SUB-RES, and SUB-RSK each keep their settlement-chain actions outside the 10 millisecond fill budget. No one of them owns the latency class alone. The fill budget remains SYS-NFR-001 on SUB-TRD.

### SYS-NFR-003: Outcome grid

**Type:** Non-functional
**Priority:** Must
**Source:** PRD-NFR-003
**Verification Method:** Test

**Requirement:**

A one-dimensional grid MUST default to 256 nodes. The system MUST accept 512 and 1024 as finer grids. A requested size below 32 MUST be warned or rejected. A floor of 8 MUST NOT be offered as the product default.

**Rationale:**

The density needs a stated resolution.

**Preconditions:**

Market application or create.

**Expected Behavior:**

Omitted size becomes 256. 512 and 1024 are accepted. Below 32 is warned or rejected.

**Postconditions:**

The open market has an allowed grid size.

**Failure Conditions:**

A default of 8 is a failure of this requirement.

**Acceptance Criteria:**

PAC-NFR-003.

**Allocation:** Primary owner SUB-TRD. SUB-CAT carries the requested size on the application.

## 5.2 Availability

### SYS-NFR-004: No monthly availability percentage

**Type:** Non-functional
**Priority:** Must
**Source:** PRD-NFR-004
**Verification Method:** Inspection

**Requirement:**

The system specification MUST NOT claim a monthly availability percentage, a maintenance window, or a service-wide recovery-time objective. It MUST NOT copy an availability or backup percentage from another system's standard. Durability of a receipted fill remains SYS-FR-028. Operator visibility remains SYS-FR-029. Component backup objectives, if any, belong to a later infrastructure phase and are not success gates for this baseline.

**Rationale:**

The product decision is that there is no such percentage. Inventing one would contradict G1.

**Preconditions:**

N/A — this is a specification constraint.

**Expected Behavior:**

No monthly availability percentage, maintenance window, or service-wide recovery-time objective appears as a requirement.

**Postconditions:**

SYS-FR-028 and SYS-FR-029 stay in force.

**Failure Conditions:**

Adding a monthly percentage is a requirements defect.

**Acceptance Criteria:**

PAC-NFR-004.

**Allocation:** Cross-cutting. Accountable owner is the system requirements document. No subsystem may introduce a monthly percentage.

## 5.3 Reliability

Reliability of fills is SYS-FR-028. Reliability of settlement is the settlement-chain transaction succeeding or failing atomically. Projection rebuild is required of SUB-READ and is not a fill-existence rule.

There is no separate numeric reliability target beyond those requirements.

## 5.4 Security

### SYS-NFR-005: Authority boundaries

**Type:** Non-functional
**Priority:** Must
**Source:** PRD-NFR-005
**Verification Method:** Test

**Requirement:**

The system MUST enforce these boundaries: a trading session can perform bounded buys only; fee claim and platform timeout are the protocol platform only; the operations screen cannot withdraw the vault; a market is shown as live only with the official platform identity; loss of a session is capped by the authorized size and term.

**Rationale:**

Authority is split by action.

**Preconditions:**

The corresponding feature is in use.

**Expected Behavior:**

Each forbidden action fails.

**Postconditions:**

The forbidden action moves no funds and changes no outcome.

**Failure Conditions:**

A successful forbidden action is a defect.

**Acceptance Criteria:**

PAC-NFR-005.

**Allocation:** SUB-TRD owns the session boundary. SUB-CUS owns fee claim and vault withdraw. SUB-RES owns platform timeout. SUB-CAT owns the live-listing gate. Loss cap is SUB-TRD.

### SYS-NFR-010: Fills are public

**Type:** Non-functional
**Priority:** Must
**Source:** PRD-NFR-010
**Verification Method:** Test

**Requirement:**

A receipted fill MUST be publicly observable. The system MUST NOT keep a private fill ledger that can contradict the public receipt.

**Rationale:**

The density is a public price.

**Preconditions:**

A receipted fill.

**Expected Behavior:**

A third party can observe the fill from the public trading path or its public projection.

**Postconditions:**

The projection may lag. It must not be a different private history.

**Failure Conditions:**

A fill that exists only in an operator-private store is a defect.

**Acceptance Criteria:**

PAC-NFR-010.

**Allocation:** Primary owner SUB-TRD. Supporting SUB-READ publishes the projection.

## 5.5 Scalability

### SYS-NFR-006: Many markets, isolated collateral

**Type:** Non-functional
**Priority:** Must
**Source:** PRD-NFR-006
**Verification Method:** Test

**Requirement:**

The system MUST host more than one prediction market at the same time. Collateral locked on one market MUST NOT increase drawable capital on another. One market MUST accept at most 64 risk quotes.

**Rationale:**

Markets are isolated underwriting pools.

**Preconditions:**

Two open markets.

**Expected Behavior:**

Each market settles on its own liability and its own risk capital. The 65th quote on one market fails.

**Postconditions:**

The other market's pool is unchanged.

**Failure Conditions:**

A draw that pulls the other market's collateral is a defect.

**Acceptance Criteria:**

PAC-NFR-006.

**Allocation:** Primary owner SUB-RSK. Supporting SUB-CUS isolates balances. SUB-TRD isolates density per market.

## 5.6 Privacy

The system does not offer a private account. Fills are public under SYS-NFR-010. The query credential identifies a public key the person already reveals to the chain. Region handling must not change settlement under SYS-FR-025. No additional privacy target is specified.

## 5.7 Observability

### SYS-NFR-013: Operator-visible health

**Type:** Non-functional
**Priority:** Must
**Source:** PRD-NFR-013
**Verification Method:** Test

**Requirement:**

An operator MUST be able to see whether the index is lagging, whether the keeper heartbeat is current, and whether the read path answers. Those signals MUST NOT include a vault withdraw.

**Rationale:**

PRD-FR-029 is the detailed screen. This requirement is the health obligation.

**Preconditions:**

The processes are deployed.

**Expected Behavior:**

Health and operations reads return the signals or an explicit failure.

**Postconditions:**

No USDC moves.

**Failure Conditions:**

A silent healthy status while the heartbeat is absent is a defect.

**Acceptance Criteria:**

PAC-NFR-013. PAC-FR-029.

**Allocation:** Primary owner SUB-READ. Supporting SUB-NTF for the heartbeat.

### SYS-NFR-007: Recognizable markets and explicit tickets

**Type:** Non-functional
**Priority:** Must
**Source:** PRD-NFR-007
**Verification Method:** Test

**Requirement:**

The system MUST present a prediction market by its canonical English identity and MUST present a ticket as an explicit outcome set, not as an unlabeled balance.

**Rationale:**

The person must see what they bought.

**Preconditions:**

A live market and a position.

**Expected Behavior:**

Lobby and ticket views show the English identity and the set.

**Postconditions:**

A translation under SYS-FR-030 does not replace the canonical identity.

**Failure Conditions:**

A live market with no canonical English identity is a defect.

**Acceptance Criteria:**

PAC-NFR-007.

**Allocation:** SUB-CAT owns the identity. SUB-READ presents it. SUB-TRD owns the set that was bought.

### SYS-NFR-008: One statement of a locked rule

**Type:** Non-functional
**Priority:** Must
**Source:** PRD-NFR-008
**Verification Method:** Inspection

**Requirement:**

The system documents MUST cite BR-CPM-001 for a commercial rule and MUST NOT publish a second statement of that rule.

**Rationale:**

Conflicting formulas are defects even when the code is right.

**Preconditions:**

A document that needs the recovery rate, surplus, fees, or the adjustment cap.

**Expected Behavior:**

The document names BR-008, BR-010, BR-011, or BR-012.

**Postconditions:**

N/A.

**Failure Conditions:**

A restated formula that differs from the business rule is a defect.

**Acceptance Criteria:**

PAC-NFR-008.

**Allocation:** Cross-cutting documentation rule. Runtime owners remain the subsystems in §3.2.

### SYS-NFR-009: External facts stay outside settlement

**Type:** Non-functional
**Priority:** Must
**Source:** PRD-NFR-009
**Verification Method:** Test

**Requirement:**

External facts, including a country header and any off-chain comment, MUST NOT write the realized outcome or the recovery rate.

**Rationale:**

Only the resolution path writes the outcome.

**Preconditions:**

A region hide or a comment.

**Expected Behavior:**

Settlement accounts do not change.

**Postconditions:**

The outcome is unchanged.

**Failure Conditions:**

A comment or header that changes ρ is a defect.

**Acceptance Criteria:**

PAC-NFR-009.

**Allocation:** SUB-CAT for comments and region. SUB-RES is the only writer of the outcome and the rate.

### SYS-NFR-011: No accessibility conformance claim

**Type:** Non-functional
**Priority:** Must
**Source:** PRD-NFR-011
**Verification Method:** Inspection

**Requirement:**

The system specification MUST NOT claim an accessibility conformance level. The client MUST still be the web client in SYS-IF-006.

**Rationale:**

G1 closed this as Must, with no conformance level.

**Preconditions:**

N/A.

**Expected Behavior:**

No WCAG or other conformance level is stated as a requirement.

**Postconditions:**

N/A.

**Failure Conditions:**

Adding a conformance level without a product change is a defect.

**Acceptance Criteria:**

PAC-NFR-011.

**Allocation:** Cross-cutting. The web client remains in scope. No subsystem owns a conformance number.

### SYS-NFR-012: Web client, not a store app

**Type:** Non-functional
**Priority:** Must
**Source:** PRD-NFR-012
**Verification Method:** Inspection

**Requirement:**

The user client MUST be the Next.js client. The system MUST NOT include a Flutter client, a React Native client, store billing, or an in-store prompt to buy chips elsewhere.

**Rationale:**

PRD §3.2.

**Preconditions:**

N/A.

**Expected Behavior:**

The shipped user interface is the web client and the TWA shell around it.

**Postconditions:**

N/A.

**Failure Conditions:**

Adding a store client is out of scope.

**Acceptance Criteria:**

PAC-NFR-012.

**Allocation:** Deployment unit of the web client. Not a bounded context.

# 6. System Constraints

| ID | Constraint | Source |
|---|---|---|
| SYS-CON-001 | Circle SPL USDC only for value. SOL for network fees only. | C-001, SYS-FR-024 |
| SYS-CON-002 | Solana settlement, MagicBlock fast path, Anchor programs, Next.js client, no store listing. | C-002 |
| SYS-CON-003 | No oracle writes the realized outcome. | C-003, SYS-FR-016 |
| SYS-CON-004 | Protocol parameters are copied at creation. The applicant cannot set them. | C-004, SYS-FR-005 |
| SYS-CON-005 | Product noun is prediction market. | C-005 |
| SYS-CON-006 | Trading close is absolute. Risk auction closes with it. | C-006, SYS-FR-012 |
| SYS-CON-007 | A settlement-chain checkpoint does not define a fill. | C-007, SYS-FR-028 |
| SYS-CON-008 | No monthly availability percentage and no accessibility conformance level. | SYS-NFR-004, SYS-NFR-011 |

# 7. System Operational Requirements

### SYS-OP-001: Keeper is not the operations screen

**Type:** Operational
**Priority:** Must
**Source:** PRD-FR-029
**Verification Method:** Test

**Requirement:**

The operator MUST be able to run close, checkpoint, and alert from the keeper interface. The operations screen MUST remain read-only.

**Rationale:**

Same split as SYS-FR-029, stated as an operating rule.

**Preconditions:**

A deployed keeper key.

**Expected Behavior:**

Lifecycle writes come from the CLI. The screen only reads.

**Postconditions:**

The screen session holds no vault authority.

**Failure Conditions:**

A screen control that submits a vault or close instruction is a defect.

**Acceptance Criteria:**

PAC-FR-029.

**Allocation:** ACT-007, SUB-READ, SUB-NTF.

### SYS-OP-002: Projections are rebuildable

**Type:** Operational
**Priority:** Must
**Source:** SYS-FR-027, SYS-NFR-010
**Verification Method:** Test

**Requirement:**

The operator MUST be able to rebuild the read model from the chain and the fill journal. The rebuild MUST NOT be required to create a fill that has no receipt.

**Rationale:**

The database is not the ledger.

**Preconditions:**

Chain history and the journal of receipted fills are available.

**Expected Behavior:**

A rebuilt projection matches that history.

**Postconditions:**

Custody and settlement accounts are not rewritten by the rebuild.

**Failure Conditions:**

A rebuild that invents a fill is a defect.

**Acceptance Criteria:**

Inspection of the projection against chain accounts and the journal, under PAC-FR-027 and PAC-FR-028.

**Allocation:** SUB-READ, with SUB-TRD as the receipt authority.

### SYS-OP-003: No invented availability operation

**Type:** Operational
**Priority:** Must
**Source:** SYS-NFR-004
**Verification Method:** Inspection

**Requirement:**

Operations MUST NOT depend on a monthly availability percentage that the product does not set.

**Rationale:**

There is nothing to page on for that number.

**Preconditions:**

N/A.

**Expected Behavior:**

Operators use heartbeat, lag, and health.

**Postconditions:**

N/A.

**Failure Conditions:**

N/A.

**Acceptance Criteria:**

PAC-NFR-004.

**Allocation:** Cross-cutting.

# 8. Verification Requirements

Each SYS-FR and SYS-NFR names a PAC scenario. Verification executes those scenarios. A code-review comment is not a pass, which is the evidence rule already in PAC-CPM-001 §1.3.

| Method | Used for |
|---|---|
| Test | Behavioral requirements and measurable NFRs |
| Inspection | SYS-NFR-004, SYS-NFR-008, SYS-NFR-011, SYS-NFR-012, SYS-IF-004's mint configuration |

Phase 2 does not execute the tests. Gates G6 and G7 do.

# 9. Requirement Traceability

This section is the system requirement traceability matrix for Gate P2.

| System ID | Product ID | Business rule | Owner | Supporting | Acceptance |
|---|---|---|---|---|---|
| SYS-FR-001 | PRD-FR-001 | — | SUB-ACC | all contexts use the public key | PAC-FR-001 |
| SYS-FR-002 | PRD-FR-002 | BR-022 | SUB-CUS | — | PAC-FR-002 |
| SYS-FR-003 | PRD-FR-003 | — | SUB-TRD | — | PAC-FR-003 |
| SYS-FR-004 | PRD-FR-004 | BR-016 | SUB-CAT | SUB-ACC | PAC-FR-004 |
| SYS-FR-005 | PRD-FR-005 | BR-001 | SUB-CAT | SUB-TRD, SUB-RSK | PAC-FR-005 |
| SYS-FR-006 | PRD-FR-006 | BR-017 | SUB-CAT | — | PAC-FR-006 |
| SYS-FR-007 | PRD-FR-007 | — | SUB-TRD | SUB-CAT | PAC-FR-007 |
| SYS-FR-008 | PRD-FR-008 | — | SUB-TRD | — | PAC-FR-008 |
| SYS-FR-009 | PRD-FR-009 | BR-005 | SUB-TRD | SUB-CUS | PAC-FR-009 |
| SYS-FR-010 | PRD-FR-010 | BR-006 | SUB-TRD | SUB-READ | PAC-FR-010 |
| SYS-FR-011 | PRD-FR-011 | BR-002 | SUB-TRD | — | PAC-FR-011 |
| SYS-FR-012 | PRD-FR-012 | BR-003 | SUB-TRD | SUB-RSK | PAC-FR-012 |
| SYS-FR-013 | PRD-FR-013 | BR-004 | SUB-TRD | SUB-RES, SUB-CUS | PAC-FR-013 |
| SYS-FR-014 | PRD-FR-014 | — | SUB-READ | SUB-TRD, SUB-RSK | PAC-FR-014 |
| SYS-FR-015 | PRD-FR-015 | BR-020, BR-021 | SUB-RSK | SUB-CUS | PAC-FR-015 |
| SYS-FR-016 | PRD-FR-016 | BR-013 | SUB-RES | — | PAC-FR-016 |
| SYS-FR-017 | PRD-FR-017 | BR-015 | SUB-RES | SUB-CUS | PAC-FR-017 |
| SYS-FR-018 | PRD-FR-018 | BR-007, BR-008 | SUB-RES | SUB-CUS | PAC-FR-018 |
| SYS-FR-019 | PRD-FR-019 | BR-009 | SUB-RES | SUB-CUS | PAC-FR-019 |
| SYS-FR-020 | PRD-FR-020 | BR-014 | SUB-RES | SUB-CUS | PAC-FR-020 |
| SYS-FR-021 | PRD-FR-021 | BR-010 | SUB-CUS | — | PAC-FR-021 |
| SYS-FR-022 | PRD-FR-022 | BR-011 | SUB-CUS | SUB-RES | PAC-FR-022 |
| SYS-FR-023 | PRD-FR-023 | BR-012 | SUB-CUS | — | PAC-FR-023 |
| SYS-FR-024 | PRD-FR-024 | BR-022 | SUB-CUS | value-moving contexts | PAC-FR-024 |
| SYS-FR-025 | PRD-FR-025 | BR-018 | SUB-CAT | — | PAC-FR-025 |
| SYS-FR-026 | PRD-FR-026 | BR-019 | SUB-CAT | SUB-READ | PAC-FR-026 |
| SYS-FR-027 | PRD-FR-027 | — | SUB-READ | SUB-TRD, SUB-CUS, SUB-RES | PAC-FR-027 |
| SYS-FR-028 | PRD-FR-028 | BR-023 | SUB-TRD | SUB-READ | PAC-FR-028 |
| SYS-FR-029 | PRD-FR-029 | — | SUB-READ | SUB-NTF, SUB-CUS | PAC-FR-029 |
| SYS-FR-030 | PRD-FR-030 | BR-016 | SUB-CAT | SUB-READ | PAC-FR-030 |
| SYS-NFR-001 | PRD-NFR-001 | — | SUB-TRD | gateway forwarder | PAC-NFR-001 |
| SYS-NFR-002 | PRD-NFR-002 | — | Cross-subsystem: SUB-CUS, SUB-RES, SUB-RSK | — | PAC-NFR-002 |
| SYS-NFR-003 | PRD-NFR-003 | — | SUB-TRD | SUB-CAT | PAC-NFR-003 |
| SYS-NFR-004 | PRD-NFR-004 | — | cross-cutting | — | PAC-NFR-004 |
| SYS-NFR-005 | PRD-NFR-005 | — | Cross-subsystem, split in §5.4 | — | PAC-NFR-005 |
| SYS-NFR-006 | PRD-NFR-006 | BR-021 | SUB-RSK | SUB-CUS, SUB-TRD | PAC-NFR-006 |
| SYS-NFR-007 | PRD-NFR-007 | BR-016 | SUB-CAT | SUB-READ, SUB-TRD | PAC-NFR-007 |
| SYS-NFR-008 | PRD-NFR-008 | BR-008 | cross-cutting | — | PAC-NFR-008 |
| SYS-NFR-009 | PRD-NFR-009 | BR-013 | SUB-RES | SUB-CAT | PAC-NFR-009 |
| SYS-NFR-010 | PRD-NFR-010 | — | SUB-TRD | SUB-READ | PAC-NFR-010 |
| SYS-NFR-011 | PRD-NFR-011 | — | cross-cutting | — | PAC-NFR-011 |
| SYS-NFR-012 | PRD-NFR-012 | — | web client | — | PAC-NFR-012 |
| SYS-NFR-013 | PRD-NFR-013 | — | SUB-READ | SUB-NTF | PAC-NFR-013 |

Every in-scope PRD functional requirement and every specified PRD non-functional requirement appears once in the Source column of §3.1 or §5. PRD §3.2 Won't Have items have no system requirement.

# 10. Open Issues

No system requirement is unresolved. Product open issues OI-001 through OI-005 are closed under baseline G1. Architecture observations, including the HTTP review allowlist and the unused narrative middleware, are recorded in SYS-ARCH-CPM-001 and ADR-006. They do not remove or weaken a requirement in this document.
