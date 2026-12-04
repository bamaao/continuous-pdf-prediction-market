# Product Requirements Document

**Document ID:** PRD-CPM-001
**Version:** 1.0.2
**Status:** Baselined
**Owner:** Product Owner
**Author:** Requirements Engineer
**Reviewers:** Product Reviewer
**Created:** 2026-12-03
**Last Updated:** 2026-12-03

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-03 | Requirements Engineer | Initial product baseline, reverse-documented from the delivered product specification v1.33 and the implemented product. Phase 1 only: what the product must achieve. |
| 1.0.1 | 2026-12-03 | Requirements Engineer | Closed G1 content actions: no invented availability or accessibility number, no commercial KPI, GeoIP unclassified default, quoted premium is a cap on surplus rather than a separate ledger. |
| 1.0.2 | 2026-12-03 | Requirements Engineer | Closed A-G1-007. §10 gives PRD-NFR-011 one priority, Must Have, and no longer treats the conformance decision as open. Related-document pins match the 1.0.2 set. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Product Owner | Approved | 2026-12-03 |
| Technical Reviewer | Product Reviewer | Complete | 2026-12-03 |
| Approver | Product Owner | Approved | 2026-12-03 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| PROD-SPEC-001 | Product Specification — Continuous PDF Prediction Market (`website/content/product-specification.md`) | 1.33 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |
| UC-CPM-001 | Use Case Specification | 1.0.2 |
| UJ-CPM-001 | User Journey Specification | 1.0.1 |
| PAC-CPM-001 | Product Acceptance Criteria | 1.0.2 |
| ENG-METH-STD-001 | Product-to-Engineering Development Methodology & Documentation Standard | 1.1.0 |
| ENG-DOC-STD-001 | Engineering Document Templates & Standards | — |

This document is the Phase 1 product baseline. PROD-SPEC-001 remains the narrative source for locked commercial rules. Where PROD-SPEC-001 sentences disagree, this baseline records the resolution in §7 of BR-CPM-001 and does not copy both versions.

This phase does not allocate capabilities to subsystems, and it does not specify programs, schemas, or service topology. Names of instructions and screens appear only where the product specification already locked them as user-visible behavior or as an explicit product constraint.

---

# 1. Product Overview

## 1.1 Product Vision

A prediction market that discovers the full probability distribution of a continuous or discrete outcome, and a linked risk-capital market that prices the tail if settlement payout exceeds the market’s own trading revenue.

The product is probability discovery plus risk-capital discovery. It is not a binary YES/NO book with a generic liquidity pool attached.

## 1.2 Product Background

Traditional prediction markets either trade one binary event, or they cap size by forcing the creator’s reserve to cover the theoretical maximum liability before any further trade is accepted. The first cannot express “which interval, and how wide the distribution is.” The second stops the market from growing, or it allows unbounded shortfall and then allocates payout by arrival order.

The delivered product replaces both patterns. Trading rewrites a normalized density. Risk capital may underwrite the tail. Trading continues when coverage is thin. At settlement, only the liability on the realized outcome is paid, and every winner uses one recovery rate.

## 1.3 Problem Statement

1. Binary markets cannot trade an interval, a score pair, a vote share, or the shape of a distribution.
2. Rejecting orders because theoretical maximum liability exceeds locked capital caps scale.
3. Paying winners by arrival order makes the same winning claim worth different amounts.
4. Letting an external oracle write the outcome removes an accountable reporter.
5. Mixing trading fees, settlement surplus, and a platform adjustment fund makes “who is paid from which pot” ambiguous.

## 1.4 Product Goals

| ID | Goal |
|---|---|
| G-001 | Let a trader buy a set of outcomes and pay a price equal to that set’s current probability mass. |
| G-002 | Keep the density non-negative and normalized to 1 from creation until trading close. |
| G-003 | Keep trading open when displayed coverage is below theoretical maximum liability. |
| G-004 | At settlement, pay only the realized outcome’s liability, using one market-wide recovery rate written before any winner payout. |
| G-005 | Let risk capital underwrite one prediction market at a time, with loss capped by collateral locked in advance. |
| G-006 | Let only an accountable committee, or the protocol platform after the report deadline, write the realized outcome. |
| G-007 | Keep fees, surplus, the adjustment pool, and the LP cover pool on separate ledgers. |

## 1.5 Success Metrics

The product specification defines behavioral success. This baseline does not use trading volume, revenue, or monthly active users as success gates. That decision is closed in §11.

| Metric | Target | Verification |
|---|---|---|
| Price equals probability mass | For a buy, the marginal price is the current probability of the bought set. A hit pays 1 unit of face per ordinary share before the recovery rate, never `1 / probability`. | PAC-FR-009 |
| Density stays normalized | From the first quote until trading close, probability mass across the outcome domain sums to 1. | PAC-FR-008 |
| Soft solvency | A buy that the trader can pay is not rejected solely because theoretical maximum liability exceeds locked capital. | PAC-FR-013 |
| One recovery rate | After the outcome is final, every winning share on that market uses the same recovery rate. Arrival order does not change payout. | PAC-FR-018, PAC-FR-019 |
| Outcome authority | No external data feed writes the realized outcome. A missed report does not auto-extend and does not auto-fail. | PAC-FR-016, PAC-FR-017 |
| Ledger separation | Fees never enter payable capital, the adjustment pool, or the cover pool. | PAC-FR-021 |

---

# 2. Target Users and Stakeholders

## 2.1 User Roles

| Role | What the person does | What the person does not do |
|---|---|---|
| Trader | Deposits the settlement currency, buys an outcome set, and later claims a hit or a refund. | Does not underwrite tail risk and has no market-making duty. |
| Applicant | Submits a market application after signing in with a wallet. | Does not open trading. Does not choose protocol fee, bond, or platform identity. |
| Reviewer | Approves and opens a prediction market, rejects it, or marks it duplicate. Confirms region blocks. | Is not the committee. Cannot withdraw the vault. |
| Risk LP | Locks collateral against one prediction market and may be drawn if trading revenue is short of realized liability. | Does not underwrite several markets with the same collateral. Does not set the trader’s price. |
| Committee member | Submits the realized outcome inside the report window, may challenge, and may void only before trading close while the market is halted. | Does not rewrite the density. Does not void after trading close. |
| Platform operator | Claims fees, may fund the adjustment pool, and after a missed report either writes the outcome (bond slashed) or voids (bond not slashed). | Cannot spend fees into payable capital automatically. |
| Operator (read-only) | Observes index lag, coverage, pool balances, and keeper heartbeat. | Cannot withdraw the vault from the operations screen. |
| Keeper | Performs operational close and checkpoint actions through an operations interface, not through the public web write path. | Is not a trader role. |
| Visitor | May be hidden from a market by a region block. | Does not receive a special settlement path. |

Identity is the wallet public key. There is no username and password account.

## 2.2 User Characteristics

- Traders need the market name, the live density, the cost of a buy, and a preview of hit and miss payoff before they commit funds.
- Applicants may draft in any language. The canonical title, event, and description that identify the outcome are English.
- Risk LPs need rank, locked collateral, draw, premium, surplus, and cover explained as money in and money out. They are tail underwriters, not constant-product liquidity providers.
- Committee members need the listing name, the value they must report (a score pair, a print, a winner, a price, or yes/no), and the report clock.
- A blocked visitor must not see the market as tradable. Region policy is access control, not a second language and not a second settlement.

## 2.3 Stakeholder Inventory

| Stakeholder | Interest |
|---|---|
| Trader | Fair price, one recovery rate, ability to claim or be refunded. |
| Applicant | A path from application to a live market, and a clear reject or duplicate. |
| Reviewer | Enough English identity to know what outcome is being predicted before opening trading. |
| Risk LP | Loss capped by locked collateral; reward rules that do not depend on arrival at the claim desk. |
| Committee | A bounded window and a bond, with disputes returning to the same committee. |
| Platform operator | Fees and surplus stay distinct; a single timeout path when the committee does not finish. |
| Protocol (the product itself) | Invariants in BR-CPM-001 §5: normalized density, payout cap, users first, one recovery rate. |
| External publishers of scores, prints, prices, and election results | Source material for the committee. They are not actors inside the product. |

---

# 3. Product Scope

## 3.1 In Scope

- Five distribution families, chosen at application and immutable after the market opens: Skellam (scores), Gaussian (numeric prints such as CPI), lognormal (a same-day price such as BTC or ETH), Dirichlet (election winner, top N, or vote share), Bernoulli (a deadline yes/no).
- Wallet sign-in, deposit and withdraw of the settlement currency, and a bounded trading session that can be revoked.
- Application, duplicate refusal, review, and opening of trading and the risk auction together.
- Buying an outcome set while trading is open. Selling an existing position at the live price is out of the trading model (see §3.2).
- A risk-capital auction: one pool per prediction market, collateral locked in advance, rank used for reward.
- Committee report, challenge, and vote; platform timeout after the report deadline.
- Settlement recovery rate, winner claims, void and failed-resolution refunds of cost paid.
- Fee ledger, surplus split, LP cover pool, and a capped platform adjustment tap.
- Canonical English listing identity, optional display translations, region blocks, and comments on an already live market.
- The human surfaces named in §8.

## 3.2 Out of Scope

