# Custody Software Requirements Specification

**Document ID:** SUB-SRS-CUS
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
| 1.0.0 | 2026-12-03 | Requirements Engineer | Initial SRS for the Custody bounded context. Surplus, fees, and the adjustment cap are cited from BR-CPM-001 and are not restated. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Requirements Lead | Approved | 2026-12-04 |
| Technical Reviewer | Requirements Reviewer | Complete | 2026-12-04 |
| Approver | Requirements Lead | Approved | 2026-12-04 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| SUB-ARCH-CUS | Custody Architecture Specification | 1.0.3 |
| SYS-REQ-CPM-001 | System Requirements Specification | 1.0.3 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |
| PAC-CPM-001 | Product Acceptance Criteria | 1.0.2 |
| G2-CPM-001 | Gate G2 — System Architecture Baseline Review | 1.8.0 |

The glossary is SUB-ARCH-CUS §5.1. This SRS does not publish a second statement of BR-010, BR-011, BR-012, or BR-022.

---

# 1. Introduction

## 1.1 Purpose

Specify the software behavior of Custody: USDC deposits and withdrawals, locks, fees, the published-rate payout, refunds, surplus, and the adjustment tap.

## 1.2 Scope

In scope: the person's vault and one market's value movements.

Out of scope: setting a buy price, ranking quotes, writing the recovery rate, and displaying balances. This SRS does not define an account layout or a token-program integration design.

## 1.3 Definitions

Authoritative glossary: SUB-ARCH-CUS §5.1.

| Term | Authoritative definition |
|---|---|
| User vault | SUB-ARCH-CUS §5.1 |
| Available | SUB-ARCH-CUS §5.1 |
| Market ledger | SUB-ARCH-CUS §5.1 |
| Fee ledger | SUB-ARCH-CUS §5.1 |
| Published rate | SUB-ARCH-CUS §5.1 |

Face, cost paid, recovery rate, and users first keep the product definitions.

## 1.4 References

SYS-FR-002, SYS-FR-021, SYS-FR-022, SYS-FR-023, SYS-FR-024. Supporting SYS-FR-009, SYS-FR-013, SYS-FR-015, SYS-FR-017, SYS-FR-018, SYS-FR-019, SYS-FR-020, SYS-FR-029. SYS-NFR-002, SYS-NFR-005, SYS-NFR-006. SYS-IF-004. BR-010, BR-011, BR-012, BR-022.

# 2. Software Overview

## 2.1 Product Perspective

Custody moves USDC. It does not set prices, does not rank risk, and does not compute a second recovery rate.

## 2.2 Software Functions

Deposit and withdraw available USDC. Lock and release collateral and bonds. Debit a buy's cost and fee. Pay winners at the published rate. Refund cost paid on void or explicit failure. Claim fees. Move surplus only as BR-011 states. Keep the adjustment tap inside BR-012.

## 2.3 User Classes

The person, for deposit and withdraw. The platform, for fee claim. Trading, Risk Capital, and Resolution, as requesters of locks and payouts. The operations screen is not a signer.

## 2.4 Operating Environment

Deposits, withdrawals, locks, and payouts are settlement-chain actions. They are outside the 10 millisecond fill budget. A buy's debit is requested by Trading and uses USDC.

## 2.5 Constraints

No monthly availability percentage (SYS-NFR-004). No accessibility conformance level (SYS-NFR-011). BR-010, BR-011, BR-012, and BR-022 are cited and not copied (SYS-NFR-008). SOL pays network fees only.

## 2.6 Assumptions

The published rate, when one exists, is the rate Resolution stored. The cost and fee of a buy are amounts Trading has already priced.

# 3. Functional Requirements

## 3.1 Functional Requirement Inventory

| ID | Name | Source | Priority |
|---|---|---|---|
| CUS-SRS-FR-001 | Deposit and withdraw | SYS-FR-002 | Must |
| CUS-SRS-FR-002 | Buy debit | SYS-FR-009 | Must |
| CUS-SRS-FR-003 | Quote collateral | SYS-FR-015 | Must |
| CUS-SRS-FR-004 | Bonds | SYS-FR-017 | Must |
| CUS-SRS-FR-005 | Pay only at the published rate | SYS-FR-018, SYS-FR-019 | Must |
| CUS-SRS-FR-006 | Refund cost paid | SYS-FR-020 | Must |
| CUS-SRS-FR-007 | Fees | SYS-FR-021 | Must |
| CUS-SRS-FR-008 | Surplus | SYS-FR-022 | Must |
| CUS-SRS-FR-009 | Adjustment tap | SYS-FR-023 | Must |
| CUS-SRS-FR-010 | USDC only | SYS-FR-024 | Must |
| CUS-SRS-FR-011 | Realized payout | SYS-FR-013 | Must |
| CUS-SRS-FR-012 | Isolation | SYS-NFR-006 | Must |
| CUS-SRS-FR-013 | Screen cannot withdraw | SYS-FR-029, SYS-NFR-005 | Must |

