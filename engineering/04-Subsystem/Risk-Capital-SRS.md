# Risk Capital Software Requirements Specification

**Document ID:** SUB-SRS-RSK
**Version:** 1.0.0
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
| 1.0.0 | 2026-12-03 | Requirements Engineer | Initial SRS for the Risk Capital bounded context. Commercial caps and reward order are cited from BR-CPM-001 and are not restated. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Requirements Lead | Approved | 2026-12-04 |
| Technical Reviewer | Requirements Reviewer | Complete | 2026-12-04 |
| Approver | Requirements Lead | Approved | 2026-12-04 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| SUB-ARCH-RSK | Risk Capital Architecture Specification | 1.0.3 |
| SYS-REQ-CPM-001 | System Requirements Specification | 1.0.3 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |
| PAC-CPM-001 | Product Acceptance Criteria | 1.0.2 |
| G2-CPM-001 | Gate G2 — System Architecture Baseline Review | 1.8.0 |

The glossary is SUB-ARCH-RSK §5.1. Loss is capped by locked collateral under BR-021. This SRS names that rule and does not copy it.

---

# 1. Introduction

## 1.1 Purpose

Specify the software behavior of Risk Capital: one risk pool per prediction market, admission of valid quotes, and the lock at trading close.

## 1.2 Scope

In scope: opening the pool with trading, accepting or rejecting quotes, ranking admitted quotes for later reward, and refusing a new quote at or after trading close.

Out of scope: holding the USDC (Custody), pricing buys (Trading), writing the recovery rate (Resolution), and displaying coverage (Market Read Model). This SRS does not define account layout.

## 1.3 Definitions

Authoritative glossary: SUB-ARCH-RSK §5.1.

| Term | Authoritative definition |
|---|---|
| Risk pool | SUB-ARCH-RSK §5.1 |
| Quote | SUB-ARCH-RSK §5.1 |
| Rank | SUB-ARCH-RSK §5.1 |
| Locked collateral | SUB-ARCH-RSK §5.1 |

Trading close is the product term. This context does not keep a second close time. It reads the close time Trading already locked.

## 1.4 References

SYS-FR-015. Supporting SYS-FR-005, SYS-FR-012, and SYS-FR-014. SYS-NFR-002 and SYS-NFR-006. BR-020, BR-021, BR-001, BR-003. PAC-FR-015, PAC-NFR-006, PAC-FR-012, PAC-NFR-002.

# 2. Software Overview

## 2.1 Product Perspective

Risk Capital is the underwriting pool for one prediction market. It is not an attachment tower and not a second trading book.

## 2.2 Software Functions

Open one pool when the market opens. Admit every valid quote. Rank only for reward. Reject the 65th quote and any quote at or after close. Keep one market's locked collateral from funding another market.

## 2.3 User Classes

The Risk LP, signing with a wallet. The reviewer does not quote. A trading session cannot lock risk.

## 2.4 Operating Environment

Quote, open, and later reward reads are settlement-chain actions. They are outside the 10 millisecond fill budget.

## 2.5 Constraints

No monthly availability percentage (SYS-NFR-004). No accessibility conformance level (SYS-NFR-011). BR-020 and BR-021 are cited, not copied (SYS-NFR-008). Rank is not an admission test.

## 2.6 Assumptions

Custody will lock the USDC amount this context requests for the same market. If that lock fails, the quote does not join.

# 3. Functional Requirements

## 3.1 Functional Requirement Inventory

| ID | Name | Source | Priority |
|---|---|---|---|
| RSK-SRS-FR-001 | Open one pool with trading | SYS-FR-005 | Must |
| RSK-SRS-FR-002 | Admit a valid quote | SYS-FR-015 | Must |
| RSK-SRS-FR-003 | Rank is not admission | SYS-FR-015 | Must |
| RSK-SRS-FR-004 | Sixty-four quote cap | SYS-FR-015, SYS-NFR-006 | Must |
| RSK-SRS-FR-005 | Collateral stays on one market | SYS-FR-015, SYS-NFR-006 | Must |
| RSK-SRS-FR-006 | No quote at or after close | SYS-FR-012 | Must |
| RSK-SRS-FR-007 | Coverage inputs are not admission | SYS-FR-014 | Must |