The product specification lists these as not built. They are Won't Have for this baseline.

- Rewriting quoted prices by the expected haircut.
- Paying winners in arrival order.
- Rejecting a trade because theoretical maximum liability exceeds locked capital.
- One unit of risk collateral underwriting more than one prediction market.
- A parameterized automated market maker that only updates mean, variance, or score intensities.
- A full portfolio optimizer for tail risk. A suggested coverage size for display is enough.
- Committee-token governance and a large on-chain dispute court.
- Any settlement, margin, or collateral asset other than Circle USDC.
- Swapping arbitrary coins into USDC inside the product.
- A native store application, Flutter or React Native client, store billing, or an in-store prompt to buy chips elsewhere.

## 3.3 Assumptions

| ID | Assumption |
|---|---|
| A-001 | The risk auction is one pool. Older sentences that say “published layers” mean ranked quotes, not an attachment tower. Resolved in BR-CPM-001 §7 from product §6.2, §16, and the implemented one-pool rule. |
| A-002 | Sells at the live price are forbidden. Narrative sentences that describe a sell pushing density down are not the baseline. Resolved from product §1.1 and §16. |
| A-003 | A vote that reaches neither side’s threshold waits for the platform. It does not automatically become a failed resolution. A failed resolution, when it is an explicit result, refunds cost paid and does not use the recovery rate. Resolved from product §1.1 and §10.3. |
| A-004 | This baseline sets no monthly availability percentage and no accessibility conformance level. The decision is recorded in PRD-NFR-004 and PRD-NFR-011. It does not invent a percentage or a WCAG level. |
| A-005 | Where this PRD names Solana, MagicBlock, Anchor, Next.js, or a route, that name is an explicit product constraint already locked by PROD-SPEC-001 §14 and §16. It is not a subsystem design. |

## 3.4 Constraints

| ID | Constraint | Source |
|---|---|---|
| C-001 | Bookkeeping, collateral, fees, payout, and surplus use Circle SPL USDC only. SOL pays network fees only. | PROD-SPEC-001 §14.7, §16 |
| C-002 | Custody and settlement run on Solana. Fast trading runs on MagicBlock Ephemeral Rollup. The user client is Next.js (browser, PWA, in-wallet browser, official Android TWA). Contracts are Anchor. The user client is not listed on an app store. | PROD-SPEC-001 §14, §16 |
| C-003 | The realized outcome is written only by committee `submit_result`, or by the platform after the report deadline. No oracle writes it. | PROD-SPEC-001 §10, §16 |
| C-004 | Protocol identity, fee rate, fee timing, report window, challenge window, committee bond, and the risk-surplus share are copied from the protocol at creation. The applicant cannot set them. | PROD-SPEC-001 §1.1 |
| C-005 | Product language for the object being created is “prediction market.” “Board” and “book” are not product nouns. | PROD-SPEC-001 §1.1 |
| C-006 | Trading close time is an absolute time locked at application. The risk auction must not remain open after that time. | PROD-SPEC-001 §1.1 |
| C-007 | A receipted fill must survive the crash of a single trading node. Replaying the fill journal restores the density. A settlement-chain checkpoint is not the definition of a fill. | PROD-SPEC-001 §16 |

---

# 4. Business Analysis

## 4.1 Business Capabilities

| ID | Capability |
|---|---|
| CAP-001 | Identity and USDC custody for a wallet |
| CAP-002 | Market application, duplicate control, and review |
| CAP-003 | Probability discovery on a locked distribution family |
| CAP-004 | Outcome-set purchase and position claim |
| CAP-005 | Tail underwriting for one market |
| CAP-006 | Accountable resolution of the realized outcome |
| CAP-007 | One-rate settlement, refund, surplus, and fees |
| CAP-008 | Listing language, region access, comments, and operations visibility |

## 4.2 Business Processes

### BP-001 Open a prediction market

1. The applicant chooses one distribution family and writes the prior, the outcome domain, the trading close time, the report-open time, the resolution rule, and a canonical English title, event, and description.
2. The applicant signs in and submits an application. The application is not a live market.
3. The reviewer rejects it, marks it duplicate, or approves it. Approval creates the market and opens trading and the risk auction together.
4. If the trading close time has already passed at approval, creation fails. The reviewer rejects or the applicant submits again with a future close time.

### BP-002 Trade

1. The trader deposits USDC and may open a bounded trading session.
2. While trading is open, the trader buys an outcome set. The cost enters trading revenue. The fee enters the fee ledger.
3. The density is rewritten by the fill. Coverage is displayed. The buy is not rejected for low coverage.
4. At the trading close time, further buys and new risk quotes stop. The density freezes.

### BP-003 Underwrite tail risk

1. From the moment trading opens until the risk lock time (at or before trading close), a Risk LP locks collateral on that one market.
2. Every valid quote joins the pool. Rank (cheapest unit premium, then earlier time) decides reward order, not whether the quote may lock.
3. At settlement, locked collateral may be drawn only if trading revenue is short of realized liability, and only up to the filled amount.

### BP-004 Resolve and settle

1. Inside the report window the committee submits the realized value. A challenge may force a vote.
2. If the window ends with no agreed result, only the platform writes the value (bond slashed) or voids (bond not slashed).
3. When the outcome is final, the product writes liability, payable capital, and one recovery rate before any winner claim.
4. Winners claim. If the market is void or resolution failed, traders are refunded the cost they paid. The recovery rate is not used.

### BP-005 Distribute surplus and fees

1. Surplus exists only when the recovery rate is 1 and trading revenue exceeds realized liability.
2. Twenty percent of surplus funds the LP cover pool first. The remainder splits to Risk LPs and the platform when risk capital participated; otherwise the remainder is platform surplus.
3. The platform may claim fees at any time, including after a void. Fees never fund the adjustment pool or the cover pool by themselves.

```mermaid
flowchart TD
    A["Application"] --> B["Review"]
    B -->|Reject or duplicate| Z["No market"]
    B -->|Approve| C["Trading open and risk auction open"]
    C --> D["Buys and risk quotes"]
    D --> E["Trading close"]
    E --> F["Report window"]
    F -->|Agreed outcome| G["Write recovery rate"]
    F -->|No agreed outcome| H["Platform writes outcome or voids"]
    H -->|Write outcome| G
    H -->|Void| I["Refund cost paid"]
    G --> J["Winner claims"]
    J --> K{"Recovery rate is 1 and surplus exists"}
    K -->|Yes| L["Cover pool, then LP and platform surplus"]
    K -->|No| M["No surplus"]
```

Diagram title: Prediction-market lifecycle.

Purpose: Show the business path from application to claim. It is not a deployment diagram.

Description: Review is the only path that opens trading. Trading close freezes the density. The recovery rate is written before winner claims. Void skips that rate and refunds cost paid.

Assumption: Platform timeout is the only path after a missed report. Trading does not reopen.

## 4.3 Business Entities

| Entity | Meaning |
|---|---|
| Prediction market | One tradable distribution for one event. Not a “board” or a “book.” |
| Distribution family | Skellam, Gaussian, lognormal, Dirichlet, or Bernoulli. Immutable after open. |
| Outcome set | The set of atoms a trader buys. A hit is membership of the realized atom in that set. |
| Share | Fill size. Ordinary face value is 1 USDC per share if it hits, before the recovery rate. |
| Density | The normalized probability distribution. Initialized from the prior, rewritten by fills, frozen at trading close. |
| Trading revenue | Contract cost paid by buyers. Fees never enter it. |
| Theoretical maximum liability | The thickest exposure during trading. Display and warning only. Not the settlement liability. |
| Settlement liability | Exposure on the realized atom after the outcome is final. |
| Recovery rate | One market-wide factor, `min(1, payable capital / settlement liability)`, written before any winner payout. |
| Payable capital | Trading revenue plus drawable risk capital plus the allocated adjustment tap. |
| Risk quote | Collateral, capacity, and premium locked by one Risk LP on one market. |
| Fee ledger | Platform trading fees. Separate from surplus and from the adjustment pool. |
| Adjustment pool | Protocol USDC that a market may draw at settlement, capped by that market’s tap. Default tap is 0. |
| Cover pool | Protocol pool funded by 20% of surplus. It reimburses Risk LPs whose cumulative risk result is negative. |
| Platform surplus | Residual surplus credited to the platform after the cover slice. |
| Committee bond | Bond locked for resolution. Slashed only when the platform writes the outcome after the deadline. |
| Application | A signed-in submission that is not a live market until review opens it. |
| Comment | A flat public note on an already indexed market. Not capital and not settlement. |

## 4.4 Business Rules

Authoritative statements, exceptions, and decision tables are BR-CPM-001. This baseline uses those identifiers.

| Topic | Rule IDs |
|---|---|
| Open, close, sells, soft solvency | BR-001, BR-002, BR-003, BR-004 |
| Price, face, and popular sets | BR-005, BR-006 |
| Recovery rate, capital stack, no arrival priority | BR-007, BR-008, BR-009 |
| Fees, surplus, cover, adjustment tap | BR-010, BR-011, BR-012 |
| Resolution clocks and bonds | BR-013, BR-014, BR-015 |
| Listing identity, duplicates, region, comments | BR-016, BR-017, BR-018, BR-019 |
| Risk capital | BR-020, BR-021 |
| Currency and fill durability | BR-022, BR-023 |

