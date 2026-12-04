# Business Rules Specification

**Document ID:** BR-CPM-001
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
| 1.0.0 | 2026-12-03 | Business Analyst | Locked commercial rules for the Phase 1 product baseline. Formulas in this document are authoritative for the product. |
| 1.0.1 | 2026-12-03 | Business Analyst | Quoted premium is a cap on surplus, not a separate ledger. Unclassified region defaults to allow. |
| 1.0.2 | 2026-12-03 | Business Analyst | Closed A-G1-008. Related-document pins match the headers in force. No rule text changed. |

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
| PROD-SPEC-001 | Product Specification — Continuous PDF Prediction Market | 1.33 |
| PAC-CPM-001 | Product Acceptance Criteria | 1.0.2 |

---

# 1. Introduction

## 1.1 Purpose

This document states the business constraints and decision rules of the Continuous PDF Prediction Market. It is independent of programs, schemas, and service topology.

## 1.2 Scope

Rules that decide whether a market opens, whether a buy or a quote is accepted, how price and face are defined, how the realized outcome is written, how winners are paid, and how fees and surplus are separated.

## 1.3 Rule statement

Each rule uses: category, the business entities or processes it governs, the condition, the rule, exceptions, an example, and the product requirements it traces to.

## 1.4 Normative source

PROD-SPEC-001 v1.33 is the narrative source. Where that narrative disagrees with itself, §7 records which sentence this baseline adopts. Later documents cite the rule ID in this file.

# 2. Business Domain Overview

The domain is one prediction market for one event, plus a risk-capital pool for that same event.

Traders buy probability. A share pays face 1 if the realized atom lies in the bought set and the recovery rate is 1. Risk LPs lock USDC against the shortfall between trading revenue and realized liability. The committee, or the platform after the deadline, writes the realized outcome. Settlement writes one recovery rate before anyone is paid.

Value inside the domain is Circle USDC. Fees are not trading revenue. Surplus exists only after winners are whole.

# 3. Business Rule Catalog

## BR-001: Review opens trading and the risk auction together

**Category:** Market opening
**Entities / processes:** Application, prediction market, reviewer. BP-001.
**Description:** An application is not a market. Opening trading and opening the risk auction are the same approval.
**Conditions:** The applicant is signed in. Canonical English identifies the outcome. Current time is before the locked trading close. Committee bond is greater than zero. Report-open time is at or after trading close.
**Rule:** The reviewer signs creation. Trading becomes open and the risk auction becomes open together. Protocol platform identity, fee rate, fee timing, report window, challenge window, committee bond, and the risk-surplus share are copied from the protocol. The applicant cannot set them. A market whose platform identity is not the official protocol is not shown as live.
**Exceptions:** If current time is already at or after trading close, creation fails. The reviewer rejects or the applicant submits a new application. A rejected application never becomes a market. If creation has landed but opening is incomplete, the reviewer may continue opening.
**Examples:** An application submitted at 10:00 with close at 18:00 is approved at 12:00. Traders can buy and Risk LPs can quote. The same application approved at 18:00 does not open.
**Related Requirements:** PRD-FR-004, PRD-FR-005

## BR-002: Sells at the live price are closed

**Category:** Trading
**Entities / processes:** Fill, trader position. BP-002.
**Description:** A position cannot be unwound at the live probability price.
**Conditions:** Any time, including while trading is open.
**Rule:** A request to sell shares at the live price is rejected. The position stays until a settlement claim or until a void or explicit failed resolution refunds cost paid. The refund is cost paid, not live proceeds.
**Exceptions:** None. A refund path is not a sell.
**Examples:** A trader who bought at probability 0.20 cannot sell back at 0.40 or at 0.10. After a void, the trader receives the USDC paid to open the position.
**Related Requirements:** PRD-FR-011, PRD-FR-020

## BR-003: Trading close stops buys and new risk capital

