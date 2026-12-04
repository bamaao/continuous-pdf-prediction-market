# Trading Software Requirements Specification

**Document ID:** SUB-SRS-TRD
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
| 1.0.0 | 2026-12-03 | Requirements Engineer | Initial SRS for the Trading bounded context. Pricing and close behavior are cited from the business rules and are not given a second formula. |
| 1.0.1 | 2026-12-03 | Requirements Engineer | Closed B-G4-002. FR-004 and FR-013 no longer cite BR-005. Closed the Trading part of B-G4-001. The keeper checkpoint is the commit of a delegated book. A settlement-chain checkpoint remains the negative fill criterion. |
| 1.0.2 | 2026-12-03 | Requirements Engineer | Closed B-G4-003, B-G4-004, and B-G4-005 in this SRS. FR-015 and IF-006 follow SUB-ARCH-TRD 1.0.4 and IX-025. The keeper acceptance lines are AC-TRD-020 and AC-TRD-021. PAC-CPM-001 1.0.2 does not execute them. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Requirements Lead | Approved | 2026-12-04 |
| Technical Reviewer | Requirements Reviewer | Complete | 2026-12-04 |
| Approver | Requirements Lead | Approved | 2026-12-04 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| SUB-ARCH-TRD | Trading Architecture Specification | 1.0.4 |
| SYS-INT-CPM-001 | System Interaction Specification | 1.0.4 |
| SYS-REQ-CPM-001 | System Requirements Specification | 1.0.3 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |
| PAC-CPM-001 | Product Acceptance Criteria | 1.0.2 |
| G2-CPM-001 | Gate G2 — System Architecture Baseline Review | 1.8.0 |

The glossary is SUB-ARCH-TRD §5.1. This SRS uses those terms and does not define aggregates, a storage layout, or a layering.

---

# 1. Introduction

## 1.1 Purpose

Specify the software behavior of Trading: the trading session, the locked family, buys, the frozen density, and the receipt.

## 1.2 Scope

In scope: session limits, family, density, buys, rejected sells, trading close for buys, soft solvency, receipt durability, and the keeper checkpoint of a delegated book. That checkpoint records the book on the settlement chain and does not define a fill.

Out of scope: the query credential, the recovery rate, ranking quotes, listing prose, and the fill journal as a stored projection. Market Read Model stores the journal. This context owns the receipt. New quotes after close are Risk Capital's duty.

## 1.3 Definitions

Authoritative glossary: SUB-ARCH-TRD §5.1.

| Term | Authoritative definition |
|---|---|
| Market book | SUB-ARCH-TRD §5.1 |
| Trading session | SUB-ARCH-TRD §5.1 |
| Receipt | SUB-ARCH-TRD §5.1 |
| Outcome set | SUB-ARCH-TRD §5.1 |
| Rejected sell | SUB-ARCH-TRD §5.1 |

Prediction market, prior, fill, face, trading close, and soft solvency keep the product definitions. Coverage is not a term this context acts on.

## 1.4 References

SYS-FR-003, SYS-FR-007, SYS-FR-008, SYS-FR-009, SYS-FR-010, SYS-FR-011, SYS-FR-012, SYS-FR-013, SYS-FR-028. Supporting SYS-FR-005 and SYS-FR-014. SYS-NFR-001, SYS-NFR-003, SYS-NFR-005, SYS-NFR-006, SYS-NFR-007, SYS-NFR-010. SYS-IF-003, SYS-IF-007, SYS-OP-001. BR-002, BR-003, BR-004, BR-005, BR-006, BR-023.

# 2. Software Overview

## 2.1 Product Perspective

Trading sells probability on one market book. The receipt defines the fill. A settlement-chain checkpoint does not.

## 2.2 Software Functions

Open and revoke a trading session. Lock the family. Initialize the density from the prior and rewrite it on buys. Reject sells. Stop buys at trading close. Accept a payable buy even when theoretical maximum liability exceeds locked capital. Keep a receipted fill across one trading-node crash. Accept a keeper checkpoint of a delegated book.

## 2.3 User Classes

The person, signing with a wallet or with a trading session. The reviewer, whose wallet signs creation. The keeper may submit the close and the keeper checkpoint, and is not part of the pricing decision.

## 2.4 Operating Environment

Buys that must meet the fill budget run on the fast trading path. Creation, session changes, close, and the keeper checkpoint are settlement-chain actions and are not required to meet that budget. The person's network outside the path is outside the measurement.

## 2.5 Constraints

No monthly availability percentage (SYS-NFR-004). No accessibility conformance level (SYS-NFR-011). BR-002, BR-003, BR-004, BR-005, BR-006, and BR-023 are cited and not copied (SYS-NFR-008). This context does not compute the recovery rate.

## 2.6 Assumptions

Market Catalog supplies the reviewed family, prior, domain, grid request, close time, and report-open time. Custody debits the cost and the fee. The debit does not set the price.

# 3. Functional Requirements

## 3.1 Functional Requirement Inventory