## 4.5 External Dependencies

| Dependency | Product use | Not a product use |
|---|---|---|
| User wallet | Identity, deposit, withdraw, session authorization, review signature, risk quote, committee report | Password login |
| Circle USDC on Solana | The only mint for value inside the protocol | A second stablecoin or an internal swap |
| Solana | Custody, market creation, resolution, settlement | Fast-path fill latency |
| MagicBlock Ephemeral Rollup | Fast trading path with the latency target in PRD-NFR-001 | Custody of the vault or writing the realized outcome |
| Public event sources (score, print, price, election) | Evidence the committee may cite | An automatic writer of the realized outcome |
| GeoIP | Enforce a listing’s blocked regions | Language selection or settlement |
| Browser locale | Choose an optional display translation, then fall back to English | A second canonical market |

## 4.6 Ubiquitous Language

Initial language for core business concepts. Later subsystem documents must keep these meanings. Implementation nicknames are listed so they are not reused as product nouns.

| Term | Definition | Do not call it |
|---|---|---|
| Prediction market | The product object that traders buy and that review opens | Board, book |
| Open the prediction market | The market exists, the lobby shows it, and traders may fill | Listing, opening the book |
| Open the risk auction | Risk LPs may lock quotes for that market | Opening the risk book |
| Prior | The density at creation, before any fill | A price target |
| Fill | An accepted buy of an outcome set | A sell, a withdrawal |
| Face | 1 USDC per ordinary hitting share, before the recovery rate | `1 / probability` |
| Coverage | A trading-period display of how payable capital compares with theoretical maximum liability | The settlement recovery rate |
| Trading close | The absolute time after which buys and new risk quotes stop | Kickoff, the report deadline |
| Report window | The half-open interval in which the committee may submit the outcome. Default length 24 hours. Starts at or after trading close. | Trading hours |
| Realized outcome | The value written by the committee or by platform timeout | An oracle update, “which line won” |
| Hit | The realized atom belongs to the trader’s outcome set | A cash multiple |
| Recovery rate | The single settlement factor applied to every hitting share | Coverage, a per-ticket ratio, arrival rank |
| Cost paid | What the buyer paid to open the position. The void refund returns this, not a live mark-to-market. | Face |
| Soft solvency | Do not reject a payable buy because theoretical maximum liability is high. Settle on realized liability. | A solvency reject |
| Users first | Winner payout is decided before surplus or premium. If the recovery rate is below 1, surplus is zero. | Loss socialization by arrival time |

---

# 5. Product Functional Requirements

## 5.1 Feature Inventory

| Feature | Requirements | Priority |
|---|---|---|
| Wallet, deposit, session | PRD-FR-001, PRD-FR-002, PRD-FR-003 | Must Have |
| Apply and review | PRD-FR-004, PRD-FR-005, PRD-FR-006 | Must Have |
| Density and families | PRD-FR-007, PRD-FR-008 | Must Have |
| Trading | PRD-FR-009, PRD-FR-010, PRD-FR-011, PRD-FR-012, PRD-FR-013, PRD-FR-014 | Must Have |
| Risk capital | PRD-FR-015 | Must Have |
| Resolution | PRD-FR-016, PRD-FR-017 | Must Have |
| Settlement and refund | PRD-FR-018, PRD-FR-019, PRD-FR-020 | Must Have |
| Fees, surplus, adjustment | PRD-FR-021, PRD-FR-022, PRD-FR-023 | Must Have |
| USDC only | PRD-FR-024 | Must Have |
| Region, comments, portfolio, durability, operations | PRD-FR-025, PRD-FR-026, PRD-FR-027, PRD-FR-028, PRD-FR-029 | Must Have |
| Optional translation and cover image | PRD-FR-030 | Could Have |

## 5.2 Functional Requirements

### PRD-FR-001: Wallet identity

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §14.5; CAP-001

**Description:**

The product MUST identify a person by wallet public key. The product MUST NOT offer a username and password account.

**Business Rationale:**

Custody, trading authority, and resolution signatures are the same key the person already controls.

**Actors:**

- Trader
- Applicant
- Reviewer
- Risk LP
- Committee member
- Platform operator

**Preconditions:**

The person has a wallet that can sign.

**Main Behavior:**

1. The person connects a wallet.
2. The person signs in (SIWS) to establish a query session.
3. Subsequent product actions attribute to that public key.

**Alternative Behavior:**

Disconnecting the wallet ends the local session. It does not revoke an on-chain trading session. Revocation is PRD-FR-003.

**Postconditions:**

The signed-in key is the author of applications, comments, and other attributed actions.

**Acceptance Criteria:**

- [ ] PAC-FR-001. A password account cannot be created.
- [ ] PAC-FR-001. Disconnect does not equal session revocation.

### PRD-FR-002: Deposit and withdraw USDC

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §14.5, §14.7; BR-022

**Description:**

The product MUST accept deposits and withdrawals of Circle USDC only. A fill MUST debit confirmed available balance inside the protocol vault. The product MUST NOT debit an unconfirmed wallet balance, and MUST NOT accept another mint.

**Business Rationale:**

Settlement liability and payable capital must share one unit. Any other mint would put exchange-rate noise into the recovery rate.

**Actors:**

- Trader
- Risk LP

**Preconditions:**

The wallet holds Circle USDC. The person signs with the main wallet.

**Main Behavior:**

1. The person deposits USDC into the protocol vault.
2. Available balance increases only after the deposit is confirmed.
3. The person withdraws free balance with the main wallet.

**Alternative Behavior:**

A deposit of any other mint is rejected. If the wallet holds only SOL or other tokens, the person swaps outside the product and then deposits. The product does not swap.

**Postconditions:**

Vault available balance is the only balance a fill may spend.

**Acceptance Criteria:**

- [ ] PAC-FR-002. Non-USDC deposits are rejected.
- [ ] PAC-FR-002. A fill cannot spend funds that are not confirmed available.

### PRD-FR-003: Bounded trading session

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §14.5

**Description:**

The product MUST let the main wallet authorize a trading session limited by time and size. In-market buys during that session MUST NOT require a new main-wallet prompt. Withdraw, market creation, risk quotes, and committee reports MUST require the main wallet. The person MUST be able to revoke the session. Revoke MUST be distinct from disconnect.

**Business Rationale:**

Repeated prompts make interval trading unusable. An unbounded or irrevocable session would expose the vault.

**Actors:**

- Trader

**Preconditions:**

PRD-FR-001 and a confirmed deposit if the person intends to buy.

**Main Behavior:**

1. The main wallet authorizes a session with a time bound and a size bound.
2. Buys inside those bounds no longer prompt the main wallet.
3. The person may revoke the session at any time.

**Alternative Behavior:**

If the session is lost, loss cannot exceed the authorized size and term. Withdrawal rights stay with the main wallet. After expiry, buys require a new authorization.

**Postconditions:**

A revoked or expired session cannot place a buy.

**Acceptance Criteria:**

- [ ] PAC-FR-003. Revoke stops further session buys.
- [ ] PAC-FR-003. Withdraw and resolution still require the main wallet.

### PRD-FR-004: Apply to create a prediction market

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §1.1, §1.2; BR-016

**Description:**

Any signed-in wallet MUST be able to submit a market application. The application MUST lock an absolute trading close time and a report-open time at or after that close. It MUST include one distribution family, a prior, the outcome domain, a resolution rule, and canonical English title, event, and description. The application MUST NOT itself open trading. The applicant MUST NOT sign market creation.

**Business Rationale:**

Anyone may propose an event. Opening trading is a review decision because the English identity must be good enough to settle.

**Actors:**

- Applicant

**Preconditions:**

PRD-FR-001. English title, event, and description identify the outcome. `report_open_ts` is greater than or equal to `close_ts`.

**Main Behavior:**

1. The applicant completes the listing ticket.
2. The product stores an application in pending review.
3. The lobby does not show it as tradable.

**Alternative Behavior:**

If English is missing or too thin to identify the outcome, review must not open the market. Optional locale strings and an optional cover image may be attached (PRD-FR-030). Comments are not collected on the application.

**Postconditions:**

A pending application exists. No trader can fill it.

**Acceptance Criteria:**

- [ ] PAC-FR-004. Submit does not create a tradable market.
- [ ] PAC-FR-004. The applicant cannot complete creation alone.

### PRD-FR-005: Review opens trading and the risk auction

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §1.1; BR-001

**Description:**

The reviewer MUST be able to approve, reject, or mark duplicate. Approve MUST create the prediction market, show it in the lobby, and open the risk auction at the same time. The reviewer wallet signs creation. Protocol fee, platform identity, report window, challenge window, committee bond, and risk-surplus share MUST be copied from the protocol. The applicant MUST NOT choose them. A market whose platform identity is not the official protocol MUST NOT appear as a live market.

**Business Rationale:**

Trading and tail underwriting start together. Protocol economics must not vary by applicant.

**Actors:**

- Reviewer
- Platform protocol

**Preconditions:**

A pending application. Current time is before the locked trading close. Canonical English identifies the outcome. Committee bond is greater than zero.

**Main Behavior:**

1. The reviewer confirms or edits region blocks.
2. The reviewer approves. Creation succeeds.
3. Status becomes open. Traders may buy. Risk LPs may quote.