## 3.2 Detailed Functional Requirements

### CUS-SRS-FR-001: Deposit and withdraw

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-002
**Related Business Rule:** BR-022
**Verification Method:** Test

**Requirement Statement:**

Custody MUST accept a USDC deposit into the person's vault and a withdrawal of available USDC back to the person's token account. It MUST NOT withdraw an amount that is locked for a trade, a quote, or a bond.

**Description:**

The wallet signs the deposit or the withdrawal. Locked amounts stay locked.

**Preconditions:**

The person is identified by a wallet public key. The asset is USDC under CUS-SRS-FR-010.

**Input:**

An amount and the person's signature.

**Processing Requirements:**

1. Increase available by a successful deposit.
2. Decrease available by a withdrawal that does not exceed available.
3. Leave locked amounts unchanged.

**Output:**

The new available balance, or a refused withdrawal.

**Postconditions:**

Locked amounts stay locked.

**Failure Conditions:**

A withdrawal larger than available USDC fails and moves nothing.

**Acceptance Criteria:**

- [ ] AC-CUS-001: Deposit and withdraw change only available USDC. PAC-FR-002.
- [ ] AC-CUS-002: A withdrawal above available moves nothing. PAC-FR-002.

**Related Interfaces:**

CUS-SRS-IF-001.

**Related Components:**

SUB-ARCH-CUS §4.

### CUS-SRS-FR-002: Buy debit

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-009
**Related Business Rule:** BR-005, BR-010
**Verification Method:** Test

**Requirement Statement:**

When Trading accepts a buy, Custody MUST debit the cost into trading revenue and the fee into the fee ledger. Custody MUST NOT set the price.

**Description:**

Face and the cost are Trading's results. This context moves the amounts it is given.

**Preconditions:**

Trading has priced a payable buy. The buyer can pay from the vault or the trading session's remaining budget.

**Input:**

Cost and fee, as amounts, and the payer.

**Processing Requirements:**

1. Debit the payer for the cost and the fee.
2. Credit trading revenue with the cost.
3. Credit the fee ledger with the fee.
4. Do not recompute the price.

**Output:**

The debited amounts, or a refusal if available USDC is insufficient.

**Postconditions:**

The position is Trading's record. This context has moved USDC.

**Failure Conditions:**

Insufficient available USDC refuses the debit and posts no partial movement.

**Acceptance Criteria:**

- [ ] AC-CUS-003: A filled buy debits cost and fee and does not let Custody choose the price. PAC-FR-009.

**Related Interfaces:**

The debit Trading requests. IX-007.

**Related Components:**

SUB-ARCH-CUS §4.

### CUS-SRS-FR-003: Quote collateral

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-015
**Related Business Rule:** BR-021
**Verification Method:** Test

**Requirement Statement:**

Custody MUST lock the collateral Risk Capital requests for that market only, and MUST hold it until the settlement rules draw it or release it.

**Description:**

Supporting duty. Risk Capital decides the quote. The loss cap is BR-021 and is not copied.

**Preconditions:**

A quote has been admitted for one market.

**Input:**

An amount and a market id.

**Processing Requirements:**

1. Lock that amount against that market.
2. Do not make it available for another market.

**Output:**

A lock, or a refusal.

**Postconditions:**

The locked amount is not withdrawable.

**Failure Conditions:**

A lock that cannot be funded moves nothing and the quote does not count as funded.

**Acceptance Criteria:**

- [ ] AC-CUS-004: Quote collateral is locked on the named market. PAC-FR-015.

**Related Interfaces:**

The lock request from Risk Capital.

**Related Components:**

SUB-ARCH-CUS §4.

### CUS-SRS-FR-004: Bonds

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-017
**Related Business Rule:** BR-015
**Verification Method:** Test