## 3.2 Detailed Functional Requirements

### RSK-SRS-FR-001: Open one pool with trading

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-005
**Related Business Rule:** BR-001
**Verification Method:** Test

**Requirement Statement:**

When a reviewed prediction market is created, Risk Capital MUST open that market's one risk pool together with trading. It MUST NOT open a second pool for the same market.

**Description:**

Supporting duty. Market Catalog owns the review decision. This context opens the pool.

**Preconditions:**

The reviewer is creating the market. Current time is before trading close.

**Input:**

The market identity and the trading close time locked on that market.

**Processing Requirements:**

1. Open one risk pool for that market.
2. Do not open the pool if creation of the market fails.
3. Do not store a close time different from the one on the market.

**Output:**

An open risk auction for that market, or no pool.

**Postconditions:**

The auction is open only when the market is open for trading.

**Failure Conditions:**

A create that fails because close time has passed leaves no pool.

**Acceptance Criteria:**

- [ ] AC-RSK-001: Approval that creates a market also opens one risk auction. PAC-FR-005.
- [ ] AC-RSK-002: A failed create leaves no risk pool. PAC-FR-005.

**Related Interfaces:**

RSK-SRS-IF-001.

**Related Components:**

SUB-ARCH-RSK §4.

### RSK-SRS-FR-002: Admit a valid quote

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-015
**Related Business Rule:** BR-020, BR-021
**Verification Method:** Test

**Requirement Statement:**

While the risk auction is open, Risk Capital MUST accept a quote that names one market, a size, and a unit premium, and MUST lock collateral for that market only, under BR-021.

**Description:**

Every valid quote joins. The premium is the quote's unit premium. The commercial meaning of that premium at settlement is BR-011, owned by Custody, and is not restated here.

**Preconditions:**

The auction is open and trading close has not passed. The Risk LP can lock the collateral.

**Input:**

Market id, size, unit premium, and the Risk LP's signature.

**Processing Requirements:**

1. Admit the quote into that market's pool.
2. Request a lock of the collateral for that market only.
3. If the lock fails, the quote does not join.

**Output:**

A joined quote, or a rejection with no lock.

**Postconditions:**

Joined collateral is locked on that market until settlement draws it under the custody rules or releases it.

**Failure Conditions:**

A quote after close is RSK-SRS-FR-006. A quote beyond the cap is RSK-SRS-FR-004. A failed lock joins nothing.

**Acceptance Criteria:**

- [ ] AC-RSK-003: A valid quote joins the one pool and locks collateral on that market. PAC-FR-015.

**Related Interfaces:**

RSK-SRS-IF-002.

**Related Components:**

SUB-ARCH-RSK §4.

### RSK-SRS-FR-003: Rank is not admission

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-015
**Related Business Rule:** BR-020
**Verification Method:** Test

**Requirement Statement:**

Risk Capital MUST order admitted quotes for later reward by cheaper unit premium, then earlier time. That order MUST NOT decide whether a quote joins.

**Description:**

Rank is a reward order. It is not an admission test and not a payout rate.

**Preconditions:**

Two or more quotes have joined the same pool.

**Input:**

The admitted quotes' unit premiums and times.

**Processing Requirements:**

1. Keep every admitted quote in the pool.
2. Order them for reward as BR-020 states, without copying the rule's other sentences.

**Output:**

A reward order over the admitted set.

**Postconditions:**

A more expensive quote that was valid is still in the pool.

**Failure Conditions:**

Rejecting a valid quote because a cheaper one exists is a defect.

**Acceptance Criteria:**

- [ ] AC-RSK-004: A dearer valid quote still joins. PAC-FR-015.