**Alternative Behavior:**

If current time is already at or after trading close, creation fails. The reviewer rejects or the applicant resubmits. Rejected applications never become markets. If creation landed but opening did not finish, the reviewer can continue opening. The review screen is not a vault withdrawal.

**Postconditions:**

An approved market is tradable and its risk auction is open, or the application remains unopened.

**Acceptance Criteria:**

- [ ] PAC-FR-005. Approve opens both trading and the risk auction.
- [ ] PAC-FR-005. A non-official platform identity is not listed as live.
- [ ] PAC-FR-005. Approval at or after trading close does not open the market.

### PRD-FR-006: One market per event

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §1.1; BR-017

**Description:**

The product MUST refuse a second application that covers the same event. The duplicate key is distribution family plus normalized canonical English title plus trading event. A translation MUST NOT create a second market. If another row is pending review or open, submit returns a conflict. The reviewer MAY reject an application as duplicate.

**Business Rationale:**

Two markets on one event would split trading revenue and liability for the same outcome.

**Actors:**

- Applicant
- Reviewer

**Preconditions:**

An existing pending or open application with the same duplicate key.

**Main Behavior:**

1. The applicant submits a matching key.
2. The product rejects the submit as a conflict.

**Alternative Behavior:**

A different family, or a genuinely different canonical event, is not a duplicate. Locale strings do not change the key.

**Postconditions:**

At most one pending or open market exists for that key.

**Acceptance Criteria:**

- [ ] PAC-FR-006. A translated title does not bypass the duplicate check.
- [ ] PAC-FR-006. A conflicting submit does not create a second application.

### PRD-FR-007: Lock the distribution family

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §1.2, §4, §16

**Description:**

The product MUST support exactly these families, and MUST lock the chosen family at creation: Skellam for one score event per match; Gaussian for a one-dimensional print; lognormal for a same-day positive price; Dirichlet for an election winner, a top-N ranking, or a vote share; Bernoulli for a deadline yes or no. The family MUST NOT be swapped later. Football 1X2, handicap, and totals MUST be contracts on the one Skellam market, not separate markets.

**Business Rationale:**

The prior, the atoms, and the reported value only make sense inside one family.

**Actors:**

- Applicant
- Trader

**Preconditions:**

PRD-FR-004.

**Main Behavior:**

1. The applicant selects one family and its prior.
2. Creation stores that family.
3. Buys and the reported value use that family’s atoms.

**Alternative Behavior:**

A Bernoulli market may be halted before trading close. That halt does not settle YES early and does not reopen trading after close. See BR-014.

**Postconditions:**

The live market has one immutable family.

**Acceptance Criteria:**

- [ ] PAC-FR-007. Each family can be opened and traded on its own atom type.
- [ ] PAC-FR-007. A second football market is not required to express 1X2 on the same match.

### PRD-FR-008: Initialize and rewrite the density

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §1, §4; BR-005

**Description:**

At creation the product MUST set the density to the prior. Each buy MUST update market state so that the bought set’s probability rises and the density is renormalized. The density MUST stay non-negative and MUST sum to 1. After trading close the density MUST freeze. The committee MUST NOT rewrite it.

**Business Rationale:**

The quoted price is probability. A rewrite by the reporter would change the bargain after trading stopped.

**Actors:**

- Trader
- Committee member

**Preconditions:**

An open market. The prior is a valid density for the family.

**Main Behavior:**

1. Before any buy, price equals the prior.
2. A buy increases probability on the bought set and decreases it elsewhere so the total remains 1.
3. At trading close, further rewrites stop.

**Alternative Behavior:**

A void or a refund does not resume trading and does not reopen the density.

**Postconditions:**

While trading is open, the density is a probability distribution. After close, it is unchanged by the report.

**Acceptance Criteria:**

- [ ] PAC-FR-008. Mass across the domain equals 1 after every accepted buy.
- [ ] PAC-FR-008. A report does not change the frozen density.

### PRD-FR-009: Buy probability; face value is 1

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §1.2.2; BR-005

**Description:**

The product MUST price an outcome set at its current probability mass. One ordinary share MUST cost that probability for an infinitesimal buy, and MUST pay 1 USDC of face if it hits and the recovery rate is 1. The product MUST NOT define share size as `1 / probability`.

**Business Rationale:**

Traders otherwise confuse the cash multiple with the claim. The multiple is about `1 / probability` only as a ratio of face to a small cost, not as the share.

**Actors:**

- Trader

**Preconditions:**

Trading is open. The trader’s available USDC covers contract cost and any fill-time fee.

**Main Behavior:**

1. The trader chooses a set and a share size.
2. The product charges contract cost into trading revenue.
3. The position’s face equals the share size.

**Alternative Behavior:**

If available balance is insufficient, the buy is rejected. That rejection is for funds the trader must pay now, not for coverage (PRD-FR-013).

**Postconditions:**

The trader holds shares on the frozen atom set that the interval mapped to.

**Acceptance Criteria:**

- [ ] PAC-FR-009. A hit at recovery rate 1 pays face equal to shares, in USDC.
- [ ] PAC-FR-009. The pre-trade ticket shows cost, hit payoff, and miss payoff.

### PRD-FR-010: Popular sets become more expensive

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §1.2.4; BR-006

**Description:**

The product MUST raise the marginal price of an outcome set as buys add probability to that set or to an overlapping set. The increase MUST be caused by the fill, not by clock time and not by a separate popularity fee. A disjoint set MAY become cheaper as mass moves away. Coverage MUST NOT rewrite the price.

**Business Rationale:**

This is how the density discovers probability. A time-based markup would charge people for waiting rather than for concentration of belief.

**Actors:**

- Trader

**Preconditions:**

Trading is open.

**Main Behavior:**

1. A first small buy trades near the current probability.
2. After it fills, the next buy of the same or an overlapping set pays a strictly higher marginal price.

**Alternative Behavior:**

None for sells. Sells are closed (PRD-FR-011), so the product does not offer a live unwind that pushes the price back down.

**Postconditions:**

The density matches the fills. Price remains probability mass.

**Acceptance Criteria:**

- [ ] PAC-FR-010. Two successive buys of the same set show a higher marginal price on the second.
- [ ] PAC-FR-010. An unchanged clock, with no fill, does not by itself raise the price.

### PRD-FR-011: Sells are closed

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §1.1, §16; BR-002; A-002

**Description:**

The product MUST reject an unwind at the live price. A position remains until a settlement claim or until a void or failed resolution refunds cost paid. The refund MUST be cost paid, not live-price proceeds.

**Business Rationale:**

A live unwind can pay more or less than cost and would reopen a second trading model. The locked product rule is to hold until settlement or refund.

**Actors:**

- Trader

**Preconditions:**

The trader holds a position, or attempts a sell.

**Main Behavior:**

1. A sell request is rejected.
2. The trade ticket shows that sells are closed.
3. The position remains.

**Alternative Behavior:**

Void and failed resolution refund cost paid (PRD-FR-020). That path is not a sell.

**Postconditions:**

No live-price sell changes the density or the trader’s cash.

**Acceptance Criteria:**

- [ ] PAC-FR-011. A sell is rejected while trading is open and after close.
- [ ] PAC-FR-011. A void returns cost paid.

### PRD-FR-012: Trading close stops both markets

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §1.1; BR-003

**Description:**

When current time reaches trading close, the product MUST stop prediction fills and MUST stop new risk quotes and auction fills. Already locked risk capital stays locked until settlement or void. The risk lock time MAY be earlier than trading close and MUST NOT be later. The default is to lock risk at trading close. Kickoff, a live score, a committee report, and an early void MUST NOT reopen trading.

**Business Rationale:**

After the event clock, both probability and tail capital must stop moving so the frozen density and locked collateral are the settlement inputs.

**Actors:**

- Trader
- Risk LP

**Preconditions:**

A live market with a locked close time.

**Main Behavior:**

1. At close, buys are rejected.
2. New risk quotes are rejected.
3. The density stays at its last value.

**Alternative Behavior:**

A risk lock earlier than close stops only the auction. Buys continue until trading close.

**Postconditions:**

No new fill and no new risk capital after their respective stop times.

**Acceptance Criteria:**

- [ ] PAC-FR-012. A buy at or after close is rejected.
- [ ] PAC-FR-012. A risk quote after close is rejected.
- [ ] PAC-FR-012. A quote after an earlier risk lock, but before close, is rejected, while a buy in that interval is still accepted.

### PRD-FR-013: Soft solvency

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §1.1, §7; BR-004

**Description:**

The product MUST NOT reject a buy, and MUST NOT force-liquidate a position, because theoretical maximum liability exceeds locked capital. Settlement MUST use liability on the realized atom, not the trading-period maximum.

**Business Rationale:**

The trading-period maximum is usually not the outcome that occurs. Rejecting on that maximum caps the market without protecting the realized payout.

**Actors:**

- Trader

**Preconditions:**

The trader can pay the contract cost and fee. Coverage may be below the theoretical maximum.

**Main Behavior:**

1. The buy fills.
2. Exposure and the theoretical maximum update.
3. Settlement later uses only the realized atom.

**Alternative Behavior:**

Insufficient available USDC still rejects the buy (PRD-FR-009).