**Requirement Statement:**

Custody MUST lock, slash, or release a resolution bond only as the resolution decision requires. It MUST NOT decide the dispute.

**Description:**

Supporting duty. A platform outcome requests a slash. A platform void for a missed report requests no slash. The remaining bond rule is BR-015.

**Preconditions:**

Resolution has published a decision that names the bond action.

**Input:**

The decision: slash or release, and the amount.

**Processing Requirements:**

1. Apply that bond action.
2. Do not invent a slash for a waiting case.

**Output:**

The bond movement, or no movement.

**Postconditions:**

Waiting alone does not slash.

**Failure Conditions:**

A bond action without a resolution decision moves nothing.

**Acceptance Criteria:**

- [ ] AC-CUS-005: Bond slash or release follows the resolution decision and does not occur for waiting alone. PAC-FR-017.

**Related Interfaces:**

The published decision from Resolution.

**Related Components:**

SUB-ARCH-CUS §4.

### CUS-SRS-FR-005: Pay only at the published rate

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-018, SYS-FR-019
**Related Business Rule:** BR-007, BR-009
**Verification Method:** Test

**Requirement Statement:**

Custody MUST refuse a winner payout before a published rate exists. After the rate exists, Custody MUST apply that single rate to every hitting share. It MUST NOT recompute a different rate and MUST NOT pay winners in arrival order.

**Description:**

The rate is Resolution's published rate. Face is the position face. This SRS does not restate the multiplication beyond "apply the published rate."

**Preconditions:**

A winner claims. Either the rate is absent, or SYS-FR-018 has written it.

**Input:**

The claim and the published rate, if one exists.

**Processing Requirements:**

1. If no rate exists, pay nothing.
2. If a rate exists, pay that claim at that rate.
3. Use the same rate for a second winner.
4. Do not pay twice for one claim.

**Output:**

A payout at the one rate, or a refusal.

**Postconditions:**

Both claims used one rate. A second claim of the same position pays nothing more.

**Failure Conditions:**

A claim before the rate pays nothing. A second rate is not computed here.

**Acceptance Criteria:**

- [ ] AC-CUS-006: No payout before the rate. PAC-FR-018.
- [ ] AC-CUS-007: Two winners are paid the same published rate. PAC-FR-019.

**Related Interfaces:**

CUS-SRS-IF-002.

**Related Components:**

SUB-ARCH-CUS §4.

### CUS-SRS-FR-006: Refund cost paid

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-020
**Related Business Rule:** BR-014
**Verification Method:** Test

**Requirement Statement:**

If Resolution records void or explicit failure, Custody MUST refund each trader the cost paid for the position. It MUST NOT use the recovery rate on that path.

**Description:**

Cost paid is the product term. A live mark is not the refund.

**Preconditions:**

The market is void or explicitly failed.

**Input:**

The refund decision and the cost paid.

**Processing Requirements:**

1. Credit the cost paid.
2. Do not apply a recovery rate.

**Output:**

The refund.

**Postconditions:**

No winner payout on this path uses a rate.

**Failure Conditions:**

A refund claim on a market that is neither void nor explicitly failed fails and moves nothing.

**Acceptance Criteria:**

- [ ] AC-CUS-008: Void and explicit failure refund cost paid and do not use a rate. PAC-FR-020.

**Related Interfaces:**

CUS-SRS-IF-002.

**Related Components:**

SUB-ARCH-CUS §4.

### CUS-SRS-FR-007: Fees

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-021
**Related Business Rule:** BR-010
**Verification Method:** Test

**Requirement Statement:**

The fee taken on a fill MUST be credited to the platform fee ledger. The platform MUST be able to claim fees at any time, including after a void. Fees MUST NOT fund the adjustment pool or the cover pool by themselves. A non-platform signer MUST NOT claim fees.

**Description:**

The fee rule is BR-010. This requirement states the custody behavior and does not copy the rule's other sentences.

**Preconditions:**

A fill charged a fee, or fees have accrued.

**Input:**

A platform claim.

**Processing Requirements:**

1. Decrease the fee ledger by the claim.
2. Leave the adjustment tap and the cover pool unchanged by that claim.

**Output:**

The claimed fees.

**Postconditions:**

Other pots are unchanged by the claim.

**Failure Conditions:**

A non-platform signer cannot claim fees.

**Acceptance Criteria:**

