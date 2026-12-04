# User Journey Specification

**Document ID:** UJ-CPM-001
**Version:** 1.0.1
**Status:** Baselined
**Owner:** Product Owner
**Author:** UX Analyst
**Reviewers:** Product Reviewer
**Created:** 2026-12-03
**Last Updated:** 2026-12-03

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-03 | UX Analyst | Cross-screen journeys for the roles in PRD-CPM-001 §2.1. |
| 1.0.1 | 2026-12-03 | UX Analyst | Closed A-G1-008. Related-document pins match the headers in force. No journey text changed. |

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
| UC-CPM-001 | Use Case Specification | 1.0.2 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |

## 1. Purpose

This document is included because each human role finishes its job across more than one screen. Use cases state goals. Journeys state the order of screens and the points where the product must stop the person.

Surfaces are the product constraints in PRD-CPM-001 §8. They are not a navigation design specification.

## 2. Journey index

| ID | Person | Goal | Use cases |
|---|---|---|---|
| UJ-001 | Trader | Buy a set and later claim or be refunded | UC-002, UC-005 |
| UJ-002 | Applicant, then reviewer | Open one prediction market or stop the application | UC-001 |
| UJ-003 | Risk LP | Lock collateral and later receive draw, premium, surplus, or unlock | UC-003, UC-006 |
| UJ-004 | Committee member, then platform if needed | Write the outcome or void on the permitted path | UC-004 |
| UJ-005 | Operator | See health without moving funds | PRD-FR-029 |

---

## UJ-001: Trader, from the lobby to a claim

**Actor:** Trader
**Goal:** Hold a position the person can recognize by market name, then take the USDC owed.
**Priority:** Must Have
**Entry:** Lobby `/`
**Success end:** Portfolio shows a paid claim or a refund of cost paid.
**Abort end:** The buy is rejected and no shares exist.

| Step | Screen | Person does | Product shows or does | Stop condition |
|---|---|---|---|---|
| 1 | Chrome | Connects a wallet and signs in | Identity is the public key. No password account | Wallet refuses to sign |
| 2 | `/portfolio` | Deposits Circle USDC with the main wallet | Available balance increases only after confirmation | Mint is not USDC |
| 3 | Chrome | Authorizes a trading session, bounded by time and size | Later in-market buys do not prompt again | Person skips the session and will sign the buy instead |
| 4 | `/` | Searches and opens a market | Row heading is the market name | Region block hides the market (UJ not available; see UC-008) |
| 5 | `/m/[id]` | Reads density, coverage, cost, hit, and miss | Low coverage warns. Price is still probability. Sells are shown closed | Trading close has passed: buy is disabled |
| 6 | `/m/[id]` | Confirms the buy | Fill is receipted. Fee accrues if timing is on fill | Available USDC is short |
| 7 | Wait | Leaves and returns, including after clearing site data | The position still exists from the fill record | Fill was never receipted |
| 8 | `/portfolio` | Claims or refunds | Hit pays the one recovery rate. Void pays cost paid. Miss pays 0 | Rate is not written yet: claim is refused |

**Exceptions:** Disconnect does not revoke the session. The person must revoke explicitly. Withdraw always returns to the main wallet. A sell control never succeeds.

**Related requirements:** PRD-FR-001, PRD-FR-002, PRD-FR-003, PRD-FR-009, PRD-FR-011, PRD-FR-014, PRD-FR-027, PRD-FR-028

---

## UJ-002: Applicant and reviewer open a market

**Actor:** Applicant, then Reviewer
**Goal:** One live market for one event, or a clear refusal.
**Priority:** Must Have
**Entry:** `/create`
**Success end:** Lobby shows the market and the risk auction accepts quotes.
**Abort end:** Application rejected, conflicting, or creation failed. Nothing is tradable.

| Step | Screen | Person does | Product shows or does | Stop condition |
|---|---|---|---|---|
| 1 | `/create` | Chooses a family, prior, domain, clocks, resolution rule, and English title, event, and description | Application ticket. No comment field | English is too thin to identify the outcome |
| 2 | `/create` | Submits after sign-in | Pending application. Applicant does not sign creation | Duplicate key conflicts |
| 3 | `/review` | Reviewer reads the English card, confirms region blocks | Queue shows approve, continue, reject, and mark duplicate | Reviewer is asked to withdraw the vault: that control is absent |
| 4 | `/review` | Approves and signs creation | Protocol parameters are copied. Trading and the risk auction open together | Current time is already at or after trading close |
| 5 | `/` | Trader can see the market name | Market is live only if platform identity is official | Identity is not official: hidden |

