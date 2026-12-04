# Use Case Specification

**Document ID:** UC-CPM-001
**Version:** 1.0.2
**Status:** Baselined
**Owner:** Product Owner
**Author:** Business Analyst
**Reviewers:** Product Reviewer
**Created:** 2026-12-03
**Last Updated:** 2026-12-03

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-03 | Business Analyst | Primary actor scenarios for the Phase 1 baseline. |
| 1.0.1 | 2026-12-03 | Business Analyst | Unclassified region and zero premium credit when liability exceeds trading revenue. |
| 1.0.2 | 2026-12-03 | Business Analyst | Closed A-G1-008. Related-document pins match the headers in force. No use-case text changed. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Product Owner | Approved | 2026-12-03 |
| Technical Reviewer | Product Reviewer | Complete | 2026-12-03 |
| Approver | Product Owner | Approved | 2026-12-03 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| PRD-CPM-001 | Product Requirements Document | 1.0.2 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |
| UJ-CPM-001 | User Journey Specification | 1.0.1 |
| PAC-CPM-001 | Product Acceptance Criteria | 1.0.2 |

## 1. Purpose

Describe how actors achieve a business goal with the product. This document is included because the product has several actors whose scenarios are not a single workflow. Phase 1 exit criterion 3 requires those workflows. Screen-to-screen narrative is UJ-CPM-001.

## 2. Actors

| Actor | Kind |
|---|---|
| Applicant | Primary |
| Reviewer | Primary |
| Trader | Primary |
| Risk LP | Primary |
| Committee member | Primary |
| Authorized reporter | Supporting. Same submission as a committee member. |
| Platform operator | Primary |
| Visitor | Primary for the region-block case only |
| Wallet | Supporting |
| Protocol | Supporting. Supplies locked fee, bond, and platform identity. |

```mermaid
flowchart LR
    Applicant --> UC001["UC-001 Open a market"]
    Reviewer --> UC001
    Trader --> UC002["UC-002 Buy a set"]
    RiskLP["Risk LP"] --> UC003["UC-003 Lock risk capital"]
    Committee["Committee"] --> UC004["UC-004 Finalize the outcome"]
    Platform["Platform"] --> UC004
    Trader --> UC005["UC-005 Claim or refund"]
    Platform --> UC006["UC-006 Fees and surplus"]
    Trader --> UC007["UC-007 Comment"]
    Visitor --> UC008["UC-008 Region block"]
```

Diagram title: Use case overview.

Purpose: Name the primary scenarios and their actors.

Description: Opening a market needs both applicant and reviewer. Finalizing an outcome needs the committee or, after the deadline, the platform. Buying, claiming, and commenting are trader scenarios. Region block is the visitor’s negative scenario.

Assumption: A person may hold more than one role. The use case still checks the role’s authority.

---

## UC-001: Open a prediction market

**Primary Actor:** Applicant
**Supporting Actors:** Reviewer, Protocol, Wallet
**Goal:** Turn an event into one live prediction market with trading and the risk auction open.
**Priority:** Must Have

### Preconditions

The applicant can sign with a wallet. The canonical English title, event, and description identify the outcome. The trading close time is in the future at approval. Report-open time is at or after trading close. No pending or open application has the same duplicate key (BR-017).

### Trigger

The applicant submits the application.

### Main Success Scenario

1. The applicant chooses one distribution family, the prior, the outcome domain, the resolution rule, the absolute trading close time, and the report-open time.
2. The applicant signs in and submits. The product stores a pending application and does not open trading.
3. The reviewer reads the English card and confirms region blocks.
4. The reviewer approves. The wallet signs creation. Protocol parameters are copied (BR-001).
5. The lobby shows the market by name. Traders may buy. Risk LPs may quote.

### Alternative Flows

- **4a.** Current time is at or after trading close. Creation fails. The reviewer rejects or the applicant submits a new application with a later close.
- **4b.** The reviewer rejects. The application never becomes a market.
- **4c.** The reviewer marks the application duplicate. Same result as reject.
- **2a.** English does not identify the outcome. The reviewer must not approve.

### Exception Flows

- **2b.** The duplicate key matches a pending or open row. Submit conflicts. No second application is stored.
- **5a.** The created market’s platform identity is not the official protocol. The lobby does not show it as live.