| ID | Name | Source | Priority |
|---|---|---|---|
| TRD-SRS-FR-001 | Trading session | SYS-FR-003, SYS-NFR-005 | Must |
| TRD-SRS-FR-002 | Create the trading state | SYS-FR-005 | Must |
| TRD-SRS-FR-003 | Lock the family | SYS-FR-007 | Must |
| TRD-SRS-FR-004 | Density | SYS-FR-008 | Must |
| TRD-SRS-FR-005 | Buy and face | SYS-FR-009 | Must |
| TRD-SRS-FR-006 | Next buy is at least as dear | SYS-FR-010 | Must |
| TRD-SRS-FR-007 | Rejected sell | SYS-FR-011 | Must |
| TRD-SRS-FR-008 | Trading close | SYS-FR-012 | Must |
| TRD-SRS-FR-009 | Soft solvency | SYS-FR-013 | Must |
| TRD-SRS-FR-010 | Receipt | SYS-FR-028 | Must |
| TRD-SRS-FR-011 | Public fill | SYS-NFR-010 | Must |
| TRD-SRS-FR-012 | One density per market | SYS-NFR-006 | Must |
| TRD-SRS-FR-013 | Explicit outcome set | SYS-NFR-007 | Must |
| TRD-SRS-FR-014 | Coverage is not admission | SYS-FR-014 | Must |
| TRD-SRS-FR-015 | Keeper checkpoint | SYS-IF-007, SYS-OP-001 | Must |

## 3.2 Detailed Functional Requirements

### TRD-SRS-FR-001: Trading session

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-003, SYS-NFR-005
**Related Business Rule:** N/A — the bound is SYS-FR-003.
**Verification Method:** Test

**Requirement Statement:**

Trading MUST let the wallet open a trading session limited by remaining budget, allowed instructions, and term. The session MUST be usable for buys only. The wallet MUST be able to revoke it. Revocation MUST NOT depend on disconnecting the query credential. Loss through the session MUST be capped by the authorized size and term.

**Description:**

The session is not the query credential. Disconnect of that credential is invisible here.

**Preconditions:**

A funded vault.

**Input:**

A wallet signature to open, renew, or revoke, naming budget, allowed instructions, and term.

**Processing Requirements:**

1. Open or renew the session within those limits.
2. Debit remaining budget on a session buy.
3. Reject a session action that is not a buy.
4. After revoke, reject further session buys.

**Output:**

A live session, a revoked session, or a refused buy.

**Postconditions:**

The session cannot withdraw, create a market, lock risk, or report.

**Failure Conditions:**

A session buy beyond the remaining budget, outside the allowed instructions, or after revoke fails and moves nothing.

**Acceptance Criteria:**

- [ ] AC-TRD-001: A session buy within budget fills, and a buy beyond budget fails. PAC-FR-003.
- [ ] AC-TRD-002: The session cannot withdraw, create, lock risk, or report. PAC-NFR-005.
- [ ] AC-TRD-003: Disconnect of the query credential does not revoke the session. PAC-FR-003.

**Related Interfaces:**

TRD-SRS-IF-001.

**Related Components:**

SUB-ARCH-TRD §4.

### TRD-SRS-FR-002: Create the trading state

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-005
**Related Business Rule:** BR-001
**Verification Method:** Test

**Requirement Statement:**

When the reviewer wallet signs creation of an approved market, Trading MUST create the trading state for that market. If the close time has already passed, creation MUST fail and no trading state MUST appear.

**Description:**

Supporting duty. Market Catalog owns the review decision. Risk Capital opens the one pool together with this creation.

**Preconditions:**

An approved application whose close time is still in the future. The signer is the reviewer wallet.

**Input:**

Family, prior, domain, requested grid, close time, and report-open time from the approved application. Protocol values are not taken from the applicant.

**Processing Requirements:**

1. Create the trading state with the reviewed family and prior.
2. Refuse creation when close time has passed.
3. Do not create a trading state for a rejected or duplicate application.

**Output:**

A market that can be traded, or no trading state.

**Postconditions:**

Trading and the risk auction open together, or neither has a live market from this attempt.

**Failure Conditions:**

A passed close time fails creation.

**Acceptance Criteria:**

- [ ] AC-TRD-004: Reviewer-signed creation before close opens trading. PAC-FR-005.
- [ ] AC-TRD-005: Creation at or after close leaves no trading state. PAC-FR-005.

**Related Interfaces:**

TRD-SRS-IF-002.

**Related Components:**

SUB-ARCH-TRD §4.

### TRD-SRS-FR-003: Lock the family

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-007
**Related Business Rule:** N/A — immutability is SYS-FR-007.
**Verification Method:** Test

**Requirement Statement:**

Trading MUST support Skellam, Gaussian, lognormal, Dirichlet, and Bernoulli. The family chosen on the application MUST be immutable after the market opens. Trading MUST NOT retarget a market by changing family.

**Description:**

Market Catalog does not store a second family. Unknown families never open.

**Preconditions:**

Creation under TRD-SRS-FR-002 has opened the market.