**Category:** Market clocks
**Entities / processes:** Prediction market, risk quote. BP-002, BP-003.
**Description:** The trading close time ends both new prediction fills and new risk capital. An earlier risk lock may end only the auction.
**Conditions:** A live market with an absolute trading close time locked at application.
**Rule:** At and after trading close, buys are rejected and new risk quotes are rejected. The density is frozen. Collateral already locked stays locked until settlement or void. Risk lock time may be earlier than trading close and must not be later. The default risk lock time equals trading close. Kickoff, a live score, a report, and an early void do not reopen trading.
**Exceptions:** Before trading close, and before risk lock, quotes are still accepted. Before trading close, buys are still accepted even if risk lock has already passed.
**Examples:** Close is 18:00 and risk lock is 17:00. A buy at 17:30 is accepted. A quote at 17:30 is rejected. A buy at 18:00 is rejected.
**Related Requirements:** PRD-FR-012

## BR-004: Soft solvency

**Category:** Trading
**Entities / processes:** Fill, theoretical maximum liability, coverage. BP-002.
**Description:** Coverage does not gate fills.
**Conditions:** The trader’s confirmed available USDC covers contract cost and any fill-time fee.
**Rule:** The buy is accepted even when theoretical maximum liability exceeds locked capital. Positions are not force-liquidated during trading. Settlement liability is exposure on the realized atom, not the trading-period maximum.
**Exceptions:** Insufficient available USDC rejects the buy. A closed market rejects the buy (BR-003).
**Examples:** Locked capital is 100 USDC and the thickest exposure is 1,000 USDC. A trader who can pay 5 USDC still gets a fill. The ticket may warn. The warning is not a reject.
**Related Requirements:** PRD-FR-013, PRD-FR-014

## BR-005: The product sells probability and face is 1

**Category:** Pricing
**Entities / processes:** Outcome set, share, density. BP-002.
**Description:** Price is probability mass. Face is 1 USDC per ordinary hitting share before the recovery rate.
**Conditions:** Trading is open. The set maps onto the market’s atoms.
**Rule:** The marginal price of a set equals its current probability mass. An infinitesimal share costs that probability. If it hits and the recovery rate is 1, it pays 1 USDC. Share size is not `1 / probability`. The cash multiple on a small ticket is about `1 / probability` and is not the definition of a share. At creation, before any fill, price equals the prior.
**Exceptions:** A set that does not map onto atoms is not tradable. A partial atom is not sold.
**Examples:** Probability of the set is 0.25. A very small buy costs about 0.25 USDC per share. A hit at recovery rate 1 pays 1 USDC per share, not 4.
**Related Requirements:** PRD-FR-008, PRD-FR-009

## BR-006: Buying a popular set makes the next buy dearer

**Category:** Pricing
**Entities / processes:** Density, fill. BP-002.
**Description:** Concentration of buys moves probability, and therefore price.
**Conditions:** Two buys of the same set, or of overlapping sets, while trading is open.
**Rule:** After the first buy fills, the marginal price of that set is strictly higher. The cause is the fill rewriting the density, not elapsed time and not a popularity surcharge. A disjoint set may become cheaper. Coverage does not rewrite price. Because sells are closed (BR-002), a trader cannot push price down by unwinding.
**Exceptions:** None for clock time. A quiet market does not reprice itself.
**Examples:** Opening probability is 0.20. The first small buy trades near 0.20. The next buy of the same set trades strictly above 0.20.
**Related Requirements:** PRD-FR-010

## BR-007: Write the recovery rate before any winner payout

**Category:** Settlement
**Entities / processes:** Settlement liability, payable capital, recovery rate. BP-004.
**Description:** No winner is paid until one market-wide rate exists.
**Conditions:** The realized outcome is final. The market is not void and not an explicit failed resolution.
**Rule:** Settlement first locks liability and payable capital, then writes the recovery rate, and only then may a winner claim or a risk draw run. A claim before the rate exists is rejected. The trading-period coverage display is not this rate. The committee’s submission does not itself compute the rate.
**Exceptions:** Void and explicit failed resolution do not write the rate. They refund cost paid (BR-014). If liability is 0, the rate is written as 1 and no winner payout is due.
**Examples:** Two winners submit claims in the same minute. Both wait until the rate is stored. The earlier transaction does not receive a private rate.
**Related Requirements:** PRD-FR-018