**Postconditions:**

The position exists even if coverage is below 1.

**Acceptance Criteria:**

- [ ] PAC-FR-013. A fully funded buy succeeds when theoretical maximum liability already exceeds locked capital.
- [ ] PAC-FR-013. No position is liquidated during trading for coverage.

### PRD-FR-014: Coverage is display only

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §8.8, §16

**Description:**

While trading, the product MUST show coverage, including a strong warning when coverage is low. That display MUST NOT change the quoted price and MUST NOT be stored as the settlement recovery rate.

**Business Rationale:**

Traders should see tail risk. They must not confuse a warning with either the price or the final payout factor.

**Actors:**

- Trader
- Risk LP

**Preconditions:**

A market is open for trading.

**Main Behavior:**

1. The ticket shows coverage.
2. Low coverage warns and still allows the buy.

**Alternative Behavior:**

After the recovery rate is written, the public result shows that rate, liability, and payable capital. Those figures are settlement facts, not the trading warning.

**Postconditions:**

Price remains probability. The warning remains a warning.

**Acceptance Criteria:**

- [ ] PAC-FR-014. Low coverage warns and does not reject.
- [ ] PAC-FR-014. The trading warning value is not reused as the settlement recovery rate.

### PRD-FR-015: Underwrite one market in one pool

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §3.3, §6; BR-020, BR-021

**Description:**

A Risk LP MUST lock collateral on a single prediction market. Capacity that is not fully collateralized MUST NOT count as drawable capital. Every valid quote (at least the listing minimum, collateral locked, at most 64 quotes on that market) MUST join one pool. There MUST NOT be an attachment tower or a concentration cap that blocks a later quote. Rank by lowest unit premium, then earlier time, MUST apply to reward, not to admission. One collateral unit MUST NOT underwrite two markets. Later fills MUST NOT increase an already locked collateral amount. The LP’s loss on a draw MUST NOT exceed that locked amount.

**Business Rationale:**

Tail risk is priced per event. Unlocked promises must not inflate payable capital.

**Actors:**

- Risk LP

**Preconditions:**

The risk auction is open. The LP has USDC. The quote meets the minimum size.

**Main Behavior:**

1. The LP submits capacity, premium, and collateral and locks collateral.
2. The quote counts toward risk capital.
3. At settlement the quote may be drawn only up to filled collateral, and only after trading revenue.

**Alternative Behavior:**

A dust quote is rejected. A quote after risk lock or trading close is rejected (PRD-FR-012). On void, collateral unlocks and is not drawn.

**Postconditions:**

Drawable risk capital equals the sum of filled, locked quotes. Unused collateral can be unlocked after settlement or void.

**Acceptance Criteria:**

- [ ] PAC-FR-015. A second market cannot be covered by the same locked unit.
- [ ] PAC-FR-015. An under-collateralized size is excluded from drawable capital.
- [ ] PAC-FR-015. Draw on one quote stops at its locked amount.

### PRD-FR-016: Committee writes the realized outcome

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §10; BR-013

**Description:**

The product MUST require an on-chain submission of the realized outcome. The reporter MUST be a committee member or an authorized reporter using the same submission. The payload MUST be the settlement value for the family: a score pair, an official print, a winner or top-N or shares, a price scalar, or yes/no. The product MUST NOT accept “this line won” as the report. An optional evidence hash MAY be stored and MUST NOT be parsed as the outcome. External pages and feeds MUST NOT write the outcome.

**Business Rationale:**

The outcome exists off the product. Someone accountable must submit it. A feed that writes directly is an unaudited second settlement channel.

**Actors:**

- Committee member
- Authorized reporter

**Preconditions:**

Trading has closed. Current time is inside the report window. `report_open_ts` was required at creation and is at or after trading close. The report window length defaults to 86400 seconds.

**Main Behavior:**

1. The reporter submits the value inside the window.
2. The value is a proposal until the challenge window ends or a vote passes.
3. The density is unchanged.

**Alternative Behavior:**

Before trading close, a halted market MAY be voided by the committee (BR-014). After trading close the committee MUST NOT void. A Bernoulli halt MUST NOT settle YES.

**Postconditions:**

A proposal exists, or the market is voided before close. No payout occurs before finalization.

**Acceptance Criteria:**

- [ ] PAC-FR-016. A feed update without a committee submission does not settle.
- [ ] PAC-FR-016. A line-result report is rejected; the family value is required.
- [ ] PAC-FR-016. Submission before report-open is rejected.

### PRD-FR-017: Challenge, vote, and platform timeout

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §10.3, §10.5; BR-014, BR-015; A-003

**Description:**

After a proposal, the product MUST allow a challenge that posts a bond and opens a vote. If nobody challenges before the challenge window ends, the proposal finalizes. If a vote ends with neither side at the required threshold, the product MUST wait for the platform. It MUST NOT auto-extend the window and MUST NOT automatically mark resolution failed. After the report deadline with no agreed result, only the platform MAY write the outcome, which slashes the committee bond, or void, which does not slash the bond.

**Business Rationale:**

Optimistic reporting stays fast. A missed or unresolved report still has one accountable decision, not a silent refund or a silent extension.

**Actors:**

- Committee member
- Platform operator

**Preconditions:**

A market has entered the report window, or the deadline has passed with no agreed result. Committee bond was greater than zero at creation.

**Main Behavior:**

1. No challenge: finalize the proposal.
2. Challenge: vote.
3. Threshold met: finalize that value.
4. Deadline missed or vote unresolved: only the platform acts.

**Alternative Behavior:**

A timely committee finalization or a permitted void does not slash the bond. Platform void refunds cost paid and may release the bond. Platform submission then follows ordinary settlement.

**Postconditions:**

The market has a final outcome, is void, or is still waiting for the platform. It is not silently extended.

**Acceptance Criteria:**

- [ ] PAC-FR-017. No challenge through the window finalizes the proposal.
- [ ] PAC-FR-017. A missed deadline does not refund by itself and does not extend by itself.
- [ ] PAC-FR-017. Platform submission slashes the bond. Platform void does not.

### PRD-FR-018: Write one recovery rate before any payout

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §1.2.1; BR-007, BR-008

**Description:**

After the outcome is final, the product MUST lock settlement liability as exposure on the realized atom, then lock payable capital, then write one recovery rate, before any winner claim or risk draw. Liability MUST be zero-safe: if no face sits on the realized atom, the rate is 1. Payable capital MUST equal trading revenue plus drawable risk capital plus the adjustment allocation. The adjustment allocation MUST be 0 when trading revenue already covers liability. Otherwise it MUST be the minimum of the leftover after risk capital, the listing tap, and the pool balance. The listing tap MUST default to 0. The rate MUST be `min(1, payable capital / liability)`.

**Business Rationale:**

Claims that race before the rate exists would pay the first wallets in full and haircut the rest.

**Actors:**

- Platform settlement
- Trader
- Risk LP

**Preconditions:**

The realized outcome is final. The market is not void and not an explicit failed resolution.

**Main Behavior:**

1. Lock liability on the realized atom.
2. Lock trading revenue without first subtracting premium.
3. Lock drawable risk capital.
4. Allocate the adjustment tap by the rule above.
5. Write one rate.

**Alternative Behavior:**

Void and failed resolution skip this computation (PRD-FR-020).

**Postconditions:**

The rate is public. Winner claims before this step are rejected.

**Acceptance Criteria:**

- [ ] PAC-FR-018. A claim before the rate is written is rejected.
- [ ] PAC-FR-018. Liability is the realized atom, not the trading-period maximum.
- [ ] PAC-FR-018. A default tap of 0 allocates no adjustment funds unless a tap was set and the pool can pay.

### PRD-FR-019: Same rate for every winner

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §8.4; BR-009

**Description:**

Every hitting share MUST be paid `floor(recovery rate × face)` USDC. A miss MUST pay 0. The product MUST NOT pay a higher rate to earlier traders. When payable capital covers liability, the rate is 1 even if risk capital or the adjustment tap was drawn. When it does not, every winner takes the same ratio.

**Business Rationale:**

The claim is a share of the realized outcome, not a place in a queue.

**Actors:**

- Trader

**Preconditions:**

PRD-FR-018 has written the rate. The trader holds a position.

**Main Behavior:**

1. The trader claims from the portfolio.
2. A hit pays the floored product of rate and face.
3. A miss pays nothing.

**Alternative Behavior:**

Two winners on the same market, one early and one late, receive the same rate.

**Postconditions:**

The sum of actual payouts does not exceed payable capital.

**Acceptance Criteria:**

- [ ] PAC-FR-019. Two hitting positions receive the same rate.
- [ ] PAC-FR-019. A miss pays 0.
- [ ] PAC-FR-019. Total winner payout does not exceed payable capital.

### PRD-FR-020: Void and failed resolution refund cost paid

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §1.2.1, §10.5; BR-014

**Description:**

On void, and on an explicit failed resolution, the product MUST refund each buyer the cost paid. It MUST NOT compute a recovery rate. It MUST unlock unused risk collateral and MUST NOT draw it. Fill-time fees already accrued MUST remain platform fees.

**Business Rationale:**

There is no realized outcome to pay. Returning cost paid is the bargain. Returning a mark-to-market would invent a price the product does not trade.

**Actors:**