**Input:**

The reviewed family. A later request to change it.

**Processing Requirements:**

1. Keep the family for buys and for the settlement inputs this context exposes.
2. Reject a family change.

**Output:**

The same family, or a rejected change.

**Postconditions:**

The family is unchanged.

**Failure Conditions:**

An unknown family never opens.

**Acceptance Criteria:**

- [ ] AC-TRD-006: Each of the five families can open, and a later family change fails. PAC-FR-007.

**Related Interfaces:**

TRD-SRS-IF-002.

**Related Components:**

SUB-ARCH-TRD §4.

### TRD-SRS-FR-004: Density

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-008
**Related Business Rule:** N/A — density initialization is SYS-FR-008. No commercial rule applies.
**Verification Method:** Test

**Requirement Statement:**

Trading MUST initialize the density from the reviewed prior and MUST rewrite it when a buy fills. It MUST NOT rewrite the density from an oracle or from a sell.

**Description:**

The price path is the fill path.

**Preconditions:**

The market is open for trading, except for the initialization at creation.

**Input:**

The prior at creation. An accepted buy later.

**Processing Requirements:**

1. Write the prior at creation.
2. Update the density on each accepted buy.
3. Leave the density unchanged when a buy is rejected.

**Output:**

A density equal to the prior plus accepted buys.

**Postconditions:**

A rejected buy is not in the density.

**Failure Conditions:**

An oracle update or a sell that changes the density is a defect.

**Acceptance Criteria:**

- [ ] AC-TRD-007: Creation writes the prior, and a rejected buy leaves it unchanged. PAC-FR-008.

**Related Interfaces:**

TRD-SRS-IF-003.

**Related Components:**

SUB-ARCH-TRD §4.

### TRD-SRS-FR-005: Buy and face

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-009
**Related Business Rule:** BR-005
**Verification Method:** Test

**Requirement Statement:**

While trading is open, Trading MUST sell an outcome set for a cost in USDC. Face MUST be 1 USDC per ordinary hitting share before the recovery rate. Share count and face MUST be equal for that ordinary share. The buyer MUST receive a position that can be claimed after settlement.

**Description:**

Custody moves the USDC. Trading sets the cost. Inventory is not reduced by a sell.

**Preconditions:**

Trading is open. The buyer can pay cost and fee.

**Input:**

The outcome set and the payer, signed by the wallet or the trading session.

**Processing Requirements:**

1. Price the set from the current density.
2. Request the debit of cost and fee.
3. Record the position with face equal to the ordinary share count.
4. Rewrite the density only if the buy is accepted.

**Output:**

A position and a receipt, or a rejection with no position.

**Postconditions:**

The position exists. Face is 1 per ordinary hitting share before the recovery rate.

**Failure Conditions:**

Insufficient available USDC, or a closed market, rejects the buy and posts no position.

**Acceptance Criteria:**

- [ ] AC-TRD-008: An accepted buy records a position whose ordinary face equals the share count. PAC-FR-009.

**Related Interfaces:**

TRD-SRS-IF-003.

**Related Components:**

SUB-ARCH-TRD §4.

### TRD-SRS-FR-006: Next buy is at least as dear

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-010
**Related Business Rule:** BR-006
**Verification Method:** Test

**Requirement Statement:**

After a buy of an outcome set, Trading MUST price the next buy of that set at least as high, using the density rewrite. It MUST NOT leave the price unchanged by ignoring the fill.

**Description:**

A preview shown elsewhere is not this price. This context recomputes on the buy.

**Preconditions:**

Two buys of the same set, both otherwise acceptable, with no other density change between them.

**Input:**

The second buy.

**Processing Requirements:**

1. Price it from the density that includes the first fill.

**Output:**

A second cost at least as high, if the second buy is accepted.

**Postconditions:**

If both are accepted, the density includes both fills.

**Failure Conditions:**

If the second buy is rejected, the first fill still stands.

**Acceptance Criteria:**

- [ ] AC-TRD-009: The second accepted buy of the same set costs at least as much. PAC-FR-010.

**Related Interfaces:**

TRD-SRS-IF-003.

**Related Components:**

SUB-ARCH-TRD §4.

### TRD-SRS-FR-007: Rejected sell

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-011
**Related Business Rule:** BR-002
**Verification Method:** Test

**Requirement Statement:**

Trading MUST NOT sell an existing position at the live price. A sell request MUST NOT change density, inventory, or USDC balances. Inventory stays until settlement claim, refund, or void.

**Description:**

The sell itself is the failure. It must not be partially applied.

**Preconditions:**

The trader holds a position.

**Input:**

A sell request.

**Processing Requirements:**

1. Reject the request.
2. Change nothing.

**Output:**

An error and the previous state.

**Postconditions:**

Position, density, and USDC balances are unchanged.

**Failure Conditions:**

A partial sell is the defect.

**Acceptance Criteria:**

- [ ] AC-TRD-010: A sell leaves the position and the density unchanged. PAC-FR-011.

**Related Interfaces:**

TRD-SRS-IF-004.