## BR-008: Payable capital and the recovery rate

**Category:** Settlement
**Entities / processes:** Trading revenue, risk capital, adjustment allocation, recovery rate. BP-004.
**Description:** One formula decides whether winners are whole.
**Conditions:** BR-007 applies.
**Rule:**

1. Settlement liability `L` is exposure on the realized atom. It is not theoretical maximum liability.
2. Trading revenue `T` is contract cost paid by buyers. Fees never entered `T`. Premium is not subtracted from `T` before this computation.
3. Drawable risk capital `C_R` is filled, locked collateral. It may be 0. Unfilled promises are excluded.
4. If `L <= T`, adjustment allocation is 0.
5. If `L > T`, adjustment allocation is the minimum of the leftover after risk capital `(L - T - C_R)` when positive, the listing tap, and the pool balance. A missing tap or an empty pool yields 0. The default tap is 0.
6. Payable capital `C_max = T + C_R + adjustment allocation`.
7. The recovery rate is `min(1, C_max / L)`. If `L` is 0, the rate is 1.

**Exceptions:** Void and explicit failed resolution skip this rule.
**Examples:** `T` is 80, `L` is 100, `C_R` is 15, tap is 10, pool is 100. Leftover after risk capital is 5. Allocation is `min(5, 10, 100) = 5`. Payable capital is 100. The rate is 1.
**Related Requirements:** PRD-FR-018, PRD-FR-023

## BR-009: Every winner uses the same rate

**Category:** Settlement
**Entities / processes:** Share, claim. BP-004.
**Description:** Arrival order is not seniority.
**Conditions:** The recovery rate has been written. The trader holds shares.
**Rule:** A hit pays `floor(recovery rate × face)` USDC. A miss pays 0. Every hitting share on that market uses the same rate. Paying earlier claims in full and later claims from the remainder is forbidden. The sum of actual winner payouts does not exceed payable capital.
**Exceptions:** A refund of cost paid (BR-014) is not a rated payout.
**Examples:** Recovery rate is 0.5. A 10-share hit pays 5 USDC. A 10-share hit opened earlier also pays 5 USDC. A miss pays 0.
**Related Requirements:** PRD-FR-019

## BR-010: Fees are always the platform’s

**Category:** Fees
**Entities / processes:** Fee ledger, platform. BP-002, BP-005.
**Description:** The fee is not part of the payout stack.
**Conditions:** A market was created with a protocol fee rate and a fee timing.
**Rule:** Default timing accrues `fee rate × contract cost` on the buy. Claim timing accrues the fee rate on a winning payout and accrues zero on a miss or a void. Only the protocol platform may claim the fee ledger, including after a void. Fees do not enter trading revenue, payable capital, the adjustment pool, platform surplus, or the cover pool. Fill-time fees are not confiscated to pay winners or LPs.
**Exceptions:** The applicant cannot choose the fee. A non-platform caller cannot claim it.
**Examples:** A 100 USDC contract cost at 1% fill-time fee accrues 1 USDC to the platform. The 100 USDC is trading revenue. A later haircut does not take the 1 USDC back.
**Related Requirements:** PRD-FR-021

## BR-011: Surplus is split only when winners are whole

**Category:** Surplus
**Entities / processes:** Surplus, cover pool, platform surplus, risk quote. BP-005.
**Description:** Profit share follows a full payout.
**Conditions:** The recovery rate has been written.
**Rule:** Surplus `S = max(T - L, 0)` only when the recovery rate is 1. Otherwise surplus is 0. When surplus is positive:

1. The cover slice is 20% of surplus. It funds the LP cover pool. It does not pay the platform and it does not pay winners.
2. The remainder is surplus minus that slice.
3. If this market’s drawable risk capital is 0, the entire remainder is platform surplus.
4. If risk capital participated, the Risk LP share and the platform share of the remainder are the protocol parameters locked at creation (BR-001). The product default is 70% to quotes in rank order (lowest unit premium, then earlier time) until each quote has received at most its premium or the pot is gone, and 30% as platform surplus.