### Postconditions

On success, one open prediction market exists for that event key, the density equals the prior, and both trading and the risk auction are open. On reject, conflict, or failed creation, no new tradable market exists.

### Business Rules

BR-001, BR-016, BR-017, BR-018

### Related Requirements

PRD-FR-004, PRD-FR-005, PRD-FR-006, PRD-FR-007

### Acceptance Criteria

PAC-FR-004, PAC-FR-005, PAC-FR-006, PAC-FR-007

---

## UC-002: Buy an outcome set

**Primary Actor:** Trader
**Supporting Actors:** Wallet
**Goal:** Hold shares on an outcome set at the current probability price.
**Priority:** Must Have

### Preconditions

The market is trading open (BR-003). The trader has confirmed available USDC covering contract cost and any fill-time fee (BR-022). The trader has signed in. A trading session may already be authorized (PRD-FR-003).

### Trigger

The trader confirms a buy on the market ticket.

### Main Success Scenario

1. The ticket shows the market name, the live density, coverage, cost, hit payoff, and miss payoff.
2. The trader chooses a set and a share size.
3. The product charges contract cost to trading revenue and accrues the fill-time fee on the fee ledger (BR-010).
4. The density is rewritten. Mass remains 1. The next buy of the same set is dearer (BR-005, BR-006).
5. The trader holds shares. Face is 1 USDC per ordinary share before the recovery rate.

### Alternative Flows

- **3a.** No session is authorized. The main wallet signs this buy. The fill still follows the same pricing rules.
- **1a.** Coverage is low. The ticket warns. The buy is still accepted if the trader can pay (BR-004).

### Exception Flows

- **3b.** Available USDC is insufficient. The buy is rejected. No shares are created.
- **3c.** Current time is at or after trading close. The buy is rejected (BR-003).
- **3d.** The trader requests a sell. The sell is rejected. The position is unchanged (BR-002).
- **3e.** The deposit mint is not Circle USDC. The deposit is rejected, so there is no balance to spend (BR-022).

### Postconditions

On success, shares exist, trading revenue increased by the contract cost, the fee ledger increased by the fill-time fee, and the density matches the fill. On rejection, shares and ledgers are unchanged.

### Business Rules

BR-002, BR-003, BR-004, BR-005, BR-006, BR-010, BR-022, BR-023

### Related Requirements

PRD-FR-002, PRD-FR-003, PRD-FR-008, PRD-FR-009, PRD-FR-010, PRD-FR-011, PRD-FR-012, PRD-FR-013, PRD-FR-014, PRD-FR-028

### Acceptance Criteria

PAC-FR-008, PAC-FR-009, PAC-FR-010, PAC-FR-011, PAC-FR-012, PAC-FR-013, PAC-FR-014, PAC-FR-028

---

## UC-003: Lock risk capital

**Primary Actor:** Risk LP
**Supporting Actors:** Wallet
**Goal:** Underwrite one prediction market up to a locked collateral amount.
**Priority:** Must Have

### Preconditions

The risk auction for that market is open (BR-001, BR-003). The LP holds Circle USDC. The quote is at least the listing minimum. The market has fewer than 64 quotes.

### Trigger

The LP submits a quote on the auction ticket.

### Main Success Scenario

1. The LP opens the auction by market name and enters capacity, premium, and collateral.
2. The main wallet locks collateral at least equal to capacity.
3. The quote joins the one pool. Rank does not block it (BR-020).
4. At settlement, if liability exceeds trading revenue, the quote may be drawn up to locked collateral and no further (BR-021).

### Alternative Flows

- **4a.** Liability does not exceed trading revenue. Nothing is drawn. Unused collateral unlocks. Surplus reward follows rank (BR-011).
- **4b.** The market is void. Collateral unlocks and is not drawn.

### Exception Flows

- **2a.** Collateral is below capacity. The unbacked size does not count as drawable capital.
- **1a.** The quote is below the minimum, or it is the 65th quote. It is rejected.
- **1b.** Risk lock or trading close has passed. The quote is rejected. Existing locks stay.
- **2b.** The LP attempts to point the same locked unit at a second market. The second market does not gain that capital.

### Postconditions