**Related Components:**

SUB-ARCH-TRD §4.

### TRD-SRS-FR-008: Trading close

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-012
**Related Business Rule:** BR-003
**Verification Method:** Test

**Requirement Statement:**

At the trading close time locked on the application, Trading MUST stop buys and MUST freeze the density. A buy at or after that time MUST fail. A late transaction MUST NOT extend the close time.

**Description:**

Risk Capital rejects new quotes. That duty is not restated as a trading action. The keeper may submit the close. The rule still holds if a buy arrives after the time before that submission.

**Preconditions:**

The market was opened with an absolute close time.

**Input:**

A buy at or after close, or a close submission.

**Processing Requirements:**

1. Reject the buy.
2. Leave the density at the close density.
3. Do not move the close time.

**Output:**

No new fill.

**Postconditions:**

Existing positions remain. Density is frozen.

**Failure Conditions:**

A buy accepted at or after close is the defect.

**Acceptance Criteria:**

- [ ] AC-TRD-011: A buy at or after close fails and the density stays frozen. PAC-FR-012.

**Related Interfaces:**

TRD-SRS-IF-003.

**Related Components:**

SUB-ARCH-TRD §4.

### TRD-SRS-FR-009: Soft solvency

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-013
**Related Business Rule:** BR-004
**Verification Method:** Test

**Requirement Statement:**

Trading MUST NOT reject a payable buy because theoretical maximum liability exceeds locked capital.

**Description:**

Coverage is not an admission test. Settlement uses realized liability in Resolution and Custody.

**Preconditions:**

The buy is otherwise valid and payable.

**Input:**

A payable buy, including one where displayed coverage is below the theoretical maximum.

**Processing Requirements:**

1. Accept the buy under the ordinary buy rules.
2. Do not consult theoretical maximum liability as a rejection reason.

**Output:**

A fill.

**Postconditions:**

The position exists.

**Failure Conditions:**

An unpaid buy is still rejected. That rejection is not a solvency rejection.

**Acceptance Criteria:**

- [ ] AC-TRD-012: A payable buy is not rejected for theoretical maximum liability. PAC-FR-013.

**Related Interfaces:**

TRD-SRS-IF-003.

**Related Components:**

SUB-ARCH-TRD §4.

### TRD-SRS-FR-010: Receipt

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-028
**Related Business Rule:** BR-023
**Verification Method:** Test

**Requirement Statement:**

Once a fill is receipted, Trading MUST NOT drop it because one trading node crashes. A settlement-chain checkpoint MUST NOT be the criterion that the fill exists. A buy that was never receipted MUST NOT be a position.

**Description:**

Replaying the fill journal restores the density. The journal is Market Read Model's record and does not outrank a missing receipt. The receipt remains the definition of the fill.

**Preconditions:**

A buy has a receipt from the fast trading path, or it does not.

**Input:**

The receipt, or the absence of one, after a trading node stops.

**Processing Requirements:**

1. Treat the receipt as the fill.
2. Allow replay of receipted fills to restore the density.
3. Create no position and no debit for a buy that has no receipt.

**Output:**

The receipted positions and density, after replay.

**Postconditions:**

The trader's shares and the density match the receipted fills.

**Failure Conditions:**

Loss of an unreceipted request creates no position. Dropping a receipted fill because a settlement-chain checkpoint has not landed is a defect.

**Acceptance Criteria:**

- [ ] AC-TRD-013: A receipted fill survives one trading-node crash without waiting for a settlement-chain checkpoint. PAC-FR-028.
- [ ] AC-TRD-014: An unreceipted buy is not a position. PAC-FR-028.

**Related Interfaces:**

TRD-SRS-IF-005.

**Related Components:**

SUB-ARCH-TRD §4.

### TRD-SRS-FR-011: Public fill

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-NFR-010
**Related Business Rule:** N/A — publicity is SYS-NFR-010.
**Verification Method:** Test

**Requirement Statement:**

A receipted fill MUST be publicly observable. Trading MUST NOT keep a private fill ledger that can contradict the public receipt.

**Description:**

Market Read Model may lag. It must not be a different private history. This context must not create that private history either.

**Preconditions:**

A receipted fill.

**Input:**

The receipt.

**Processing Requirements:**

1. Make the fill observable on the public trading path.
2. Do not store a contradicting private result.

**Output:**

The public fill.

**Postconditions:**

A third party can observe the fill from the public path or its public projection.

**Failure Conditions:**

A fill that exists only in an operator-private store is a defect.

**Acceptance Criteria:**

- [ ] AC-TRD-015: A receipted fill is publicly observable. PAC-NFR-010.

**Related Interfaces:**

TRD-SRS-IF-005.

**Related Components:**

SUB-ARCH-TRD §8.

### TRD-SRS-FR-012: One density per market

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-NFR-006
**Related Business Rule:** N/A — isolation of density is the trading part of SYS-NFR-006.
**Verification Method:** Test

**Requirement Statement:**

Trading MUST keep a separate density for each prediction market. A buy on one market MUST NOT rewrite another market's density.