The cover pool reimburses a Risk LP’s cumulative uncovered loss, not “who lost this market,” and only when the platform signs that claim. The number a Risk LP quotes as premium is not cash set aside at quote time. It is the maximum that quote may receive from the Risk LP surplus pot, in rank order, on the no-draw path. It is not deducted from `T` before BR-008. When `L > T`, surplus is zero, so that pot is zero, and the quoted premium pays zero. No fee ledger, adjustment pool, cover pool, or new escrow is drawn to pay it.

**Exceptions:** Recovery rate below 1, a draw (`L > T`), a void, or an explicit failed resolution yields zero quoted-premium credit, zero platform surplus, and zero cover slice from this market.
**Examples:** `T` is 100, `L` is 60, rate is 1, surplus is 40. Cover slice is 8. Remainder is 32. At the default 70/30 protocol parameters, and with risk capital, the LP rank pot is 22.40 and platform surplus is 9.60. Each quote receives at most its quoted premium. `T` is 80, `L` is 100, rate is 1 because risk capital and the tap cover the gap. Surplus is 0. Quoted premium pays 0. Without risk capital and with surplus 40, platform surplus of the remainder is 32.
**Related Requirements:** PRD-FR-022

## BR-012: The adjustment pool is a capped tap

**Category:** Capital stack
**Entities / processes:** Adjustment pool, listing tap. BP-005.
**Description:** The platform may sponsor a bounded top-up. It is not a guarantee of face value.
**Conditions:** An explicit deposit has been made into the one protocol pool, or the pool is empty.
**Rule:** Fees and platform surplus do not sweep into the pool. The pool is drawn only inside the settlement computation of BR-008, and only when liability exceeds trading revenue. The draw cannot exceed the leftover after risk capital, the listing tap, or the cash in the pool. Default tap is 0. Two markets settling in the same period share remaining cash. No market has a reserved slice beyond its tap.
**Exceptions:** When trading revenue already covers liability, the pool is not drawn.
**Examples:** Tap is 0. Allocation is 0 even if the pool holds 1,000,000 USDC. Tap is 50 and the pool holds 20. Allocation cannot exceed 20, and cannot exceed the leftover after risk capital.
**Related Requirements:** PRD-FR-023

## BR-013: Only an accountable reporter writes the realized outcome

**Category:** Resolution
**Entities / processes:** Realized outcome, committee. BP-004.
**Description:** The outcome enters by a submission, not by a feed.
**Conditions:** Current time is inside the report window `[report open, report open + report window length)`. Report-open time is at or after trading close. Default report window length is 86400 seconds. Creation required a report-open time; omitting it is not allowed.
**Rule:** A committee member or an authorized reporter submits the family value: score pair, official print, winner or top N or shares, price scalar, or yes/no. “This contract won” is not a valid payload. An optional evidence hash may be stored and is not interpreted. No external feed writes the outcome. The submission does not change the density. No payout occurs before finalization.
**Exceptions:** Before trading close, BR-014 allows a committee void of a halted market. That void does not write a realized outcome.
**Examples:** A BTC price page updates. Nothing settles until a reporter submits one price scalar inside the window.
**Related Requirements:** PRD-FR-016

## BR-014: When a market may be voided

**Category:** Resolution
**Entities / processes:** Void, failed resolution, committee bond. BP-004.
**Description:** Void is a refund path with a narrow clock.
**Conditions:** The actor and the clock match one row of the decision table in §6.
**Rule:** The committee may void only while current time is before trading close and the market is halted. After trading close the committee cannot void. A Bernoulli halt does not settle YES. A void refunds cost paid, unlocks risk collateral, does not draw it, and does not write a recovery rate. Fill-time fees stay on the fee ledger. An explicit failed resolution uses the same refund and does not write a recovery rate.
**Exceptions:** The platform void after the report deadline is BR-015, not a committee void.
**Examples:** A football market is halted at half time, before close, and the committee voids. Buyers receive cost paid. After close, the same committee request is rejected.
**Related Requirements:** PRD-FR-016, PRD-FR-020

## BR-015: A missed or unresolved report waits for the platform