- [ ] AC-CUS-009: The platform can claim fees after a void, and the claim does not fill the tap or the cover pool. PAC-FR-021.

**Related Interfaces:**

CUS-SRS-IF-003.

**Related Components:**

SUB-ARCH-CUS §4.

### CUS-SRS-FR-008: Surplus

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-022
**Related Business Rule:** BR-011
**Verification Method:** Test

**Requirement Statement:**

Custody MUST distribute surplus only when the published recovery rate is 1 and trading revenue exceeds realized liability, and only by the split in BR-011. If the rate is below 1, surplus MUST be zero. The quoted premium MUST be a cap on the no-draw surplus pot, as BR-011 states. When liability exceeds trading revenue, that pot is zero and the premium credit is zero. No other ledger is drawn to pay a quoted premium.

**Description:**

Resolution publishes the rate. This requirement does not restate the split. The sentences above are the system requirement's own closure of the premium case. They cite BR-011 rather than introducing new ratios.

**Preconditions:**

Settlement figures exist, including the published rate.

**Input:**

The published rate and the fact of whether BR-011 says surplus exists.

**Processing Requirements:**

1. If the rate is below 1, record zero surplus and pay no surplus claim.
2. If the rate is 1, move surplus only as BR-011 states.
3. Do not create an auxiliary premium ledger.

**Output:**

The BR-011 movement, or zero.

**Postconditions:**

No other ledger is drawn to pay a quoted premium.

**Failure Conditions:**

A surplus claim when the rate is below 1 pays nothing.

**Acceptance Criteria:**

- [ ] AC-CUS-010: Surplus follows BR-011, including zero when the rate is below 1. PAC-FR-022.
- [ ] AC-CUS-011: When liability exceeds trading revenue, the premium credit is zero. PAC-NUM-001 through PAC-NUM-009.

**Related Interfaces:**

The settlement movement after the published rate.

**Related Components:**

SUB-ARCH-CUS §4.

### CUS-SRS-FR-009: Adjustment tap

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-023
**Related Business Rule:** BR-012
**Verification Method:** Test

**Requirement Statement:**

Custody MUST keep the platform adjustment tap inside the cap defined by BR-012. The tap MUST be attributable per market. Fees alone MUST NOT fill the pool.

**Description:**

The cap's definition stays in BR-012.

**Preconditions:**

A market ledger exists.

**Input:**

A funding or a use of the tap for one market.

**Processing Requirements:**

1. Attribute the tap to that market.
2. Stop at the BR-012 cap.
3. Do not fund the tap from the fee ledger alone.

**Output:**

A tap balance within the cap, or a refused excess.

**Postconditions:**

The pool balance does not exceed the cap.

**Failure Conditions:**

A tap above the cap fails.

**Acceptance Criteria:**

- [ ] AC-CUS-012: The tap stays inside BR-012 and is named per market. PAC-FR-023.

**Related Interfaces:**

The tap movement on the market ledger.

**Related Components:**

SUB-ARCH-CUS §4.

### CUS-SRS-FR-010: USDC only

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-024, SYS-IF-004
**Related Business Rule:** BR-022
**Verification Method:** Test

**Requirement Statement:**

Bookkeeping, collateral, fees, payout, and surplus MUST use Circle SPL USDC only. SOL MUST pay network fees only. Custody MUST NOT swap another coin into USDC and MUST NOT settle in another asset.

**Description:**

Value instructions name the Circle USDC mint configured for that cluster.

**Preconditions:**

Any value movement.

**Input:**

A mint and an amount.

**Processing Requirements:**

1. Accept the configured USDC mint.
2. Reject a different mint for deposit, collateral, and payout.

**Output:**

A USDC movement, or a rejection.

**Postconditions:**

No other asset is credited as proceeds.

**Failure Conditions:**

A non-USDC mint is rejected.

**Acceptance Criteria:**

- [ ] AC-CUS-013: Value movements use the configured USDC mint. PAC-FR-024.

**Related Interfaces:**

CUS-SRS-IF-001.

**Related Components:**

SUB-ARCH-CUS §4.

### CUS-SRS-FR-011: Realized payout

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-013
**Related Business Rule:** BR-004
**Verification Method:** Test

**Requirement Statement:**

Custody MUST apply payout to realized liability at the published rate. It MUST NOT reject or resize a buy because theoretical maximum liability exceeds locked capital.