**Description:**

Collateral isolation is Risk Capital and Custody. This context isolates the book.

**Preconditions:**

Two markets are open.

**Input:**

A buy on one of them.

**Processing Requirements:**

1. Rewrite only that market's density.

**Output:**

The other density is unchanged.

**Postconditions:**

Each market's book stands alone.

**Failure Conditions:**

A buy that changes both densities is a defect.

**Acceptance Criteria:**

- [ ] AC-TRD-016: Two open markets keep separate densities. PAC-NFR-006.

**Related Interfaces:**

TRD-SRS-IF-003.

**Related Components:**

SUB-ARCH-TRD §4.

### TRD-SRS-FR-013: Explicit outcome set

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-NFR-007
**Related Business Rule:** N/A — the outcome set on the position is SYS-NFR-007. BR-016 is the canonical English identity and belongs to Market Catalog. BR-005 is face and belongs to TRD-SRS-FR-005.
**Verification Method:** Test

**Requirement Statement:**

The position Trading records MUST name the outcome set that was bought. It MUST NOT be an unlabeled balance.

**Description:**

Market Catalog owns the canonical English identity of the market. This context owns the set on the position. Display of both is Market Read Model.

**Preconditions:**

An accepted buy.

**Input:**

The outcome set.

**Processing Requirements:**

1. Record that set on the position.

**Output:**

A position that identifies the set.

**Postconditions:**

A later read can show the set.

**Failure Conditions:**

A position with no outcome set is a defect.

**Acceptance Criteria:**

- [ ] AC-TRD-017: The recorded position names the outcome set. PAC-NFR-007.

**Related Interfaces:**

TRD-SRS-IF-003.

**Related Components:**

SUB-ARCH-TRD §5.1 Outcome set.

### TRD-SRS-FR-014: Coverage is not admission

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-014
**Related Business Rule:** BR-004
**Verification Method:** Test

**Requirement Statement:**

Trading MUST ignore coverage when accepting or rejecting a buy. It MUST NOT use coverage as the recovery rate.

**Description:**

Supporting enforcement of the display-only rule. Market Read Model shows coverage. If coverage cannot be computed, the buy path still follows TRD-SRS-FR-009.

**Preconditions:**

A buy is submitted while a coverage figure is or is not available.

**Input:**

The buy. Coverage is not an input.

**Processing Requirements:**

1. Decide the buy without coverage.

**Output:**

The ordinary accept or reject.

**Postconditions:**

No balance changes because coverage was displayed.

**Failure Conditions:**

Rejecting a payable buy because coverage is low is a defect.

**Acceptance Criteria:**

- [ ] AC-TRD-018: The buy decision does not read coverage. PAC-FR-014.

**Related Interfaces:**

TRD-SRS-IF-003.

**Related Components:**

SUB-ARCH-TRD §2.3.

### TRD-SRS-FR-015: Keeper checkpoint

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-IF-007, SYS-OP-001
**Related Business Rule:** N/A — the commit is not a commercial rule. The receipt rule remains BR-023 on TRD-SRS-FR-010.
**Verification Method:** Test

**Requirement Statement:**

Trading MUST accept a keeper checkpoint of a delegated book from the keeper interface. The checkpoint MUST record that delegated book on the settlement chain. It MUST NOT create a position, MUST NOT be the criterion that a fill exists, and MUST NOT move USDC. A trading session MUST NOT submit it. The operations screen MUST NOT submit it.

**Description:**

The caller is the CLI keeper named CMP-CLI. That component is not this bounded context. The instruction it submits is the keeper-checkpoint instruction in SUB-ARCH-TRD §7.1. IX-025 is that interaction. TRD-SRS-FR-010 uses the same commit as a negative criterion: a fill does not wait for a settlement-chain checkpoint. This requirement is the duty to accept the command. Close remains TRD-SRS-FR-008. Alert is not this context.

**Preconditions:**

The book is delegated to the fast path. The signer is the keeper.

**Input:**

The delegated market and the keeper signature.

**Processing Requirements:**

1. Accept the commit only for a delegated book.
2. Leave every existing receipt as the definition of its fill.
3. Refuse a trading-session signature.
4. Refuse a request that arrives as an operations-screen action.

**Output:**

The commit is recorded on the settlement chain. Positions, the close time, and the trading state are unchanged. No USDC moves.

**Postconditions:**

A receipted fill still exists if its receipt existed before the commit. An unreceipted buy is still not a position. The book is not closed by this command.

**Failure Conditions:**

A commit of a book that is not delegated fails and records nothing. A commit that creates a position or moves USDC is a defect. A trading session or the operations screen submitting the commit is a defect.

**Acceptance Criteria:**

- [ ] AC-TRD-020: A keeper signature commits a delegated book and records it on the settlement chain. A book that is not delegated records nothing. A trading session is refused. The operations screen cannot submit the commit.
- [ ] AC-TRD-021: That commit creates no position, removes no receipted fill, and moves no USDC.