**Category:** Resolution
**Entities / processes:** Report window, committee bond, platform. BP-004.
**Description:** Silence is not an automatic refund and not an automatic extension.
**Conditions:** The report deadline has passed with no agreed result, or a vote ended with neither side at the required threshold.
**Rule:** Only the protocol platform acts. It chooses exactly one of: write and finalize the outcome, which slashes the committee bond; or void, which does not slash and may release the bond. There is no automatic extension and no automatic failed resolution. A timely committee finalization does not slash. After a platform write, ordinary settlement (BR-007) applies. After a platform void, BR-014’s refund applies.
**Exceptions:** A challenge that reaches the threshold finalizes that value without the platform.
**Examples:** The 24-hour window ends with no submission. Positions are unchanged until the platform either submits a value or voids. Traders are not refunded merely because the clock expired.
**Related Requirements:** PRD-FR-017

## BR-016: Canonical identity is English

**Category:** Listing
**Entities / processes:** Application, prediction market. BP-001.
**Description:** One English identity settles the market. Other languages are display.
**Conditions:** An application is submitted or displayed.
**Rule:** Canonical title, event, and description are English and are locked when the market opens. They are what duplicate detection, evidence, and the English fallback use. If English cannot uniquely identify the outcome, review does not open the market. Optional locale strings may be shown by browser locale, then parent locale, then English. A non-English display is labeled as a translation and can be switched to English. Tags stay English keys. Canonical English does not change after open. Locale strings are not a second market and not a second settlement.
**Exceptions:** The applicant may draft in another language, but submit still carries the English identity.
**Examples:** A Chinese draft is stored beside the English card. The lobby in `zh-Hans` may show the Chinese strings, labeled as a translation. The duplicate key uses the English title and event.
**Related Requirements:** PRD-FR-004, PRD-FR-030

## BR-017: One application per event key

**Category:** Listing
**Entities / processes:** Application. BP-001.
**Description:** The same event is not listed twice.
**Conditions:** Another application with the same key is pending review or open.
**Rule:** The duplicate key is distribution family, plus canonical English title normalized by trim and ASCII case-fold, plus the trading event normalized the same way. Submit is a conflict. A translation does not change the key. The reviewer may reject a duplicate.
**Exceptions:** A different family, or a different canonical event, is a different key.
**Examples:** “Team A vs Team B” and “team a vs team b” on Skellam conflict. The same match translated into Japanese still conflicts. A Gaussian CPI market does not conflict with that match.
**Related Requirements:** PRD-FR-006

## BR-018: Region block is access policy

**Category:** Access
**Entities / processes:** Visitor, listing. 
**Description:** A blocked region cannot use the market. The bargain is unchanged.
**Conditions:** The listing names one or more ISO 3166-1 alpha-2 codes, with an optional subdivision.
**Rule:** Lobby, market information, quotes, trading, the auction, and comments enforce the block from the client region. A visitor classified into a listed region does not see the market as tradable. The reviewer may add or confirm the list. The block does not change the recovery rate, the density, or the language rule (BR-016). If the region cannot be classified, the visitor is allowed. If the operator has enabled fail-closed, an unclassified visitor is blocked when the list is not empty.
**Exceptions:** An empty list blocks nobody, including an unclassified visitor, whether or not fail-closed is on.
**Examples:** A listing blocks `US`. A visitor classified as `US` is forbidden or hidden. A visitor classified as `JP` can trade. A visitor with no classification can trade unless fail-closed is on. Both a blocked visitor and an allowed visitor would receive the same settlement for the same position.
**Related Requirements:** PRD-FR-025

## BR-019: Comments are not capital

**Category:** Discussion
**Entities / processes:** Comment, prediction market.
**Description:** Public notes exist only on a live indexed market.
**Conditions:** The market is indexed. The author is a connected wallet. The visitor is not region-blocked.
**Rule:** The create flow does not collect comments. The thread is flat and public, attributed to the wallet public key. It is not nested, not part of settlement, and not part of any ledger. An unknown or unindexed market is not found. Comment text is not translated into the settlement description.
**Exceptions:** A blocked visitor cannot comment (BR-018).
**Examples:** A comment saying “home win should pay double” does not change face or the recovery rate.
**Related Requirements:** PRD-FR-026