Drawable risk capital for this market includes only filled, locked quotes. The LP’s maximum loss on a draw is the locked amount. No other market’s payable capital increased.

### Business Rules

BR-003, BR-011, BR-020, BR-021, BR-022

### Related Requirements

PRD-FR-015, PRD-NFR-006

### Acceptance Criteria

PAC-FR-015, PAC-NFR-006

---

## UC-004: Finalize the realized outcome

**Primary Actor:** Committee member
**Supporting Actors:** Authorized reporter, Platform operator, Wallet
**Goal:** Lock one realized outcome, or void when that is the permitted path.
**Priority:** Must Have

### Preconditions

The market exists. Report-open time is at or after trading close. Committee bond is greater than zero. The density is already frozen if trading close has passed.

### Trigger

The report window opens, or the report deadline passes with no agreed result.

### Main Success Scenario

1. Inside the report window, the committee member or authorized reporter submits the family value and may attach an evidence hash.
2. The hash is stored and is not parsed as the outcome. The density does not change.
3. Nobody challenges before the challenge window ends.
4. The proposal finalizes. The bond is not slashed.
5. Settlement may then write the recovery rate (UC-005). No payout happens before finalization.

### Alternative Flows

- **3a.** A challenge posts a bond and opens a vote. The side that reaches the threshold finalizes. The bond is not slashed for a timely result.
- **1a.** Before trading close, the market is halted and the committee voids. Buyers will be refunded cost paid. This is not a YES settlement for a Bernoulli market.

### Exception Flows

- **1b.** A feed updates and nobody submits. The outcome is not written.
- **1c.** The payload says a line won, rather than the family value. The submission is rejected.
- **1d.** Submission is before report open, or the committee tries to void at or after trading close. The action is rejected.
- **3b.** The deadline passes, or the vote reaches neither threshold. The market waits. It does not auto-extend and does not auto-fail.
- **3c.** The platform writes the outcome. The committee bond is slashed. Ordinary settlement follows.
- **3d.** The platform voids. The bond is not slashed. Refund follows UC-005. No recovery rate is written.

### Postconditions

The market has a final outcome, is void, or is awaiting the platform. It does not have two outcomes. The density is the trading-close density.

### Business Rules

BR-013, BR-014, BR-015

### Related Requirements

PRD-FR-016, PRD-FR-017

### Acceptance Criteria

PAC-FR-016, PAC-FR-017

---

## UC-005: Claim a payout or a refund

**Primary Actor:** Trader
**Supporting Actors:** Risk LP, Platform settlement
**Goal:** Receive the USDC the rules owe, or the cost paid if the market did not settle.
**Priority:** Must Have

### Preconditions

The trader holds a receipted position, or paid a cost that a void would refund. The fill record is the product’s record, not the browser’s local storage.

### Trigger

The trader opens the portfolio settlement ticket.

### Main Success Scenario

1. The outcome is final.
2. The product writes liability, payable capital, and one recovery rate (BR-007, BR-008).
3. Claims issued before that write are rejected.
4. The trader claims. A hit pays `floor(rate × face)` USDC. A miss pays 0.
5. Another winner on the same market receives the same rate (BR-009).

### Alternative Flows

- **1a.** The market is void or an explicit failed resolution. No rate is written. The trader claims a refund equal to cost paid. Risk collateral unlocks and is not drawn (BR-014).
- **4a.** Payable capital is below liability. Both winners receive the same rate below 1. Surplus is zero.

### Exception Flows

- **4b.** The trader tries to claim from a browser whose local storage was cleared. The claim still uses the fill record (PRD-FR-027).
- **2a.** Settlement uses theoretical maximum liability instead of the realized atom. That result is incorrect and fails acceptance.

### Postconditions

Winner payouts sum to at most payable capital. A refund path has no recovery rate. Fees already accrued are unchanged by the refund.

### Business Rules

BR-007, BR-008, BR-009, BR-014, BR-023

### Related Requirements

PRD-FR-018, PRD-FR-019, PRD-FR-020, PRD-FR-027

### Acceptance Criteria

PAC-FR-018, PAC-FR-019, PAC-FR-020, PAC-FR-027

---

## UC-006: Claim fees, allocate surplus, and fund the adjustment pool