- Trader
- Risk LP
- Committee member
- Platform operator

**Preconditions:**

A permitted void, or an explicit failed resolution.

**Main Behavior:**

1. The market is void or failed.
2. Traders claim a refund of cost paid.
3. Risk collateral unlocks.

**Alternative Behavior:**

A committee void after trading close is rejected. A platform void after the deadline is allowed and does not slash.

**Postconditions:**

No recovery rate is published for payout. Surplus for this market is zero.

**Acceptance Criteria:**

- [ ] PAC-FR-020. Refund equals cost paid, including when the live probability has moved.
- [ ] PAC-FR-020. Risk collateral is not drawn.
- [ ] PAC-FR-020. No recovery rate is required to refund.

### PRD-FR-021: Fees belong only to the platform

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §1.2.7; BR-010

**Description:**

The product MUST lock a fee rate and a fee timing at creation from the protocol. Default timing MUST charge the fee on the buy: the buyer pays contract cost plus fee, and the fee accrues on the fee ledger. Claim timing MUST charge the fee only on a winning claim, as a fraction of the payout, and MUST charge zero on a miss or a void. Only the protocol platform MAY claim fees, at any time, including after a void. Fees MUST NOT enter trading revenue, payable capital, the adjustment pool, platform surplus, or the cover pool.

**Business Rationale:**

Fees are compensation for operating the protocol. Mixing them into payout capital would make the recovery rate depend on operator withdrawals.

**Actors:**

- Trader
- Platform operator

**Preconditions:**

A created market with protocol fee parameters.

**Main Behavior:**

1. A fill or a winning claim accrues the fee according to timing.
2. The platform claims the fee ledger into the platform vault.

**Alternative Behavior:**

An applicant, reviewer, trader, or Risk LP claim of the fee ledger is rejected.

**Postconditions:**

Claimed fees are platform funds. They are not an automatic top-up of the adjustment pool.

**Acceptance Criteria:**

- [ ] PAC-FR-021. Fill-time fees remain claimable after a haircut and after a void.
- [ ] PAC-FR-021. Fees are absent from payable capital.
- [ ] PAC-FR-021. A non-platform caller cannot claim fees.

### PRD-FR-022: Surplus split

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §1.2.1, §6.0, §9; BR-011

**Description:**

Surplus MUST exist only when the recovery rate is 1 and trading revenue exceeds settlement liability. The product MUST first assign 20% of surplus to the LP cover pool. Of the remainder, if drawable risk capital for this market is zero, all of it is platform surplus. If risk capital participated, the Risk LP share and the platform share are the protocol parameters locked at creation. The product default is 70% of the remainder to quotes in rank order until each has received at most its premium or the pot is gone, and 30% of the remainder as platform surplus. The cover pool MUST reimburse cumulative uncovered risk losses, not the losers of this single market only, and only when the platform signs the cover claim. When the recovery rate is below 1, surplus MUST be zero.

**Business Rationale:**

Users are paid in full before any profit share. The cover pool is insurance across markets for underwriters who actually lost, funded only by markets that paid winners in full.

**Actors:**

- Risk LP
- Platform operator

**Preconditions:**

The recovery rate has been written.

**Main Behavior:**

1. If the rate is below 1, no surplus is allocated.
2. If the rate is 1 and surplus is positive, take the 20% cover slice, then split the remainder as above.

**Alternative Behavior:**

The quoted premium is not a separate escrow and is not subtracted from trading revenue before the recovery rate is computed. It is only the cap on one quote’s share of the Risk LP surplus pot. That pot exists only when the rate is 1 and trading revenue exceeds liability, so no draw happened. When liability exceeds trading revenue, surplus is zero and the quoted premium pays zero. No other ledger is drawn to make the quoted premium whole.

**Postconditions:**

Cover funds, LP surplus, and platform surplus are on separate ledgers. None of them pay winners.

**Acceptance Criteria:**

- [ ] PAC-FR-022. A short market allocates no surplus and no cover slice.
- [ ] PAC-FR-022. A full-payout market with surplus moves 20% to the cover pool first.
- [ ] PAC-FR-022. With no risk capital, the remainder is platform surplus.
- [ ] PAC-NUM-009. When liability exceeds trading revenue, the quoted premium pays zero.

### PRD-FR-023: Capped adjustment pool

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §1.1, §1.2.1; BR-012

**Description:**

The product MUST keep one protocol adjustment pool, funded only by an explicit platform deposit. Fees and platform surplus MUST NOT sweep into it. A market MAY set a tap, default 0. At settlement, if liability exceeds trading revenue, the market MUST draw no more than the leftover after risk capital, the tap, and the pool balance. The pool is not a percentage of liability and is not an unlimited guarantee. Two markets settling together share whatever cash remains; there is no reserved slice beyond each tap.

**Business Rationale:**

An uncapped guarantee would hide shortfall inside an implicit sponsor. A tap makes the sponsor’s limit visible before settlement.

**Actors:**

- Platform operator

**Preconditions:**

The pool contains only funds explicitly deposited.

**Main Behavior:**

1. The platform may deposit into the pool.
2. Settlement draws at most the allocation in PRD-FR-018.
3. If liability is already covered by trading revenue, the pool is not touched.

**Alternative Behavior:**

A missing tap or an empty pool allocates zero.

**Postconditions:**

The pool balance falls only by the allocation actually drawn.

**Acceptance Criteria:**

- [ ] PAC-FR-023. Fees do not increase the pool.
- [ ] PAC-FR-023. Draw is capped by tap and by pool balance.
- [ ] PAC-FR-023. A market whose trading revenue covers liability draws zero.

### PRD-FR-024: USDC is the only value unit

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §14.7; BR-022

**Description:**

Contract cost, fees, vault balance, risk collateral, premium, liability, payable capital, payout, and surplus MUST be priced and transferred only in Circle USDC. The product MUST NOT accept SOL as margin, MUST NOT swap inside the vault, and MUST NOT consult an exchange-rate oracle for custody.

**Business Rationale:**

The recovery rate is a ratio of two amounts. Those amounts must be the same asset.

**Actors:**

- Trader
- Risk LP
- Platform operator

**Preconditions:**

The official USDC mint is configured.

**Main Behavior:**

1. Deposits of the official mint succeed.
2. Payouts send that mint.

**Alternative Behavior:**

Any other token account is rejected.

**Postconditions:**

Every ledger in the capital stack is USDC.

**Acceptance Criteria:**

- [ ] PAC-FR-024. SOL cannot be deposited as trading balance.
- [ ] PAC-FR-024. Payout transfers are USDC.

### PRD-FR-025: Region block

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §1.1; BR-018

**Description:**

A listing MAY lock blocked countries or regions (ISO 3166-1 alpha-2, and an optional subdivision). The product MUST enforce the block from the client region on the lobby, market information, quotes, trading, the auction, and comments. A visitor classified into a blocked region MUST NOT see the market as tradable. The reviewer MAY add or confirm the list at review. The block MUST NOT change settlement math and MUST NOT select language. If the product cannot classify the client region, the default MUST be to allow access. An operator MAY turn on fail-closed; then an unclassified client MUST be blocked on every listing whose block list is not empty, and MUST still be allowed on a listing whose block list is empty.

**Business Rationale:**

Access policy is separate from the bargain being traded.

**Actors:**

- Visitor
- Reviewer

**Preconditions:**

The listing has a block list, which may be empty.

**Main Behavior:**

1. A visitor from a blocked region requests the market.
2. The product hides or forbids the tradable view.

**Alternative Behavior:**

An empty list blocks nobody, including a client whose region cannot be classified. A person classified outside the list can trade if the other preconditions hold. An unclassified client is allowed unless fail-closed is on and the list is not empty.

**Postconditions:**

Settlement records do not depend on the visitor’s region.

**Acceptance Criteria:**

- [ ] PAC-FR-025. A blocked IP cannot trade, quote, or comment on that market.
- [ ] PAC-FR-025. The same market remains tradable from an unblocked IP.
- [ ] PAC-FR-025. An unclassified client is allowed by default, and is blocked only when fail-closed is on and the list is not empty.

### PRD-FR-026: Comments on a live market

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §1.1, §14.6; BR-019

**Description:**

Comments MUST exist only on an already indexed prediction market. The create flow MUST NOT collect them. A connected wallet posts as its public key. Sign-in is not required beyond the wallet identity used for the post. The thread MUST be a flat list. It MUST NOT be nested, MUST NOT be on the settlement path, and MUST NOT affect capital. An unknown market MUST return not found. The product MUST NOT treat comment text as settlement text.

**Business Rationale:**

Discussion is public color. It must not become a second outcome or a capital account.

**Actors:**

- Trader
- Any connected wallet

**Preconditions:**

The market is indexed.

**Main Behavior:**

1. The person opens the live market.
2. The person posts a comment attributed to the wallet.
3. The comment appears in a flat thread.

**Alternative Behavior:**

A post against an unknown or unindexed market fails. A region-blocked visitor cannot comment (PRD-FR-025).

**Postconditions:**

The comment is readable. Balances, density, and the outcome are unchanged.

**Acceptance Criteria:**

- [ ] PAC-FR-026. The application form has no comment field.
- [ ] PAC-FR-026. A comment does not change face, fees, or the recovery rate.