PAC-CPM-001 1.0.2 has no scenario whose procedure submits this commit. §12 records that gap. PAC-FR-028 remains the evidence for TRD-SRS-FR-010 only. PAC-FR-029 remains the evidence for the operations figures and the withdraw prohibition. Neither is the evidence that this commit happened.

**Related Interfaces:**

TRD-SRS-IF-006.

**Related Components:**

SUB-ARCH-TRD §5.1, §7.1, and §8. IX-025. The keeper is not part of the aggregate. The caller is CMP-CLI.

## 3.3 Business Workflows

BP-002 is the session, the buy, the rejected sell, the close, and soft solvency. Creation is the supporting step of BP-001. Replay after a crash is SYS-FR-028, not a separate product workflow.

## 3.4 State Management

Trading must distinguish not live, trading open, and trading closed with density frozen. The session must distinguish absent, live, and revoked. Trading closed is not the report window. A query credential's absence is not a session state.

## 3.5 Exception Handling

A buy either receipts or it does not. A sell is a full reject. The same accepted buy must not be applied twice. See §8.

# 4. External Interface Requirements

## 4.1 User Interfaces

The client submits buys and session changes under SYS-IF-006. This SRS does not define layout. The outcome set on the ticket must be the set this context recorded.

## 4.2 Software Interfaces

### TRD-SRS-IF-001: Session

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-003
**Verification Method:** Test

**Requirement Statement:**

The wallet MUST be able to open, renew, and revoke a trading session. The session signature MUST be accepted for buys only.

**Input:** Budget, allowed instructions, term, and the wallet signature.

**Output:** A live, renewed, or revoked session.

**Failure Conditions:** TRD-SRS-FR-001.

**Acceptance Criteria:**

- [ ] AC-TRD-001.
- [ ] AC-TRD-002.

### TRD-SRS-IF-002: Create

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-005, SYS-FR-007
**Verification Method:** Test

**Requirement Statement:**

The reviewer wallet MUST be able to create the trading state from the approved parameters. The family MUST be one of the five supported families.

**Input:** The approved parameter set and the reviewer signature.

**Output:** A trading state, or a refusal.

**Failure Conditions:** TRD-SRS-FR-002 and TRD-SRS-FR-003.

**Acceptance Criteria:**

- [ ] AC-TRD-004.
- [ ] AC-TRD-006.

### TRD-SRS-IF-003: Buy

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-009
**Verification Method:** Test

**Requirement Statement:**

A wallet or a live trading session MUST be able to buy an outcome set while trading is open.

**Input:** The outcome set and a permitted signature.

**Output:** A position and a receipt, or a refusal with no position.

**Failure Conditions:** TRD-SRS-FR-005 and TRD-SRS-FR-008.

**Acceptance Criteria:**

- [ ] AC-TRD-008.

### TRD-SRS-IF-004: Sell

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-011
**Verification Method:** Test

**Requirement Statement:**

A sell request MUST be rejected and MUST change nothing.

**Input:** A sell of an existing position.

**Output:** An error. Prior state unchanged.

**Failure Conditions:** The sell is the failure. TRD-SRS-FR-007.

**Acceptance Criteria:**

- [ ] AC-TRD-010.

### TRD-SRS-IF-005: Receipt

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-IF-003, SYS-FR-028
**Verification Method:** Test

**Requirement Statement:**

The fast trading path MUST return a receipt for an accepted buy. No receipt means no fill. The receipt MUST NOT be defined as a settlement-chain checkpoint.

**Input:** A signed buy on the delegated book.

**Output:** A receipt, or no fill.

**Failure Conditions:** TRD-SRS-FR-010.

**Acceptance Criteria:**

- [ ] AC-TRD-013.

### TRD-SRS-IF-006: Keeper checkpoint

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-IF-007, SYS-OP-001
**Verification Method:** Test

**Requirement Statement:**

The keeper interface MUST be able to submit the commit of a delegated book. The operations screen MUST NOT be able to submit it. A trading session MUST NOT be able to submit it.

**Input:** The delegated market and the keeper signature.

**Output:** The settlement-chain commit, or a refusal. No new position.

**Failure Conditions:** TRD-SRS-FR-015.

**Acceptance Criteria:**

- [ ] AC-TRD-020.
- [ ] AC-TRD-021.

## 4.3 Communication Interfaces

Creation parameters come from Market Catalog without application-status words. The debit to Custody is the cost and the fee. The close time and the market id are readable by Risk Capital. The market id, outcome domain, and report window are readable by Resolution. Density is not sent on those reads.

## 4.4 Protocol Requirements

The fast path is SYS-IF-003. A forwarder may carry the signed buy and holds no key. It does not own the fill. Settlement-chain creation and session changes follow SYS-IF-002 and are outside the fill budget.

# 5. Data Requirements

## 5.1 Input Data

Session limits, reviewed family and prior, grid request, close time, outcome set, payer.

## 5.2 Output Data

Session state, density, position including the outcome set and face, receipt, or a rejection.

## 5.3 Data Validation