## BR-020: Risk capital is one pool, ranked only for reward

**Category:** Risk capital
**Entities / processes:** Risk quote, prediction market. BP-003.
**Description:** Quotes join one pool. Rank does not decide admission.
**Conditions:** The risk auction is open. The quote’s capacity is at least the listing minimum. Collateral at least equal to that capacity is locked. The market has fewer than 64 quotes.
**Rule:** The quote joins drawable risk capital for that market only. There is no attachment tower and no concentration cap that refuses a later quote. Rank is lowest unit premium (`premium / capacity`), then earlier time. Rank orders surplus reward under BR-011. It does not throttle who may lock. A 65th quote is rejected. Dust below the minimum is rejected.
**Exceptions:** After risk lock or trading close, BR-003 rejects new quotes. Already locked collateral remains.
**Examples:** Quote A locks 100 at premium 2. Quote B later locks 100 at premium 1. Both count in full. B ranks ahead of A for surplus reward. B was not blocked for arriving second.
**Related Requirements:** PRD-FR-015

## BR-021: Locked collateral caps the underwriter’s loss

**Category:** Risk capital
**Entities / processes:** Risk quote, draw. BP-003, BP-004.
**Description:** An underwriter cannot lose more than the collateral already locked, and cannot cover two markets with one lock.
**Conditions:** Settlement needs a draw because liability exceeds trading revenue, or the market is void.
**Rule:** Size that is not fully locked is excluded from drawable capital. Draw on a quote stops at its filled collateral. Later buys do not increase an already locked amount. One locked unit covers only the market it was locked to. On void, collateral unlocks and is not drawn. A defaulted quote still contributes only collateral that was actually locked; a promise that was not received is not payable capital.
**Exceptions:** None that raise the cap.
**Examples:** An LP locks 40 USDC. Realized shortfall allocated to that quote is 100. The LP loses 40, not 100. The same 40 cannot also be counted on another market.
**Related Requirements:** PRD-FR-015, PRD-NFR-006

## BR-022: Circle USDC is the only value unit

**Category:** Currency
**Entities / processes:** Deposit, collateral, payout, fee, surplus.
**Description:** Every ledger in the domain is one mint.
**Conditions:** Any movement of value inside the product.
**Rule:** Contract cost, fees, vault balance, collateral, premium, liability, payable capital, payout, refund, and surplus are Circle USDC. SOL pays network fees only. The vault does not swap, does not price a second mint, and does not accept another stablecoin. A person who holds only other assets swaps outside the product and then deposits.
**Exceptions:** None inside the vault.
**Examples:** A deposit of a non-USDC token is rejected. A winner claim transfers USDC.
**Related Requirements:** PRD-FR-002, PRD-FR-024

## BR-023: A receipted fill survives one trading node

**Category:** Durability
**Entities / processes:** Fill, density.
**Description:** A receipt is the fill. A settlement-chain checkpoint is not.
**Conditions:** A buy has been receipted.
**Rule:** The crash of a single trading node does not remove that fill. Replaying the fill journal restores the shares and the density. Existence of the fill does not wait for a settlement-chain checkpoint.
**Exceptions:** A buy that was never receipted is not a position.
**Examples:** The trading node restarts after a receipt. The trader’s shares are still claimable. A transaction that never received a receipt is not restored as a fill.
**Related Requirements:** PRD-FR-028

# 4. Business State Definitions

States a person can observe. Technical delegation and checkpoint names are not business states.