### PRD-FR-027: Portfolio and public result

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §14.6

**Description:**

The trader MUST have a portfolio that shows confirmed available and free USDC, deposits and withdrawals, fills identified by market name, and settlement tickets for a claim or a refund. Claims MUST use the product’s fill record. They MUST NOT depend on this browser’s local storage for the share size. After settlement the market page MUST show the public outcome, recovery rate, liability, and payable capital. The lobby MUST list indexed markets by market name and MUST support search and paging.

**Business Rationale:**

A local-only ticket would lose the claim when the browser is cleared, and a public key without a name is not a market the trader can recognize.

**Actors:**

- Trader

**Preconditions:**

The person has a wallet. Markets may or may not have fills.

**Main Behavior:**

1. The lobby shows market names.
2. The portfolio lists that person’s fills by name.
3. After the rate is written, the person claims from the settlement ticket.

**Alternative Behavior:**

An empty portfolio shows no fills and still allows deposit and withdraw.

**Postconditions:**

A claim submitted from another browser for the same wallet still uses the same fill record.

**Acceptance Criteria:**

- [ ] PAC-FR-027. Lobby rows use the market name.
- [ ] PAC-FR-027. Clearing site data in the browser does not erase the claimable position.

### PRD-FR-028: A receipted fill survives a single-node crash

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §16; BR-023

**Description:**

Once a fill is receipted, the product MUST NOT drop it because one trading node crashes. The density MUST be recoverable by replaying the fill journal. A checkpoint on the settlement chain MUST NOT be the criterion that decides whether the fill exists.

**Business Rationale:**

Traders fund fills immediately. Losing a receipted fill, or defining it only after a slow checkpoint, breaks the bargain.

**Actors:**

- Trader

**Preconditions:**

A buy has been receipted.

**Main Behavior:**

1. The node that accepted the fill crashes.
2. Replay restores the fill and the density.

**Alternative Behavior:**

A buy that was never receipted is not a position.

**Postconditions:**

The trader’s shares and the density match the journal.

**Acceptance Criteria:**

- [ ] PAC-FR-028. After a single trading-node crash, a receipted fill is still a position.
- [ ] PAC-FR-028. The position does not depend on waiting for a settlement-chain checkpoint.

### PRD-FR-029: Operations visibility without custody

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §14.6

**Description:**

The operations screen MUST show index lag, coverage, vault identity, adjustment-pool balance, cover-pool balance and its claim window, keeper heartbeat, and per-market adjustment taps by market name. It MUST NOT withdraw the vault. Keeper actions that close, checkpoint, or alert MUST run through the keeper interface, not through that screen.

**Business Rationale:**

Operators need to see whether the market is healthy. A browser session must not be a custody key.

**Actors:**

- Operator
- Keeper

**Preconditions:**

The protocol is running.

**Main Behavior:**

1. The operator opens the operations screen.
2. The screen shows the read-only figures.
3. A withdraw control is absent.

**Alternative Behavior:**

Keeper close and checkpoint run on the keeper interface.

**Postconditions:**

Using the operations screen does not move USDC.

**Acceptance Criteria:**

- [ ] PAC-FR-029. The operations screen cannot withdraw.
- [ ] PAC-FR-029. Index lag, pool balances, and keeper heartbeat are visible.

### PRD-FR-030: Optional display translation and cover image

**Priority:** Could Have
**Status:** Specified
**Source:** PROD-SPEC-001 §1.2.5, §14.6

**Description:**

The product MAY store optional locale strings (BCP-47) for title, event, and description, and MAY store an optional cover image as listing metadata. Display MUST prefer the user’s locale, then a parent locale, then English. If the shown text is not canonical English, the product MUST label it as a translation and MUST offer a control to show English. Search MUST match canonical English and the requested locale. Canonical English MUST NOT change after the market is open. Locale strings and the cover image MUST NOT create a second market and MUST NOT enter payable capital.

**Business Rationale:**

A global lobby needs a stable identity and a readable local card. Translations must not fork settlement.

**Actors:**

- Applicant
- Reviewer
- Trader

**Preconditions:**

Canonical English already identifies the event (PRD-FR-004).

**Main Behavior:**

1. A locale row is stored.
2. A matching browser locale sees that row, labeled as a translation.
3. The person can switch the card to English.

**Alternative Behavior:**

If no locale row matches, English is shown. Tags stay English keys. Comment text is not auto-translated into the settlement description.

**Postconditions:**

The duplicate key and the settlement description remain the canonical English strings.

**Acceptance Criteria:**

- [ ] PAC-FR-030. A non-English card is labeled and can be switched to English.
- [ ] PAC-FR-030. Changing a locale string after open does not change canonical English.

## 5.3 User Workflows

Primary workflows are specified as use cases UC-001 through UC-008 and journeys UJ-001 through UJ-005. Summary:

| Actor | Path |
|---|---|
| Trader | Sign in, deposit, optional session, buy, wait, claim or refund. UJ-001, UC-002, UC-005. |
| Applicant and reviewer | Apply, review, open or reject. UJ-002, UC-001. |
| Risk LP | Quote, lock, then draw, premium, surplus, or unlock. UJ-003, UC-003. |
| Committee and platform | Report, challenge, or timeout. UJ-004, UC-004. |
| Platform operator | Claim fees, fund the adjustment pool, take surplus. UC-006. |

## 5.4 Business Exceptions

| ID | Condition | Product behavior | Rules |
|---|---|---|---|
| EX-001 | Sell requested | Reject. Position unchanged. | BR-002 |
| EX-002 | Buy at or after trading close | Reject. | BR-003 |
| EX-003 | Risk quote after risk lock | Reject. Existing collateral stays. | BR-003 |
| EX-004 | Duplicate event | Conflict. No second application. | BR-017 |
| EX-005 | Approve at or after trading close | Creation fails. | BR-001 |
| EX-006 | Non-USDC deposit | Reject. | BR-022 |
| EX-007 | Region blocked | Hide or forbid the tradable market. | BR-018 |
| EX-008 | Report missing at the deadline | Wait for the platform. No auto refund and no auto extension. | BR-015 |
| EX-009 | Committee void after trading close | Reject. | BR-014 |
| EX-010 | Claim before the recovery rate | Reject. | BR-007 |
| EX-011 | Void or explicit failed resolution | Refund cost paid. No recovery rate. | BR-014 |
| EX-012 | Payable capital below liability | One rate below 1 for every winner. Surplus is zero. | BR-008, BR-009 |
| EX-013 | Comment on an unknown market | Not found. | BR-019 |
| EX-014 | Official platform identity mismatch | Do not show the market as live. | BR-001 |

---

# 6. Non-Functional Requirements

## 6.1 Performance

### PRD-NFR-001: Fast-path trade latency

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §14.4

The fast trading path MUST complete a receipted fill with latency under 10 milliseconds, excluding the person’s network outside that path.

**Acceptance Criteria:**

- [ ] PAC-NFR-001. Measured fill latency on the fast path is below 10 ms under the product’s stated trading workload.

### PRD-NFR-002: Settlement latency class

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §14.4

Settlement, committee votes, and fund transfers MUST run on the settlement chain. They MUST NOT be required to meet the 10 millisecond fill target.

**Acceptance Criteria:**

- [ ] PAC-NFR-002. Acceptance tests for settlement do not use the 10 millisecond fill budget as a pass condition.

### PRD-NFR-003: Outcome resolution

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §5.1, §16

A one-dimensional grid MUST default to 256 nodes. 512 and 1024 MUST be accepted as finer grids. A requested size below 32 MUST be warned or rejected. A floor of 8 MUST NOT be offered as the product default.

**Acceptance Criteria:**

- [ ] PAC-NFR-003. The default create path uses 256 nodes when the applicant does not choose a finer grid.
- [ ] PAC-NFR-003. A size below 32 cannot be opened silently.

## 6.2 Availability

### PRD-NFR-004: No monthly availability percentage

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 has no availability percentage. Closed by G1 action A-G1-001. Durability remains PRD-FR-028.

This baseline MUST NOT claim a monthly availability percentage, a maintenance window, or a service-wide recovery-time objective. The product requirement that addresses a trading-node failure is PRD-FR-028. Component backup objectives in the system architecture are infrastructure requirements for a later phase. They are not product success gates, and this baseline MUST NOT copy a percentage from another system’s standard.

**Acceptance Criteria:**

- [ ] PAC-NFR-004. The product baseline and the acceptance scenarios do not require a monthly uptime percentage.

## 6.3 Security

### PRD-NFR-005: Authority boundaries

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §1.1, §14.5, §14.6

The product MUST enforce these boundaries:

- Trading session: bounded buys only. Not withdraw, not create, not risk lock, not report.
- Fee claim and platform timeout: protocol platform only.
- Vault withdraw from the operations screen: forbidden.
- Official platform identity: required for a market to be shown as live.
- Session loss: capped by the authorized size and term.

**Acceptance Criteria:**

- [ ] PAC-NFR-005. Each boundary above has a negative test in PAC-CPM-001.

## 6.4 Scalability

### PRD-NFR-006: Many markets, isolated collateral

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §6.4

The product MUST host more than one prediction market at the same time. Collateral locked on one market MUST NOT increase drawable capital on another. One market MUST accept at most 64 risk quotes.