**Related Interfaces:**

RSK-SRS-IF-002.

**Related Components:**

SUB-ARCH-RSK §5.1 Rank.

### RSK-SRS-FR-004: Sixty-four quote cap

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-015, SYS-NFR-006
**Related Business Rule:** BR-020
**Verification Method:** Test

**Requirement Statement:**

One prediction market MUST accept at most 64 quotes. The 65th quote MUST be rejected and MUST lock nothing.

**Description:**

The cap is per market. Another market's pool has its own cap.

**Preconditions:**

The pool already holds 64 quotes.

**Input:**

A further quote for that market.

**Processing Requirements:**

1. Reject the quote.
2. Do not request a lock.

**Output:**

No new quote.

**Postconditions:**

The pool still holds 64 quotes. The other market's pool is unchanged.

**Failure Conditions:**

Accepting a 65th quote is the defect.

**Acceptance Criteria:**

- [ ] AC-RSK-005: The 65th quote fails and locks nothing. PAC-NFR-006.

**Related Interfaces:**

RSK-SRS-IF-002.

**Related Components:**

SUB-ARCH-RSK §4.

### RSK-SRS-FR-005: Collateral stays on one market

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-015, SYS-NFR-006
**Related Business Rule:** BR-021
**Verification Method:** Test

**Requirement Statement:**

Locked collateral of one market MUST NOT increase drawable capital of another market.

**Description:**

Isolation is the underwriting rule. Custody holds the balances. This context must not request a lock or a draw against a different market's collateral.

**Preconditions:**

Two markets each have locked quotes.

**Input:**

A settlement draw or a release for one market.

**Processing Requirements:**

1. Name only that market's locked collateral.
2. Do not apply the other market's collateral to this market.

**Output:**

A draw or release confined to one market.

**Postconditions:**

The other market's pool is unchanged.

**Failure Conditions:**

A request that would pull the other market's collateral is a defect.

**Acceptance Criteria:**

- [ ] AC-RSK-006: Two markets do not share drawable capital. PAC-NFR-006.

**Related Interfaces:**

The custody lock for the named market.

**Related Components:**

SUB-ARCH-RSK §7.4.

### RSK-SRS-FR-006: No quote at or after close

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-012
**Related Business Rule:** BR-003
**Verification Method:** Test

**Requirement Statement:**

At or after the trading close time, Risk Capital MUST reject a new quote. The risk auction MUST NOT remain open. Existing locked quotes MUST remain.

**Description:**

Trading owns stopping buys and freezing density. This context owns stopping new quotes. The close time is the one on the trading market. A late transaction does not extend it.

**Preconditions:**

The market was opened with an absolute close time, and that time has been reached.

**Input:**

A new quote.

**Processing Requirements:**

1. Reject the quote.
2. Leave existing locked quotes in place.
3. Do not change the close time.

**Output:**

No new quote.

**Postconditions:**

No new risk capital is accepted.

**Failure Conditions:**

A quote accepted at or after close is the defect.

**Acceptance Criteria:**

- [ ] AC-RSK-007: A quote at or after close fails. Existing quotes remain. PAC-FR-012.

**Related Interfaces:**

RSK-SRS-IF-002. The close time is read from Trading, IX-020.

**Related Components:**

SUB-ARCH-RSK §4.

### RSK-SRS-FR-007: Coverage inputs are not admission

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-014
**Related Business Rule:** BR-004
**Verification Method:** Test

**Requirement Statement:**

Risk Capital MUST supply the locked-capital facts a coverage display needs. It MUST NOT accept or reject a buy, and it MUST NOT treat coverage as the recovery rate.

**Description:**

Supporting duty. Market Read Model displays coverage. Trading decides the buy.

**Preconditions:**

The pool has locked quotes, or it has none.

**Input:**

A request for the locked-capital facts of one market.

**Processing Requirements:**

1. Provide those facts for display.
2. Do not offer a buy decision.