Family is one of the five. A buy is inside the open window and, for a session, inside budget and term. A sell is always invalid. A receipt is present or the buy is not a fill.

## 5.4 Data Integrity

One family for the life of the market. A rejected buy or sell does not change density. One market's density is not another's. One accepted buy is one fill.

## 5.5 Data Retention

The book remains after close so settlement can read the domain and the window. The session ends at revoke or at the end of its term. Receipts remain the definition of fills.

# 6. Non-Functional Requirements

## 6.1 Performance

### TRD-SRS-NFR-001: Fill budget

**Category:** Performance
**Priority:** Must
**Source:** SYS-NFR-001
**Verification Method:** Performance Test

**Requirement Statement:**

The fast trading path MUST complete a receipted fill in under 10 milliseconds, excluding the person's network outside that path.

**Measurement Method:**

Measure from the entry of the signed buy on the product's fast path to the receipt. Exclude the person's network beyond the path boundary the product defines. The forwarder is inside the path.

**Workload Conditions:**

The product's stated trading workload. One receipted fill.

**Acceptance Threshold:**

Below 10 milliseconds. A measurement that includes the person's external network is not evidence. PAC-NFR-001.

**Verification Environment:**

The fast-path measurement environment named by PAC-NFR-001.

### TRD-SRS-NFR-002: Outcome grid

**Category:** Performance
**Priority:** Must
**Source:** SYS-NFR-003
**Verification Method:** Test

**Requirement Statement:**

A one-dimensional grid MUST default to 256 nodes. Trading MUST accept 512 and 1024. A requested size below 32 MUST be warned or rejected. A floor of 8 MUST NOT be the default.

**Measurement Method:**

Create markets with an omitted size, with 512, with 1024, with a size below 32, and confirm that 8 is not the default.

**Workload Conditions:**

Market creation.

**Acceptance Threshold:**

Omitted size is 256. 512 and 1024 are accepted. Below 32 is warned or rejected. The open market does not default to 8. PAC-NFR-003.

**Verification Environment:**

The product acceptance environment for PAC-NFR-003.

Market Catalog carries the requested size. This requirement is the acceptance rule.

## 6.2 Availability

N/A — §2.5. Durability of a receipted fill is TRD-SRS-FR-010, not a monthly percentage.

## 6.3 Reliability

A buy either receipts or it does not. One trading-node crash does not drop a receipt. There is no product-specified automatic retry count for a dropped settlement-chain transaction. The client may resubmit the same signed transaction. A dropped transaction does not by itself change the book.

## 6.4 Security

Chain signatures authorize creation, session changes, and buys. A session signature cannot withdraw, create, lock risk, or report. A forwarder holds no key. TRD-SRS-FR-001.

## 6.5 Privacy

Fills are public under TRD-SRS-FR-011. No private fill ledger is required or allowed.

## 6.6 Scalability

TRD-SRS-FR-012. No further numeric market-count target is allocated.

## 6.7 Maintainability

A change to face, to the sell rule, or to soft solvency is a change to BR-005, BR-002, or BR-004. This SRS must not grow a second formula.

## 6.8 Observability

The receipt is the observable fill. Operator heartbeat is not this context.

# 7. Business Rules

| Rule | How this SRS uses it |
|---|---|
| BR-001 | TRD-SRS-FR-002 cites the joint open. |
| BR-002 | TRD-SRS-FR-007 cites the closed sell. |
| BR-003 | TRD-SRS-FR-008 cites the close. |
| BR-004 | TRD-SRS-FR-009 cites soft solvency. |
| BR-005 | TRD-SRS-FR-005 cites face. TRD-SRS-FR-004 and TRD-SRS-FR-013 cite no business rule. |
| BR-006 | TRD-SRS-FR-006 cites the next price. |
| BR-023 | TRD-SRS-FR-010 cites the receipt. |

# 8. Error and Exception Requirements

| Condition | Required behavior | Requirement |
|---|---|---|
| Session buy beyond budget or after revoke | Fail, move nothing | TRD-SRS-FR-001 |
| Close time already passed at creation | No trading state | TRD-SRS-FR-002 |
| Family change | Fail, family unchanged | TRD-SRS-FR-003 |
| Rejected buy | Density unchanged | TRD-SRS-FR-004 |
| Sell | Full reject | TRD-SRS-FR-007 |
| Buy at or after close | Fail, close time unchanged | TRD-SRS-FR-008 |
| Unpaid buy | Reject; not a solvency rejection | TRD-SRS-FR-009 |
| No receipt | No position | TRD-SRS-FR-010 |
| The same buy presented again | Do not apply a second fill | §5.4 |
| Keeper checkpoint of a book that is not delegated | Fail, record nothing | TRD-SRS-FR-015 |
| Session or operations screen submits the keeper checkpoint | Refuse | TRD-SRS-FR-015 |

# 9. Operational Requirements