**Exceptions:** Optional locale strings and a cover image may be attached. They do not change the duplicate key. Canonical English does not change after open. A rejected row is not retried in place; a new application is a new row.

**Related requirements:** PRD-FR-004, PRD-FR-005, PRD-FR-006, PRD-FR-007, PRD-FR-030

---

## UJ-003: Risk LP underwrites one market

**Actor:** Risk LP
**Goal:** Lock a known maximum loss and later collect only what the surplus and premium rules allow.
**Priority:** Must Have
**Entry:** `/auctions`
**Success end:** Collateral is either drawn within its cap, rewarded, or unlocked.
**Abort end:** The quote is rejected and no collateral is locked.

| Step | Screen | Person does | Product shows or does | Stop condition |
|---|---|---|---|---|
| 1 | `/auctions` | Browses by market title | Open auctions for live markets | Market is past risk lock |
| 2 | `/auction/[id]` | Enters capacity, premium, and collateral | One pool. Rank is explained as reward order | Below minimum size, or 64 quotes already |
| 3 | `/auction/[id]` | Signs with the main wallet | Collateral locks. The quote counts for this market only | Collateral below capacity: unbacked size is excluded |
| 4 | `/lp` | Watches the market by name | Locked amount, draw, premium, surplus, cumulative result | Person tries to assign the same lock to a second market |
| 5 | `/lp` | After settlement, draws, claims premium or surplus, funds cover, or unlocks | Draw stops at locked collateral. Surplus follows BR-011. Cover claim is platform-signed | Market void: unlock, no draw |

**Exceptions:** Quotes after trading close are rejected. Later trader buys do not increase this locked amount.

**Related requirements:** PRD-FR-015, PRD-FR-022, PRD-NFR-006

---

## UJ-004: Committee reports, platform finishes a miss

**Actor:** Committee member; Platform operator only after the deadline or an unresolved vote
**Goal:** One accountable outcome, or a permitted void.
**Priority:** Must Have
**Entry:** `/committee`
**Success end:** Outcome final and ready for the recovery rate, or void and ready for a cost-paid refund.
**Abort end:** Still awaiting the platform. No silent refund.

| Step | Screen | Person does | Product shows or does | Stop condition |
|---|---|---|---|---|
| 1 | `/committee` | Finds the market by listing name | Report window and the value the family requires | Before report open |
| 2 | `/resolve/[id]` | Submits the family value and optional evidence | Evidence is not parsed. Density stays frozen | Payload is “this line won” |
| 3 | `/resolve/[id]` | Waits, or another member challenges and votes | No challenge: finalize. Threshold met: finalize. Bond not slashed | Neither side reaches the threshold |
| 4 | Platform path | After the deadline or an unresolved vote, writes the outcome or voids | Write slashes the bond. Void does not. No auto extension | A feed tries to write by itself |

**Exceptions:** Before trading close, a halted market may be voided by the committee from the resolution path. After close, that void is refused. A Bernoulli halt does not become an early YES. The operations screen is not this journey.

**Related requirements:** PRD-FR-016, PRD-FR-017, PRD-FR-020

---

## UJ-005: Operator reads health

**Actor:** Operator
**Goal:** See whether index, coverage, pools, and the keeper are alive.
**Priority:** Must Have
**Entry:** `/ops`
**Success end:** The figures in PRD-FR-029 are visible and no USDC moved.
**Abort end:** N/A — Not applicable to this document. There is no successful write on this screen.

| Step | Screen | Person does | Product shows or does | Stop condition |
|---|---|---|---|---|
| 1 | `/ops` | Opens the screen | Index lag, coverage, vault identity, adjustment pool, cover pool and its window, keeper heartbeat, taps by market name | A withdraw control is present: the journey fails acceptance |
| 2 | Keeper interface | A keeper, not this screen, closes or checkpoints | Web operations remain read-only | The person attempts the keeper action in the browser |

**Exceptions:** Committee resolution is UJ-004. Fee claim is UC-006. Neither is offered as a write on `/ops`.

**Related requirements:** PRD-FR-029, PRD-NFR-013

---

## 3. Cross-journey rules

| Situation | Journey behavior |
|---|---|
| Product noun | Screens say prediction market. They do not ask the person to open or close a book. |
| Chrome language | Buttons stay English. Listing text may be a labeled translation (PRD-FR-030). |
| Session versus main wallet | Buys may use the session. Deposit, withdraw, create, risk lock, and report use the main wallet. |
| After trading close | UJ-001 disables buy and sell. UJ-003 disables new quotes. UJ-004 is not yet open until report-open time. |
| Public result | After the rate is written, `/m/[id]` shows outcome, rate, liability, and payable capital to anyone who can view the market. |