**Output:**

Locked-capital facts, or an explicit inability to provide them.

**Postconditions:**

No buy is accepted or rejected by this context.

**Failure Conditions:**

Using coverage to refuse a quote or a buy is a defect in this context.

**Acceptance Criteria:**

- [ ] AC-RSK-008: Coverage display inputs are readable, and this context has no buy admission. PAC-FR-014.

**Related Interfaces:**

The read path that displays coverage. This context does not own that screen.

**Related Components:**

SUB-ARCH-RSK §4.

## 3.3 Business Workflows

BP-003 until the lock at trading close. Opening the pool is the supporting step of BP-001. Settlement draw of collateral is a Custody action later. It is not a second pool.

## 3.4 State Management

The software must distinguish a closed auction, an open auction, and an auction locked at trading close. Locked is not a second market.

## 3.5 Exception Handling

A rejected quote locks nothing. See §8.

# 4. External Interface Requirements

## 4.1 User Interfaces

The Risk LP submits a quote from the client. Screen layout is SYS-IF-006. This context requires only that the quote carry market, size, and unit premium under the LP's signature.

## 4.2 Software Interfaces

### RSK-SRS-IF-001: Open the pool

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-005
**Verification Method:** Test

**Requirement Statement:**

Risk Capital MUST open the one pool as part of market creation and MUST take the close time from that market.

**Input:** Market id and the market's close time.

**Output:** An open pool, or no pool if creation fails.

**Failure Conditions:** RSK-SRS-FR-001.

**Acceptance Criteria:**

- [ ] AC-RSK-001.

### RSK-SRS-IF-002: Submit a quote

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-015
**Verification Method:** Test

**Requirement Statement:**

A Risk LP wallet MUST be able to submit one quote for one market. A trading session MUST NOT be able to lock risk by this interface.

**Input:** Size, unit premium, market id, wallet signature.

**Output:** Joined quote, or rejection with no lock.

**Failure Conditions:** RSK-SRS-FR-004 and RSK-SRS-FR-006.

**Acceptance Criteria:**

- [ ] AC-RSK-003.
- [ ] AC-RSK-009: A trading session cannot lock risk. PAC-NFR-005.

## 4.3 Communication Interfaces

The lock request to Custody names an amount and a market id. Density and listing text are not sent.

## 4.4 Protocol Requirements

Open, quote, and any later settlement-chain read of the pool are settlement-chain actions under SYS-IF-002. They are not required to meet the fill budget.

# 5. Data Requirements

## 5.1 Input Data

Market id, close time from the trading market, quote size, unit premium, Risk LP public key.

## 5.2 Output Data

Whether the quote joined, the reward order of admitted quotes, and the locked-capital facts for display.

## 5.3 Data Validation

A quote needs a market, a size, and a unit premium. The market must have an open auction. The quote count must be below 64. The time must be before close.

## 5.4 Data Integrity

One pool per market. A rejected quote does not leave a partial lock. One market's collateral is not recorded as another's.

## 5.5 Data Retention

The pool remains through settlement so the reward order can be read. It does not accept quotes after lock.

# 6. Non-Functional Requirements

## 6.1 Performance

### RSK-SRS-NFR-001: Outside the fill budget

**Category:** Performance
**Priority:** Must
**Source:** SYS-NFR-002
**Verification Method:** Test

**Requirement Statement:**

Opening a pool, submitting a quote, and reading the pool for settlement MUST run as settlement-chain actions and MUST NOT be required to complete within 10 milliseconds.

**Measurement Method:**

Confirm the action by settlement-chain confirmation. Do not apply the fill-budget clock.

**Workload Conditions:**

One quote on one market.

**Acceptance Threshold:**

The action is judged by confirmation, not by the 10 millisecond target. A test that fails a quote for exceeding 10 milliseconds is an invalid test of this requirement. PAC-NFR-002.

**Verification Environment:**

The settlement-chain acceptance environment.