**Description:**

Supporting duty at settlement. Trading decides admission of the buy.

**Preconditions:**

A published rate exists, or the path is a refund under CUS-SRS-FR-006.

**Input:**

The published decision.

**Processing Requirements:**

1. Pay or refund as that decision states.
2. Do not apply a theoretical-maximum test at payout.

**Output:**

The settlement movement.

**Postconditions:**

Payout matches the published decision.

**Failure Conditions:**

Resizing a payout because theoretical maximum liability was high is a defect.

**Acceptance Criteria:**

- [ ] AC-CUS-014: Settlement uses the published realized decision. PAC-FR-013.

**Related Interfaces:**

CUS-SRS-IF-002.

**Related Components:**

SUB-ARCH-CUS §4.

### CUS-SRS-FR-012: Isolation

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-NFR-006
**Related Business Rule:** BR-021
**Verification Method:** Test

**Requirement Statement:**

Collateral locked on one market MUST NOT increase drawable capital on another.

**Description:**

Supporting duty beside Risk Capital. A lock for market A is not available to market B.

**Preconditions:**

Two markets have locks.

**Input:**

A draw for one market.

**Processing Requirements:**

1. Draw only that market's locked collateral.

**Output:**

A draw confined to one market.

**Postconditions:**

The other market's balances are unchanged.

**Failure Conditions:**

A draw that pulls the other market's collateral is a defect.

**Acceptance Criteria:**

- [ ] AC-CUS-015: Two markets do not share drawable capital. PAC-NFR-006.

**Related Interfaces:**

The lock and draw for a named market.

**Related Components:**

SUB-ARCH-CUS §4.

### CUS-SRS-FR-013: Screen cannot withdraw

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-029, SYS-NFR-005
**Related Business Rule:** N/A — the boundary is SYS-NFR-005.
**Verification Method:** Test

**Requirement Statement:**

Custody MUST NOT provide a withdrawal that originates from the operations screen. Fee claim and vault withdraw MUST remain the authorities named in SYS-NFR-005: the person's wallet for withdraw of available funds, and the platform for fee claim.

**Description:**

The screen may display vault identity. Display is Market Read Model. This context refuses the withdraw.

**Preconditions:**

The operations screen is in use.

**Input:**

A withdraw request that is not the person's wallet signature on the withdrawal interface.

**Processing Requirements:**

1. Refuse it.
2. Move nothing.

**Output:**

No withdrawal.

**Postconditions:**

No USDC moves because the screen was used.

**Failure Conditions:**

A successful withdraw from the operations screen is the defect.

**Acceptance Criteria:**

- [ ] AC-CUS-016: The operations screen cannot withdraw the vault. PAC-FR-029 and PAC-NFR-005.

**Related Interfaces:**

CUS-SRS-IF-001. The screen is not a signer of it.

**Related Components:**

SUB-ARCH-CUS §8.

## 3.3 Business Workflows

BP-002 includes the buy debit. BP-005 is fees, surplus, and the adjustment tap. BP-004's money movements are the supporting duties in FR-004, FR-005, and FR-006.

## 3.4 State Management

Available and locked are distinct. A published rate is either absent or present. Absent refuses winner payout. Void and explicit failure are refund states, not rate states.

## 3.5 Exception Handling

A failed value instruction moves nothing. See §8.

# 4. External Interface Requirements

## 4.1 User Interfaces

Deposit and withdraw are wallet-signed actions in the client. The operations screen has no withdraw control. Layout is SYS-IF-006.

## 4.2 Software Interfaces

### CUS-SRS-IF-001: Deposit and withdraw

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-002
**Verification Method:** Test

**Requirement Statement:**

The person's wallet MUST be able to deposit and to withdraw available USDC. A trading session MUST NOT be able to withdraw.

**Input:** Amount and wallet signature.

**Output:** Updated available balance, or a refusal.

**Failure Conditions:** CUS-SRS-FR-001.

**Acceptance Criteria:**

- [ ] AC-CUS-001.
- [ ] AC-CUS-017: A trading session cannot withdraw. PAC-NFR-005.

### CUS-SRS-IF-002: Settlement movement

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-018, SYS-FR-020
**Verification Method:** Test

**Requirement Statement:**

Custody MUST accept a payout only with a published rate, and a refund only for void or explicit failure.

**Input:** The published decision.

**Output:** Payout, refund, or refusal.