| State | Meaning | Allowed next business actions |
|---|---|---|
| Application pending | Submitted, not tradable. | Reviewer approves, rejects, or marks duplicate. Applicant cannot cause fills. |
| Application rejected | Will not become a market. Includes duplicate rejection. | None. A new application is a new row. |
| Trading open | Buys allowed. Risk quotes allowed until risk lock. Density moves on buys. | Buy. Quote. Comment. Committee cannot yet submit the outcome. Committee may void only if halted and before close. |
| Risk locked | Trading may still be open. New quotes rejected. | Buy, until trading close. |
| Trading closed | Density frozen. No buys. No new quotes. | Wait. Committee may submit only once the report window has opened. |
| Report window | Committee may propose the outcome. Committee may not void. | Submit, challenge, finalize if unchallenged. |
| Awaiting platform | Deadline passed or vote unresolved. No rate yet. | Platform writes the outcome, or platform voids. |
| Outcome final | Value is locked. Rate not yet the authority for claims until written. | Write the recovery rate (BR-007). |
| Settled | Rate is written. | Winner claims. Risk draw, premium, surplus, and cover follow BR-009 and BR-011. |
| Void | No realized payout. | Refund cost paid. Unlock collateral. Fees already accrued remain. |
| Explicit failed resolution | A recorded failure, not the automatic result of a missed window. | Same refund as void. No recovery rate. |

```mermaid
stateDiagram-v2
    [*] --> Pending
    Pending --> Rejected: Reject or duplicate
    Pending --> TradingOpen: Approve before close
    TradingOpen --> RiskLocked: Risk lock before close
    TradingOpen --> TradingClosed: Trading close
    RiskLocked --> TradingClosed: Trading close
    TradingOpen --> Void: Halted and committee void
    TradingClosed --> ReportWindow: Report open
    ReportWindow --> OutcomeFinal: Unchallenged or vote passes
    ReportWindow --> AwaitingPlatform: Deadline or unresolved vote
    AwaitingPlatform --> OutcomeFinal: Platform writes outcome
    AwaitingPlatform --> Void: Platform void
    OutcomeFinal --> Settled: Recovery rate written
    Settled --> [*]
    Void --> [*]
    Rejected --> [*]
```

Diagram title: Business states of a prediction market.

Purpose: Show which clocks open and close trading, reporting, and payout.

Description: Approval is the only entry to trading. Void can occur before close from the committee, or after the deadline from the platform. The recovery rate exists only on the path through a final outcome.

Assumption: An unresolved vote does not jump to an automatic refund.

# 5. Business Constraints

These constraints are invariants. A behavior that breaks one of them is incorrect even if a single screen appears to succeed.

| ID | Invariant |
|---|---|
| INV-001 | While trading is open, probability mass across the outcome domain equals 1, and no point is negative. |
| INV-002 | The sum of winner payouts is less than or equal to payable capital. |
| INV-003 | Drawable risk capital counts only collateral that is locked. Each quote’s draw is at most its locked amount. |
| INV-004 | Surplus allocated to cover, Risk LPs, and the platform does not exceed surplus, and surplus is zero when the recovery rate is below 1. |
| INV-005 | Winner payout is determined before surplus. Users are first. |
| INV-006 | One recovery rate applies to every hitting share. Arrival time is not a rate. |
| INV-007 | An already locked collateral amount does not grow because later buys increase exposure. |
| INV-008 | Fees are absent from trading revenue, payable capital, the adjustment pool, and the cover pool. |

# 6. Business Decision Tables

## 6.1 Settlement outcome

| Liability `L` vs capital | Recovery rate | Winner | Miss | Risk draw | Adjustment | Surplus |
|---|---|---|---|---|---|---|
| `L = 0` | 1 | None due | 0 | No | No | `max(T, 0)` follows BR-011 |
| `L <= T` | 1 | Face | 0 | No | No | BR-011 |
| `T < L` and `C_max >= L` | 1 | Face | 0 | Yes, leftover after `T` | Only if still short after risk capital | 0 |
| `L > C_max` | `C_max / L` | `floor(rate × face)` | 0 | Up to locked collateral | Up to tap and pool | 0 |
| Void or explicit failed resolution | Not written | Refund cost paid | Refund cost paid | No | No | 0 |

Quoted premium is not another column of cash. On the `L <= T` rows it only caps each quote’s share of the Risk LP surplus pot. On every other row that credit is 0, and no other ledger is drawn to pay it. BR-011.

## 6.2 Who may act at each clock