## 6.2 Availability

N/A — §2.5.

## 6.3 Reliability

A rejected quote locks nothing. A failed lock joins nothing. There is no partial quote.

## 6.4 Security

The Risk LP's wallet signs the quote. A trading session cannot lock risk. RSK-SRS-IF-002.

## 6.5 Privacy

Quotes are not a private ledger. No additional privacy target is allocated.

## 6.6 Scalability

RSK-SRS-FR-004 and RSK-SRS-FR-005 are the allocated scalability limits: more than one market, at most 64 quotes on each, isolated collateral. No further capacity number is allocated.

## 6.7 Maintainability

A change to the recovery-rate formula must not be made in this SRS. Resolution cites BR-008.

## 6.8 Observability

Pool facts are visible through the read model. This context does not own the operations screen.

# 7. Business Rules

| Rule | How this SRS uses it |
|---|---|
| BR-001 | RSK-SRS-FR-001 cites the joint open. The rule text stays in BR-CPM-001. |
| BR-003 | RSK-SRS-FR-006 cites the close. |
| BR-020 | RSK-SRS-FR-002 and RSK-SRS-FR-003 cite admission and rank. |
| BR-021 | RSK-SRS-FR-002 and RSK-SRS-FR-005 cite the loss cap. The cap's formula is not copied. |

# 8. Error and Exception Requirements

| Condition | Required behavior | Requirement |
|---|---|---|
| Create fails | No pool | RSK-SRS-FR-001 |
| 65th quote | Reject, no lock | RSK-SRS-FR-004 |
| Quote at or after close | Reject, existing quotes remain | RSK-SRS-FR-006 |
| Lock fails | Quote does not join | RSK-SRS-FR-002 |
| Valid quote is dearer than another | Still join | RSK-SRS-FR-003 |
| Trading session locks risk | Refuse | RSK-SRS-IF-002 |

# 9. Operational Requirements

No keeper action is required to reject a late quote. The rule holds if the quote arrives after the close time even when the keeper has not yet submitted a separate close.

# 10. Acceptance Criteria

PAC-FR-005 for the joint open, PAC-FR-015 for admission and rank, PAC-FR-012 for the lock, PAC-NFR-006 for the cap and isolation, and PAC-NFR-002 for the latency class.

# 11. Requirement Traceability

| SRS ID | System source | Architecture | Acceptance |
|---|---|---|---|
| RSK-SRS-FR-001 | SYS-FR-005 | SUB-ARCH-RSK §2.1 | PAC-FR-005 |
| RSK-SRS-FR-002 | SYS-FR-015 | SUB-ARCH-RSK §5.1 | PAC-FR-015 |
| RSK-SRS-FR-003 | SYS-FR-015 | SUB-ARCH-RSK §5.1 | PAC-FR-015 |
| RSK-SRS-FR-004 | SYS-FR-015, SYS-NFR-006 | SUB-ARCH-RSK §5.3 | PAC-NFR-006 |
| RSK-SRS-FR-005 | SYS-FR-015, SYS-NFR-006 | SUB-ARCH-RSK §7.4 | PAC-NFR-006 |
| RSK-SRS-FR-006 | SYS-FR-012 | SUB-ARCH-RSK §5.6 | PAC-FR-012 |
| RSK-SRS-FR-007 | SYS-FR-014 | SUB-ARCH-RSK §2.3 | PAC-FR-014 |
| RSK-SRS-IF-001 | SYS-FR-005 | SUB-ARCH-RSK §7.1 | PAC-FR-005 |
| RSK-SRS-IF-002 | SYS-FR-015, SYS-NFR-005 | SUB-ARCH-RSK §8 | PAC-FR-015, PAC-NFR-005 |
| RSK-SRS-NFR-001 | SYS-NFR-002 | SUB-ARCH-RSK §10 | PAC-NFR-002 |

# 12. Open Issues

None. The recovery rate is not an open issue of this SRS.