The keeper may submit the close on time. The close rule does not depend on that submission having already landed. The keeper may submit the keeper checkpoint, which is IX-025 under TRD-SRS-FR-015. A settlement-chain checkpoint in the fill rule is that same commit used only as a negative criterion: it does not define a fill. Neither the close nor the keeper checkpoint is an operation of a trading-session signature. Alert is not this context.

# 10. Acceptance Criteria

PAC-FR-003, PAC-FR-005, PAC-FR-007, PAC-FR-008, PAC-FR-009, PAC-FR-010, PAC-FR-011, PAC-FR-012, PAC-FR-013, PAC-FR-014, PAC-FR-028, PAC-FR-029, PAC-NFR-001, PAC-NFR-003, PAC-NFR-005, PAC-NFR-006, PAC-NFR-007, and PAC-NFR-010.

TRD-SRS-FR-015 and TRD-SRS-IF-006 are not in that list. Their expected results are AC-TRD-020 and AC-TRD-021. §12 records that PAC-CPM-001 1.0.2 does not run them.

# 11. Requirement Traceability

| SRS ID | System source | Architecture | Acceptance |
|---|---|---|---|
| TRD-SRS-FR-001 | SYS-FR-003, SYS-NFR-005 | SUB-ARCH-TRD §5.1 | PAC-FR-003, PAC-NFR-005 |
| TRD-SRS-FR-002 | SYS-FR-005 | SUB-ARCH-TRD §5.8 | PAC-FR-005 |
| TRD-SRS-FR-003 | SYS-FR-007 | SUB-ARCH-TRD §5.3 | PAC-FR-007 |
| TRD-SRS-FR-004 | SYS-FR-008 | SUB-ARCH-TRD §5.3 | PAC-FR-008 |
| TRD-SRS-FR-005 | SYS-FR-009 | SUB-ARCH-TRD §5.1 | PAC-FR-009 |
| TRD-SRS-FR-006 | SYS-FR-010 | SUB-ARCH-TRD §5.5 | PAC-FR-010 |
| TRD-SRS-FR-007 | SYS-FR-011 | SUB-ARCH-TRD §5.1 | PAC-FR-011 |
| TRD-SRS-FR-008 | SYS-FR-012 | SUB-ARCH-TRD §5.3 | PAC-FR-012 |
| TRD-SRS-FR-009 | SYS-FR-013 | SUB-ARCH-TRD §5.3 | PAC-FR-013 |
| TRD-SRS-FR-010 | SYS-FR-028 | SUB-ARCH-TRD §5.1 | PAC-FR-028 |
| TRD-SRS-FR-011 | SYS-NFR-010 | SUB-ARCH-TRD §8 | PAC-NFR-010 |
| TRD-SRS-FR-012 | SYS-NFR-006 | SUB-ARCH-TRD §6.1 | PAC-NFR-006 |
| TRD-SRS-FR-013 | SYS-NFR-007 | SUB-ARCH-TRD §5.1 | PAC-NFR-007 |
| TRD-SRS-FR-014 | SYS-FR-014 | SUB-ARCH-TRD §2.3 | PAC-FR-014 |
| TRD-SRS-IF-001 | SYS-FR-003 | SUB-ARCH-TRD §7.1 | PAC-FR-003 |
| TRD-SRS-IF-002 | SYS-FR-005, SYS-FR-007 | SUB-ARCH-TRD §7.1 | PAC-FR-005, PAC-FR-007 |
| TRD-SRS-IF-003 | SYS-FR-009 | SUB-ARCH-TRD §7.1 | PAC-FR-009 |
| TRD-SRS-IF-004 | SYS-FR-011 | SUB-ARCH-TRD §7.1 | PAC-FR-011 |
| TRD-SRS-IF-005 | SYS-IF-003, SYS-FR-028 | SUB-ARCH-TRD §7.2 | PAC-NFR-001, PAC-FR-028 |
| TRD-SRS-NFR-001 | SYS-NFR-001 | SUB-ARCH-TRD §9.1 | PAC-NFR-001 |
| TRD-SRS-NFR-002 | SYS-NFR-003 | SUB-ARCH-TRD §5.7 | PAC-NFR-003 |
| TRD-SRS-FR-015 | SYS-IF-007, SYS-OP-001 | SUB-ARCH-TRD §5.1, §7.1, §8. IX-025 | No scenario in PAC-CPM-001 1.0.2. §12 |
| TRD-SRS-IF-006 | SYS-IF-007, SYS-OP-001 | SUB-ARCH-TRD §7.1. IX-025 | No scenario in PAC-CPM-001 1.0.2. §12 |

# 12. Open Issues

The fill journal's storage is not an open issue of this SRS. SUB-SRS-READ owns the journal duty. This context still owns the receipt.

OI-TRD-001. PAC-CPM-001 1.0.2 has no scenario whose procedure submits the keeper checkpoint, refuses a book that is not delegated, refuses a trading session, and keeps that command off the operations screen. AC-TRD-020 and AC-TRD-021 state those expected results. They do not cite PAC-FR-028 or PAC-FR-029 as the evidence that the commit happened. Adding the scenario would change the product baseline. This SRS does not make that change.