| Clock | Actor | Allowed | Forbidden |
|---|---|---|---|
| Before trading close, market not halted | Trader, Risk LP | Buy; quote if before risk lock | Committee void; outcome submission |
| Before trading close, market halted | Committee | Void | Settle YES because of a Bernoulli halt; reopen after a later close |
| At and after trading close, before report open | Nobody for trading | Wait | Buys, new quotes, committee void, outcome submission |
| Report window | Committee or authorized reporter | Submit the family value; challenge | Void; feed write |
| After report deadline, no agreed result | Platform only | Write outcome and slash bond, or void and do not slash | Auto extension; auto failed resolution; committee void |
| After rate is written | Trader, Risk LP, platform | Claim, draw, surplus capped by the quoted premium, cover, fees | A separate premium escrow; a second rate; arrival priority |

## 6.3 Fee versus platform surplus versus adjustment pool

| Question | Fee | Platform surplus | Adjustment pool |
|---|---|---|---|
| What is it | Protocol fee on trading | Residual surplus after the 20% cover slice | Explicit sponsor funds |
| When it appears | On the buy (default) or on a winning claim | Only when rate is 1 and surplus is positive | When the platform deposits |
| Depends on the recovery rate | No. Fill-time fees survive a haircut and a void | Yes. Otherwise zero | Draw depends on BR-008. The balance does not |
| Who takes it | Platform claim only | Credit to the platform. Anyone may submit the credit. Only the platform owner withdraws | Drawn by settlement, not by a trader |
| Enters payable capital | No | No | Only the allocated tap |

## 6.4 Duplicate key

| Family | Canonical English title and event | Existing pending or open row | Result |
|---|---|---|---|
| Same | Same after trim and ASCII case-fold | Yes | Conflict |
| Same | Same meaning in another language only | Yes | Conflict. The key uses English |
| Same | Different event | Yes on the other event | Allowed |
| Different | Same words | Yes | Allowed. Family is part of the key |

# 7. Rule Dependencies

## 7.1 Dependency order

```mermaid
flowchart TD
    A["BR-001 Open"] --> B["BR-005 Price and BR-006 Popular sets"]
    B --> C["BR-004 Soft solvency"]
    C --> D["BR-003 Close"]
    D --> E["BR-013 Report"]
    E --> F["BR-015 Platform timeout"]
    F --> G["BR-007 Write rate"]
    G --> H["BR-008 Formula"]
    H --> I["BR-009 Same rate"]
    I --> J["BR-011 Surplus"]
    K["BR-010 Fees"] --> H
    L["BR-012 Tap"] --> H
    M["BR-020 Pool and BR-021 Cap"] --> H
    N["BR-002 Sells closed"] --> B
    O["BR-014 Void"] --> P["Refund cost paid"]
```

Diagram title: Rule dependency order.

Purpose: Show which rules must already hold before settlement math runs.

Description: Opening and pricing happen before close. The rate is written from trading revenue, risk capital, and the tap. Fees are an input that is excluded from payable capital. Void skips the rate.

Assumption: Surplus (BR-011) is evaluated only after the rate exists.

## 7.2 Source conflicts resolved by this baseline

| ID | Conflict in PROD-SPEC-001 | Resolution |
|---|---|---|
| A-001 | Some sentences say “published layers.” §6.2 and §16 say one pool and no attachment tower. | BR-020. Ranked quotes, one pool. |
| A-002 | §1.2.4 narrates a sell pushing the density down. §1.1 and §16 forbid live sells. | BR-002. Sells are closed. |
| A-003 | §11 names an automatic failed resolution after a vote. §1.1 and §10.3 say a vote that reaches neither threshold waits for the platform, with no automatic failed resolution. | BR-015. Wait for the platform. An explicit failed resolution, if recorded, refunds under BR-014 and is not the missed-window path. |

These resolutions are assumptions A-001 through A-003 in PRD-CPM-001.

# 8. Change History

| Version | Date | Change |
|---|---|---|
| 1.0.0 | 2026-12-03 | Initial catalog BR-001 through BR-023 for the Phase 1 baseline. |
| 1.0.1 | 2026-12-03 | Quoted premium is a cap on the no-draw surplus pot. Unclassified region defaults to allow; fail-closed is an operator switch. |
| 1.0.2 | 2026-12-03 | Related-document versions only. Rule catalog unchanged. |