**Acceptance Criteria:**

- [ ] PAC-NFR-006. Two open markets settle with independent liability and independent risk capital.
- [ ] PAC-NFR-006. A 65th quote on one market is rejected.

## 6.5 Usability

### PRD-NFR-007: Recognizable markets and explicit tickets

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §14.6

Every human role in §2.1 MUST have a screen for its job (§8). Market rows, portfolios, auctions, and committee desks MUST show the market name, not only a public key. Before a buy, the ticket MUST show cost, hit payoff, and miss payoff. After trading close, buy and sell controls MUST be disabled. Product chrome MUST stay English. Low coverage MUST warn without pretending to be the price.

**Acceptance Criteria:**

- [ ] PAC-NFR-007. Each role can complete its primary journey from the screens in §8.
- [ ] PAC-NFR-007. A closed market does not present an enabled buy.

## 6.6 Maintainability

### PRD-NFR-008: One statement of a locked rule

**Priority:** Must Have
**Status:** Specified
**Source:** ENG-DOC-STD-001 §3.3

A locked commercial rule MUST have one authoritative statement in BR-CPM-001. Later specifications MUST cite that identifier. A restatement MUST match the authoritative statement and MUST NOT introduce a second formula. The recovery-rate formula’s authority is BR-008. Product nouns in user-visible copy MUST follow §4.6.

**Acceptance Criteria:**

- [ ] PAC-NFR-008. Every statement of the recovery rate matches BR-008. A conflicting formula is a defect.

## 6.7 Interoperability

### PRD-NFR-009: External facts stay outside settlement

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §10

Score feeds, CPI releases, election reports, and price venues MAY be read by a reporter. They MUST NOT be interfaces that write the realized outcome. Wallet and USDC interfaces MUST be the ones in §4.5.

**Acceptance Criteria:**

- [ ] PAC-NFR-009. No acceptance case grants a data feed a settlement write.

## 6.8 Privacy

### PRD-NFR-010: Fills are public

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §14.5

Fills MUST be public. Connecting a wallet MUST NOT be described as anonymity. The product MUST NOT promise on-chain privacy.

**Acceptance Criteria:**

- [ ] PAC-NFR-010. A third party can observe that a fill occurred.

## 6.9 Accessibility

### PRD-NFR-011: No accessibility conformance claim

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 names no conformance level. Closed by G1 action A-G1-002.

This baseline MUST NOT claim a WCAG or other accessibility conformance level. Usability requirements that are in force are PRD-NFR-007. A later legal duty would be a new requirement. It is not an implied AA target.

**Acceptance Criteria:**

- [ ] PAC-NFR-011. The product baseline does not require a named accessibility conformance level.

## 6.10 Portability

### PRD-NFR-012: Web client, not a store app

**Priority:** Must Have
**Status:** Specified
**Source:** PROD-SPEC-001 §14.5, §16, §17

The user client MUST run as a website, a PWA, an in-wallet browser, or the official Android TWA. The product MUST NOT ship a store-listed trading app and MUST NOT require a native store billing flow.

**Acceptance Criteria:**

- [ ] PAC-NFR-012. The primary journeys in UJ-CPM-001 complete in a desktop browser.
- [ ] PAC-NFR-012. No acceptance case depends on an app-store install.

## 6.11 Observability

### PRD-NFR-013: Operator-visible health

**Priority:** Must Have
**Status:** Specified
**Source:** PRD-FR-029

An operator MUST be able to see index lag, coverage, vault identity, adjustment and cover balances, and keeper heartbeat without a custody action.

**Acceptance Criteria:**

- [ ] PAC-FR-029.

---

# 7. External Integrations

| ID | Integration | Direction | Business contract |
|---|---|---|---|
| EXT-001 | Wallet | Person to product | Sign-in, deposit, withdraw, session grant and revoke, review signature, risk quote, outcome submission. |
| EXT-002 | Circle USDC | Custody | Official mint only. Reject every other mint. |
| EXT-003 | Solana | Settlement and custody | Creation, collateral lock, resolution, and settlement transfers. |
| EXT-004 | MagicBlock Ephemeral Rollup | Fast trading | Fills and density updates under PRD-NFR-001. Not the writer of the realized outcome. |
| EXT-005 | Event sources | Reference only | Human or authorized reporter reads them and submits a value. They have no settlement credential. |
| EXT-006 | GeoIP | Inbound request | Map the client region to the listing block list. Unclassified defaults to allow. Fail-closed is an explicit operator switch and applies only when the block list is not empty. Classification failure is not a language change and not a settlement change. BR-018. |
| EXT-007 | Browser locale | Display | Select optional translations. Fallback is English. |

Interface schemas, authentication bytes, and error codes belong to later interface specifications. This table is the product dependency list required to leave Phase 1.

---

# 8. User Experience Requirements

| Role | Surface | Experience requirement | Requirements |
|---|---|---|---|
| Trader | Lobby `/` | Search and page indexed markets. Row heading is the market name. | PRD-FR-027 |
| Trader | Market `/m/[id]` | Live density, pre-trade cost and hit/miss, coverage warning, sells closed, buy disabled after close. After settlement, public outcome and rate. Comments only here. | PRD-FR-009, PRD-FR-011, PRD-FR-012, PRD-FR-014, PRD-FR-026 |
| Trader | Portfolio `/portfolio` | Deposit and withdraw confirmed USDC. Fills by market name. Claim or refund from the fill record. | PRD-FR-002, PRD-FR-020, PRD-FR-027 |
| Trader | Chrome | Connect, sign in, open, renew, and revoke session. Revoke is not disconnect. | PRD-FR-001, PRD-FR-003 |
| Risk LP | `/auctions`, `/auction/[id]` | Browse by title. Quote the one pool. | PRD-FR-015 |
| Risk LP | `/lp` | Locked collateral by market name, draw, premium, surplus, unlock, fund cover, and cumulative result. | PRD-FR-015, PRD-FR-022 |
| Applicant | `/create` | Application only. No comments. English canonical fields. | PRD-FR-004, PRD-FR-006 |
| Reviewer | `/review` | Approve and open, continue open, reject, mark duplicate, confirm region blocks. Not committee and not vault withdraw. | PRD-FR-005 |
| Committee | `/committee`, `/resolve/[id]` | Report window, submit value, evidence, challenge. Listing name visible. | PRD-FR-016, PRD-FR-017 |
| Operator | `/ops` | Read-only health. No vault withdraw. | PRD-FR-029 |
| Keeper | Keeper interface | Close, checkpoint, and alerts. Not a web write path. | PRD-FR-029 |

Football on the market page is one Skellam market with line templates. It is not a generic cell picker presented as three unrelated markets.

---

# 9. Product Acceptance Criteria

The acceptance baseline is PAC-CPM-001. Every Must Have requirement in §5.2 and every Specified NFR in §6 has at least one PAC identifier. Summary gate for the product:

1. A signed-in applicant can submit, and only a reviewer can open trading and the risk auction together.
2. A trader can buy probability, cannot sell at the live price, and is not rejected for low coverage.
3. At trading close, both buys and new risk capital stop.
4. Only the committee, or the platform after the deadline, can finalize the outcome.
5. One recovery rate is written before any winner is paid, and every winner uses it.
6. Void refunds cost paid and does not use that rate.
7. Fees never enter payable capital.
8. Value inside the protocol is Circle USDC only.

---

# 10. Release Scope and Priorities

This baseline describes the delivered product as specified in PROD-SPEC-001 v1.33. It is not an MVP cut. Priorities:

| Priority | Contents |
|---|---|
| Must Have | PRD-FR-001 through PRD-FR-029, and every Specified NFR in §6. PRD-NFR-011 is in this row. |
| Could Have | PRD-FR-030 optional locale rows and cover image. The English fallback inside that requirement is mandatory when a translation is shown. |
| Won't Have | §3.2. |

This baseline has no Should Have item. PRD-NFR-011 claims no accessibility conformance level. That decision is closed in the requirement body, in OI-002, and in PAC-NFR-011.

There is no later product phase inside this baseline that reopens sells, arrival-order payout, oracle settlement, or a second collateral asset.

---

# 11. Open Issues

| ID | Issue | Status | Resolution |
|---|---|---|---|
| OI-001 | Monthly availability percentage was absent. | Closed in 1.0.1 | PRD-NFR-004. This baseline sets none. PRD-FR-028 remains the node-crash requirement. |
| OI-002 | Accessibility conformance level was absent. | Closed in 1.0.1 | PRD-NFR-011. This baseline claims none. §10 was aligned to that decision in 1.0.2. |
| OI-003 | Commercial volume, revenue, and adoption KPIs were absent. | Closed in 1.0.1 | §1.5. Behavioral metrics are the success gates. Commercial KPIs are not requirements. |
| OI-004 | Named Product Owner approval of this baseline is not yet recorded. | Closed | Approved on 2026-12-03 in G1-CPM-001 1.5.0. Gate P1 is PASS. No requirement text changed. |
| OI-005 | Unclassified GeoIP behavior was unstated. | Closed in 1.0.1 | BR-018 and PRD-FR-025. Default is allow. Fail-closed is an explicit operator switch. Settlement is unchanged. |

No open item authorizes an engineer to invent an availability percentage, a conformance level, or a commercial KPI.