**Primary Actor:** Platform operator
**Supporting Actors:** Risk LP
**Goal:** Move fees, surplus, cover, and sponsor funds without mixing the ledgers.
**Priority:** Must Have

### Preconditions

A market has accrued fees, or a recovery rate has been written, or the platform holds USDC it intends to sponsor.

### Trigger

The platform claims fees, settlement finishes with a rate of 1 and positive surplus, or the platform deposits to the adjustment pool.

### Main Success Scenario

1. The platform claims the fee ledger at any time, including after a void. Only the platform can do this (BR-010).
2. If the rate is 1 and surplus is positive, 20% goes to the cover pool first (BR-011).
3. The remainder becomes platform surplus when no risk capital participated. Otherwise 70% of the remainder is offered down rank, each quote at most its premium, and 30% is platform surplus.
4. An explicit deposit is the only way to increase the adjustment pool (BR-012).

### Alternative Flows

- **2a.** The rate is below 1, or liability exceeds trading revenue. Surplus, the cover slice, and the quoted-premium credit from this market are zero. Fill-time fees remain claimable. No other ledger is drawn to pay the quoted premium.
- **3a.** A Risk LP’s cumulative result is negative. Cover pays that cumulative shortfall only when the platform signs, and only up to uncovered loss.

### Exception Flows

- **1a.** A trader or reviewer claims the fee ledger. The claim is rejected.
- **4a.** Fees or platform surplus are swept into the adjustment pool automatically. That sweep is forbidden.

### Postconditions

Fees, platform surplus, cover, and the adjustment pool remain distinct. Payable capital does not contain fees.

### Business Rules

BR-010, BR-011, BR-012

### Related Requirements

PRD-FR-021, PRD-FR-022, PRD-FR-023

### Acceptance Criteria

PAC-FR-021, PAC-FR-022, PAC-FR-023

---

## UC-007: Comment on a live market

**Primary Actor:** Trader
**Supporting Actors:** Any connected wallet
**Goal:** Post a public note that cannot change the bargain.
**Priority:** Must Have

### Preconditions

The prediction market is indexed. The author connects a wallet. The author is not region-blocked for that market.

### Trigger

The author submits a comment on the market page.

### Main Success Scenario

1. The author opens the live market, not the application form.
2. The author posts text. The post is attributed to the wallet public key.
3. The thread shows a flat list.
4. Face, fees, density, and the recovery rate are unchanged.

### Alternative Flows

- **1a.** The browser locale shows a translated listing card. The comment is still stored as written. It is not copied into the settlement description (BR-016, BR-019).

### Exception Flows

- **1b.** The market is unknown or not indexed. The product returns not found.
- **1c.** The visitor is region-blocked. The comment is refused (UC-008).
- **2a.** The application form is asked to collect a comment. It has no comment field.

### Postconditions

The comment is readable on that market. No ledger moved.

### Business Rules

BR-018, BR-019

### Related Requirements

PRD-FR-026

### Acceptance Criteria

PAC-FR-026

---

## UC-008: Refuse a region-blocked visitor

**Primary Actor:** Visitor
**Supporting Actors:** Reviewer
**Goal:** Keep a blocked region from trading, quoting, or commenting, without changing settlement.
**Priority:** Must Have

### Preconditions

The listing has a non-empty region block, confirmed or extended at review. The visitor’s client IP maps to a blocked country or subdivision.

### Trigger

The visitor requests the lobby, the market, a quote, a buy, the auction, or comments.

### Main Success Scenario

1. The product classifies the IP.
2. The tradable market is hidden or forbidden.
3. Quote, buy, and comment are refused.
4. Settlement math for positions that already exist is unchanged. Language selection is unchanged (BR-016, BR-018).

### Alternative Flows

- **1a.** The IP is outside the list. UC-002 and UC-003 remain available.
- **1b.** The block list is empty. Nobody is blocked by this rule.

### Exception Flows

- **1c.** The product cannot classify the IP. By default the visitor is allowed. If fail-closed is on and the block list is not empty, the visitor is refused. Settlement is unchanged either way (BR-018).

### Postconditions

A blocked visitor does not obtain a new position or a new quote. The recovery-rate rule is the same as for everyone else.

### Business Rules

BR-016, BR-018

### Related Requirements

PRD-FR-025

### Acceptance Criteria

PAC-FR-025