**Failure Conditions:** CUS-SRS-FR-005 and CUS-SRS-FR-006.

**Acceptance Criteria:**

- [ ] AC-CUS-006.
- [ ] AC-CUS-008.

### CUS-SRS-IF-003: Fee claim

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-021
**Verification Method:** Test

**Requirement Statement:**

The platform MUST be able to claim the fee ledger. No other signer MUST be able to.

**Input:** Platform signature and amount.

**Output:** A fee-ledger decrease.

**Failure Conditions:** CUS-SRS-FR-007.

**Acceptance Criteria:**

- [ ] AC-CUS-009.

### CUS-SRS-IF-004: USDC mint

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-IF-004
**Verification Method:** Inspection

**Requirement Statement:**

Value instructions MUST name the Circle USDC mint configured for that cluster.

**Input:** The configured mint.

**Output:** A USDC movement, or a rejection of another mint.

**Failure Conditions:** CUS-SRS-FR-010.

**Acceptance Criteria:**

- [ ] AC-CUS-013.

## 4.3 Communication Interfaces

A buy debit arrives as cost and fee amounts. A quote lock arrives as an amount and a market id. Settlement arrives as the published decision. Density, rank, and listing text are not inputs.

## 4.4 Protocol Requirements

Custody actions that move value are settlement-chain actions under SYS-IF-002, except where Trading requests the debit as part of a receipted buy. The debit still moves USDC and still does not set the price. The latency class of settlement actions is CUS-SRS-NFR-001.

# 5. Data Requirements

## 5.1 Input Data

Amounts in USDC, market id, payer, published rate or refund decision, platform claim.

## 5.2 Output Data

Available balance, locks, fee ledger, surplus movement or zero, tap balance, payout or refund.

## 5.3 Data Validation

Withdrawal must not exceed available. Mint must be the configured USDC mint. Winner payout requires a published rate. Refund requires void or explicit failure. Fee claim requires the platform.

## 5.4 Data Integrity

A failed instruction moves nothing. A second claim pays nothing more. One market's lock is not another market's available balance. Fees do not by themselves fill the tap or the cover pool.

## 5.5 Data Retention

Balances persist until withdrawn or paid. A rebuild of a display projection does not rewrite these balances.

# 6. Non-Functional Requirements

## 6.1 Performance

### CUS-SRS-NFR-001: Outside the fill budget

**Category:** Performance
**Priority:** Must
**Source:** SYS-NFR-002
**Verification Method:** Test

**Requirement Statement:**

Deposits, withdrawals, settlement payouts, and fee claims MUST run on the settlement chain and MUST NOT be required to meet the 10 millisecond fill target.

**Measurement Method:**

Judge the action by settlement-chain confirmation.

**Workload Conditions:**

One deposit or one payout.

**Acceptance Threshold:**

A test that fails the action for exceeding 10 milliseconds is invalid for this requirement. PAC-NFR-002.

**Verification Environment:**

The settlement-chain acceptance environment.

The buy debit that Trading includes in a receipted fill is part of Trading's fill path for latency. It remains a USDC movement under this SRS and is not a second price.

## 6.2 Availability

N/A — §2.5.

## 6.3 Reliability

A failed instruction moves nothing. There is no partial debit.

## 6.4 Security

Fee claim is the platform only. Vault withdraw of available funds is the person's wallet. A trading session cannot withdraw. The operations screen is not a signer. CUS-SRS-FR-013.

## 6.5 Privacy

Balances are the person's vault and the public market pots the product already shows. No private ledger that can contradict a public fill is created here. SYS-NFR-010 stays with Trading.

## 6.6 Scalability

CUS-SRS-FR-012 is the allocated isolation rule. No further capacity number is allocated.

## 6.7 Maintainability

A change to surplus, fees, or the tap cap is a change to BR-011, BR-010, or BR-012. This SRS must not grow a competing formula.

## 6.8 Observability

Vault identity, adjustment-pool balance, and cover-pool balance are readable by Market Read Model for the operations screen. The read does not withdraw.

# 7. Business Rules

| Rule | How this SRS uses it |
|---|---|
| BR-010 | CUS-SRS-FR-007 cites fees. |
| BR-011 | CUS-SRS-FR-008 cites the surplus split and the premium cap. |
| BR-012 | CUS-SRS-FR-009 cites the tap cap. |
| BR-022 | CUS-SRS-FR-010 cites USDC. |
| BR-007 | CUS-SRS-FR-005 cites payout after the rate. |
| BR-021 | CUS-SRS-FR-003 cites the collateral lock. The cap is not copied. |

# 8. Error and Exception Requirements

| Condition | Required behavior | Requirement |
|---|---|---|
| Withdraw above available | Move nothing | CUS-SRS-FR-001 |
| Insufficient USDC on a buy | No partial debit | CUS-SRS-FR-002 |
| Claim before a rate | Pay nothing | CUS-SRS-FR-005 |
| Refund when not void or failed | Move nothing | CUS-SRS-FR-006 |
| Non-platform fee claim | Refuse | CUS-SRS-FR-007 |
| Surplus claim when the rate is below 1 | Pay nothing | CUS-SRS-FR-008 |
| Tap above the cap | Fail | CUS-SRS-FR-009 |
| Non-USDC mint | Reject | CUS-SRS-FR-010 |
| Operations-screen withdraw | Refuse | CUS-SRS-FR-013 |

# 9. Operational Requirements

No operations-screen action moves USDC. Fee claim is a platform action, not a screen action.

# 10. Acceptance Criteria

PAC-FR-002, PAC-FR-009, PAC-FR-015, PAC-FR-017, PAC-FR-018, PAC-FR-019, PAC-FR-020, PAC-FR-021, PAC-FR-022, PAC-FR-023, PAC-FR-024, PAC-FR-029, PAC-NFR-002, PAC-NFR-005, and PAC-NFR-006. PAC-NUM checks that cite BR-011 are the numeric evidence for surplus.

# 11. Requirement Traceability

| SRS ID | System source | Architecture | Acceptance |
|---|---|---|---|
| CUS-SRS-FR-001 | SYS-FR-002 | SUB-ARCH-CUS §5.1 | PAC-FR-002 |
| CUS-SRS-FR-002 | SYS-FR-009 | SUB-ARCH-CUS §7.4 | PAC-FR-009 |
| CUS-SRS-FR-003 | SYS-FR-015 | SUB-ARCH-CUS §5.1 | PAC-FR-015 |
| CUS-SRS-FR-004 | SYS-FR-017 | SUB-ARCH-CUS §5.6 | PAC-FR-017 |
| CUS-SRS-FR-005 | SYS-FR-018, SYS-FR-019 | SUB-ARCH-CUS §5.1 | PAC-FR-018, PAC-FR-019 |
| CUS-SRS-FR-006 | SYS-FR-020 | SUB-ARCH-CUS §5.6 | PAC-FR-020 |
| CUS-SRS-FR-007 | SYS-FR-021 | SUB-ARCH-CUS §5.1 | PAC-FR-021 |
| CUS-SRS-FR-008 | SYS-FR-022 | SUB-ARCH-CUS §5.7 | PAC-FR-022 |
| CUS-SRS-FR-009 | SYS-FR-023 | SUB-ARCH-CUS §5.7 | PAC-FR-023 |
| CUS-SRS-FR-010 | SYS-FR-024, SYS-IF-004 | SUB-ARCH-CUS §5.1 | PAC-FR-024 |
| CUS-SRS-FR-011 | SYS-FR-013 | SUB-ARCH-CUS §2.1 | PAC-FR-013 |
| CUS-SRS-FR-012 | SYS-NFR-006 | SUB-ARCH-CUS §5.3 | PAC-NFR-006 |
| CUS-SRS-FR-013 | SYS-FR-029, SYS-NFR-005 | SUB-ARCH-CUS §8 | PAC-FR-029, PAC-NFR-005 |
| CUS-SRS-IF-001 | SYS-FR-002 | SUB-ARCH-CUS §7.1 | PAC-FR-002 |
| CUS-SRS-IF-002 | SYS-FR-018, SYS-FR-020 | SUB-ARCH-CUS §7.2 | PAC-FR-018, PAC-FR-020 |
| CUS-SRS-IF-003 | SYS-FR-021 | SUB-ARCH-CUS §8 | PAC-FR-021 |
| CUS-SRS-IF-004 | SYS-IF-004 | SUB-ARCH-CUS §7.2 | PAC-FR-024 |
| CUS-SRS-NFR-001 | SYS-NFR-002 | SUB-ARCH-CUS §10 | PAC-NFR-002 |

# 12. Open Issues

None.
