# Product Acceptance Criteria

**Document ID:** PAC-CPM-001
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
| 1.0.0 | 2026-12-03 | Requirements Engineer | Objective acceptance scenarios for the Phase 1 baseline. |
| 1.0.1 | 2026-12-03 | Requirements Engineer | Scenarios for unclassified region, zero premium on a draw, and the closed availability and accessibility decisions. |
| 1.0.2 | 2026-12-03 | Requirements Engineer | Closed A-G1-008. Related-document pins match the headers in force. No scenario text changed. |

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
| UC-CPM-001 | Use Case Specification | 1.0.2 |
| UJ-CPM-001 | User Journey Specification | 1.0.1 |

# 1. Introduction

## 1.1 Purpose

Define the conditions that must be observed before the product requirements are accepted. Each scenario is pass or fail. Formulas live in BR-CPM-001. This document states the observation.

## 1.2 Scope

Every Must Have functional requirement PRD-FR-001 through PRD-FR-029, the Could Have display rule PRD-FR-030, and every non-functional requirement in PRD §6 has a scenario in this document.

## 1.3 Evidence

A scenario passes only with a recorded observation: a transaction result, a balance, a rejected request, or a visible screen state. A code review comment is not a pass.

# 2. Product-level gate

The product is acceptable for this baseline when all of the following are true:

| ID | Gate | Fails if |
|---|---|---|
| PAC-G-001 | Only review opens a market, and it opens trading and the risk auction together | An applicant can open trading alone, or one side opens without the other |
| PAC-G-002 | A payable buy is not rejected for low coverage, and a live sell never fills | Coverage rejects a funded buy, or a sell changes USDC |
| PAC-G-003 | Trading close stops buys and new risk quotes | Either action succeeds at or after its stop time |
| PAC-G-004 | No feed writes the realized outcome, and a missed report does not auto-refund | A feed update settles, or the deadline alone refunds |
| PAC-G-005 | One recovery rate is written before any winner payout, and every winner uses it | A claim succeeds before the rate, or two hits receive different rates |
| PAC-G-006 | Void refunds cost paid and does not draw risk collateral | The refund equals a live mark, or collateral is drawn |
| PAC-G-007 | Fees never enter payable capital | Payable capital changes when fees are claimed or accrued |
| PAC-G-008 | Value inside the product is Circle USDC | Any other mint deposits, collateralizes, or pays |

# 3. Functional acceptance scenarios

## 3.1 Identity, cash, and session

| ID | Given | When | Then | Traces |
|---|---|---|---|---|
| PAC-FR-001 | A new visitor | The visitor looks for account registration | There is no username and password registration. Connecting a wallet is the identity. Disconnecting does not revoke a trading session. | PRD-FR-001, UJ-001 |
| PAC-FR-002 | A wallet holds USDC and another mint | The person deposits each mint, then tries to buy | Only Circle USDC increases confirmed available balance. The other mint is rejected. A buy cannot spend unconfirmed or external wallet balance. | PRD-FR-002, BR-022 |
| PAC-FR-003 | A session is authorized with a size and a time bound | The person revokes it, and also attempts a withdraw and a report with the session alone | Further session buys fail. Withdraw and report still require the main wallet. Loss from a stolen session cannot exceed the bound that was authorized. | PRD-FR-003 |

## 3.2 Application and family

| ID | Given | When | Then | Traces |
|---|---|---|---|---|
| PAC-FR-004 | A signed-in applicant with a complete English card | The applicant submits | A pending application exists. The lobby does not offer it for trading. The applicant cannot sign creation. The create screen has no comment field. | PRD-FR-004, UC-001 |
| PAC-FR-005 | A pending application whose close time is still in the future, and a second whose close time has passed | The reviewer approves each, and a market is created with a non-official platform identity | The future application becomes a named lobby market. Trading and the risk auction are both open. The expired application does not open. The non-official market is not shown as live. The review screen cannot withdraw the vault. | PRD-FR-005, BR-001 |
| PAC-FR-006 | An open Skellam market with canonical English title “Team A vs Team B” | A second submit uses the same family and “team a vs team b”, and a third uses a Japanese title for the same event with the same English key | Both conflicting submits are refused. No second pending row exists. A different family with the same words is not refused by this rule. | PRD-FR-006, BR-017 |
| PAC-FR-007 | Applications for Skellam, Gaussian, lognormal, Dirichlet, and Bernoulli | Each is approved | Each market trades only its own atom type. One Skellam match supports 1X2, handicap, and totals as sets on that market. The family cannot be changed after open. A Bernoulli halt does not settle YES. | PRD-FR-007 |

## 3.3 Trading

| ID | Given | When | Then | Traces |
|---|---|---|---|---|
| PAC-FR-008 | A new market and then one accepted buy | Prices are read before any buy, after the buy, and after the outcome is reported | The first price equals the prior. After the buy, mass across the domain equals 1. The report does not change the frozen density. | PRD-FR-008, INV-001 |
| PAC-FR-009 | Probability of a set is 0.25 and the recovery rate will be 1 | The trader buys a small number of shares and the set hits | The pre-trade ticket shows cost, hit payoff, and miss payoff. Hit payout equals the share count in USDC, not `shares / 0.25`. | PRD-FR-009, BR-005 |
| PAC-FR-010 | An open set at probability 0.20 | Two small buys of that set fill, and a third observation is taken after time passes with no fill | The second buy’s marginal price is strictly above the first. The quiet interval does not raise the price. A disjoint set may be lower. Coverage does not change the price. | PRD-FR-010, BR-006 |
| PAC-FR-011 | A trader holds shares, while trading is open and again after close | The trader submits a live-price sell, and later the market voids | Both sells are rejected and balances from the sell are unchanged. The void refund equals cost paid. | PRD-FR-011, BR-002 |
| PAC-FR-012 | Risk lock is 17:00 and trading close is 18:00 | A buy and a quote are attempted at 17:30, and both are attempted at 18:00 | The 17:30 buy is accepted. The 17:30 quote is rejected. Both 18:00 actions are rejected. A later report does not enable a buy. | PRD-FR-012, BR-003 |
| PAC-FR-013 | Theoretical maximum liability already exceeds locked capital, and the trader can pay the cost | The trader buys, and no liquidation job runs before close | The buy is receipted. The position still exists at close. | PRD-FR-013, BR-004 |
| PAC-FR-014 | Coverage is below 1 during trading, and later the recovery rate is 1 because the realized atom is cheap | The trader views the ticket during trading and the result after settlement | The ticket warns and still allows the funded buy. The warning number is not the settlement rate shown after settlement. | PRD-FR-014 |

## 3.4 Risk, resolution, and payout

| ID | Given | When | Then | Traces |
|---|---|---|---|---|
| PAC-FR-015 | Two markets and an LP with 40 USDC | The LP locks 40 on market A, tries to count it on market B, and market A’s shortfall allocated to that quote is 100 | Market B’s drawable capital does not include the 40. The draw on A takes 40, not 100. A quote below the minimum does not join. A quote with collateral below capacity does not count the unbacked part. | PRD-FR-015, BR-020, BR-021 |
| PAC-FR-016 | Trading has closed and the report window is not yet open; then it is open | A price feed updates, a reporter submits “home won”, and a reporter submits the family value inside the window | The feed does not settle. “Home won” is rejected. The family value is accepted only inside the window. The density is unchanged. Nothing is paid before finalization. | PRD-FR-016, BR-013 |
| PAC-FR-017 | A proposal inside the window; a second market with no proposal at the deadline; a third where the vote reaches neither threshold | Time passes, and the platform then writes one outcome and voids another | No challenge finalizes the proposal and does not slash. The deadline does not refund and does not extend the window. Platform write slashes the bond. Platform void does not slash. | PRD-FR-017, BR-015 |
| PAC-FR-018 | An outcome is final. Realized exposure is 100. Trading revenue is 80. Risk capital is 15. Tap is 10. Pool holds 100. Separately, a market with tap 0. | Claims are attempted before the rate is written, then the rate is written | Claims before the write fail. Liability used is 100, not the trading-period maximum. Allocation is `min(5, 10, 100) = 5`. Payable capital is 100. The rate is 1. The tap-0 market allocates 0. | PRD-FR-018, BR-007, BR-008 |
| PAC-FR-019 | The rate is 0.5. Two 10-share hits exist, one opened earlier. A miss exists. | Both holders claim | Each hit pays 5 USDC. The miss pays 0. Total winner payout does not exceed payable capital. | PRD-FR-019, BR-009, INV-002 |
| PAC-FR-020 | A halted market voided before close, and a platform void after the deadline | Holders claim, and risk collateral is inspected | Each refund equals cost paid even if probability moved. No recovery rate is required. Collateral is unlocked and not drawn. Fill-time fees remain. A committee void at or after close is rejected. | PRD-FR-020, BR-014 |

## 3.5 Ledgers, access, and durability

| ID | Given | When | Then | Traces |
|---|---|---|---|---|
| PAC-FR-021 | A fill-time fee has accrued, then the market voids. A non-platform caller tries to claim fees. | The platform claims fees | The fee is still claimable. Payable capital does not include it. The non-platform call fails. Claim timing charges a winner and charges a miss or a void zero. | PRD-FR-021, BR-010 |
| PAC-FR-022 | Rate is 1, trading revenue 100, liability 60, so surplus is 40. Protocol surplus shares are the default 70/30. One case has risk capital and one does not. A third market has rate below 1. A fourth has liability above trading revenue and rate 1. | Surplus is allocated | Cover receives 8 first. With no risk capital, platform surplus is 32. With risk capital, rank receives 22.40 capped per quote at its premium, and platform surplus is 9.60. The short market allocates no surplus and no cover slice. The fourth market pays a quoted premium of 0 and draws no other ledger to pay it. | PRD-FR-022, BR-011 |
| PAC-FR-023 | The fee ledger grows, and the pool has a balance | Fees accrue, a market with trading revenue above liability settles, and a market draws with a tap | The pool balance does not rise because of fees. The covered market draws zero. A draw cannot exceed the tap or the pool balance. | PRD-FR-023, BR-012 |
| PAC-FR-024 | SOL and a non-USDC token are available | The person deposits them as trading balance and a winner claims | SOL and the other token do not become trading balance. The claim transfers Circle USDC. | PRD-FR-024, BR-022 |
| PAC-FR-025 | A listing blocks one country | A classified client in that country, a classified client outside it, an unclassified client with the default policy, and an unclassified client with fail-closed on request trade, quote, and comment | The blocked client is hidden or forbidden for all three. The outside client can trade. The unclassified client can trade by default, and is forbidden when fail-closed is on and the list is not empty. An empty list blocks nobody. Settlement rules are identical. | PRD-FR-025, BR-018 |
| PAC-FR-026 | An indexed market and an unknown id | A wallet comments on the indexed market, and the application form is inspected | The comment is a flat post by public key. Face, fees, and the rate are unchanged. The unknown id is not found. The application form has no comment field. | PRD-FR-026, BR-019 |
| PAC-FR-027 | The trader has a fill | The lobby is opened, site data is cleared, and the claim is repeated from another browser | Lobby rows use the market name. The claimable size is unchanged after clearing site data. | PRD-FR-027, UJ-001 |
| PAC-FR-028 | A buy has been receipted | The trading node that accepted it crashes before a settlement-chain checkpoint | The shares still exist after replay. A buy that never received a receipt does not appear as a position. | PRD-FR-028, BR-023 |
| PAC-FR-029 | The protocol is running | The operator opens `/ops` and looks for a withdraw | Index lag, coverage, vault identity, both pool balances, the cover window, keeper heartbeat, and taps by market name are visible. No withdraw control moves USDC. | PRD-FR-029, UJ-005 |
| PAC-FR-030 | Canonical English is locked at open, and a `zh-Hans` row exists | A `zh-Hans` browser opens the card, then the person switches to English | The translated card is labeled as a translation. English is available. Changing the locale row does not change canonical English or the duplicate key. | PRD-FR-030, BR-016 |

# 4. Non-functional acceptance scenarios

| ID | Observation | Pass | Traces |
|---|---|---|---|
| PAC-NFR-001 | Fast-path fill latency, excluding the person’s network outside that path | Below 10 milliseconds | PRD-NFR-001 |
| PAC-NFR-002 | Settlement, vote, and transfer tests | Not failed for exceeding 10 milliseconds | PRD-NFR-002 |
| PAC-NFR-003 | Grid size on the default one-dimensional create path, and a request below 32 | Default is 256. Below 32 is warned or rejected and does not open silently. 512 and 1024 are accepted. | PRD-NFR-003 |
| PAC-NFR-004 | Product baseline and these scenarios | No monthly uptime percentage is a pass condition. A receipted fill still follows PAC-FR-028. | PRD-NFR-004 |
| PAC-NFR-005 | Negative tests for session withdraw, session report, non-platform fee claim, operations withdraw, non-official platform listing, and session bounds | Each forbidden action fails | PRD-NFR-005 |
| PAC-NFR-006 | Two markets settle, and a 65th quote is submitted on one | Liability and risk capital do not cross markets. The 65th quote is rejected. | PRD-NFR-006 |
| PAC-NFR-007 | UJ-001 through UJ-005 on the screens in PRD §8 | Each role finishes the journey. A closed market does not show an enabled buy. Names, not bare keys, identify markets. | PRD-NFR-007 |
| PAC-NFR-008 | Compare every recovery-rate statement in this baseline with BR-008 | BR-008 is the authority. PRD-FR-018 and the numeric checks in §5 match it. A conflicting formula fails. | PRD-NFR-008 |
| PAC-NFR-009 | Interfaces allowed to write the realized outcome | Only committee submission and platform timeout. No data feed. | PRD-NFR-009 |
| PAC-NFR-010 | A third party reads fills | The fill is observable. The product does not claim anonymity. | PRD-NFR-010 |
| PAC-NFR-011 | Product baseline | No WCAG or other accessibility conformance level is a pass condition. PRD-NFR-007 still applies. | PRD-NFR-011 |
| PAC-NFR-012 | UJ-001 in a desktop browser, and the release contents | The journey completes without an app-store install. No store billing step exists. | PRD-NFR-012 |

# 5. Worked settlement checks

These numeric checks are the acceptance form of BR-008 and BR-011. Amounts are USDC.

| Check | Inputs | Required result |
|---|---|---|
| PAC-NUM-001 | `L = 0` | Rate is 1. No winner payout is due. |
| PAC-NUM-002 | `L = 50`, `T = 80`, `C_R = 10`, tap = 10, pool = 10 | Rate is 1. No risk draw. Adjustment allocation is 0. Surplus is 30. Cover slice is 6. |
| PAC-NUM-003 | `L = 100`, `T = 80`, `C_R = 15`, tap = 10, pool = 100 | Allocation is 5. Payable capital is 100. Rate is 1. Surplus is 0. |
| PAC-NUM-004 | `L = 100`, `T = 80`, `C_R = 10`, tap = 0, pool = 1,000 | Allocation is 0. Payable capital is 90. Rate is 0.9. Surplus is 0. A 10-share hit pays 9. |
| PAC-NUM-005 | `L = 100`, `T = 80`, `C_R = 10`, tap = 50, pool = 4 | Allocation is 4. Payable capital is 94. Rate is 0.94. |
| PAC-NUM-006 | Surplus 40, no risk capital | Cover 8. Platform surplus 32. |
| PAC-NUM-007 | Surplus 40, risk capital present, quotes uncapped by premium, protocol shares at the default 70/30 | Cover 8. Rank pot 22.40. Platform surplus 9.60. |
| PAC-NUM-008 | Two hits of 10 shares, rate 0.5 | Each pays 5. The earlier fill does not pay 10. |
| PAC-NUM-009 | `L = 100`, `T = 80`, payable capital at least 100, so the rate is 1 and a draw happens | Surplus is 0. Quoted premium credit is 0. No fee, adjustment, or cover balance is moved to pay that premium. |

# 6. Traceability

| Requirement | Rule | Scenario | Journey or use case |
|---|---|---|---|
| PRD-FR-001 | — | PAC-FR-001 | UJ-001 |
| PRD-FR-002 | BR-022 | PAC-FR-002 | UJ-001 |
| PRD-FR-003 | — | PAC-FR-003 | UJ-001 |
| PRD-FR-004 | BR-016 | PAC-FR-004 | UC-001, UJ-002 |
| PRD-FR-005 | BR-001 | PAC-FR-005 | UC-001, UJ-002 |
| PRD-FR-006 | BR-017 | PAC-FR-006 | UC-001 |
| PRD-FR-007 | — | PAC-FR-007 | UC-001 |
| PRD-FR-008 | BR-005, INV-001 | PAC-FR-008 | UC-002 |
| PRD-FR-009 | BR-005 | PAC-FR-009 | UC-002, UJ-001 |
| PRD-FR-010 | BR-006 | PAC-FR-010 | UC-002 |
| PRD-FR-011 | BR-002 | PAC-FR-011 | UC-002 |
| PRD-FR-012 | BR-003 | PAC-FR-012 | UC-002 |
| PRD-FR-013 | BR-004 | PAC-FR-013 | UC-002 |
| PRD-FR-014 | BR-004 | PAC-FR-014 | UJ-001 |
| PRD-FR-015 | BR-020, BR-021 | PAC-FR-015 | UC-003, UJ-003 |
| PRD-FR-016 | BR-013 | PAC-FR-016 | UC-004, UJ-004 |
| PRD-FR-017 | BR-015 | PAC-FR-017 | UC-004, UJ-004 |
| PRD-FR-018 | BR-007, BR-008 | PAC-FR-018, PAC-NUM-001 through PAC-NUM-005 | UC-005 |
| PRD-FR-019 | BR-009 | PAC-FR-019, PAC-NUM-008 | UC-005 |
| PRD-FR-020 | BR-014 | PAC-FR-020 | UC-005 |
| PRD-FR-021 | BR-010 | PAC-FR-021 | UC-006 |
| PRD-FR-022 | BR-011 | PAC-FR-022, PAC-NUM-006, PAC-NUM-007, PAC-NUM-009 | UC-006 |
| PRD-FR-023 | BR-012 | PAC-FR-023 | UC-006 |
| PRD-FR-024 | BR-022 | PAC-FR-024 | UC-002 |
| PRD-FR-025 | BR-018 | PAC-FR-025 | UC-008 |
| PRD-FR-026 | BR-019 | PAC-FR-026 | UC-007 |
| PRD-FR-027 | — | PAC-FR-027 | UJ-001 |
| PRD-FR-028 | BR-023 | PAC-FR-028 | UJ-001 |
| PRD-FR-029 | — | PAC-FR-029 | UJ-005 |
| PRD-FR-030 | BR-016 | PAC-FR-030 | UJ-002 |
| PRD-NFR-001 | — | PAC-NFR-001 | — |
| PRD-NFR-002 | — | PAC-NFR-002 | — |
| PRD-NFR-003 | — | PAC-NFR-003 | — |
| PRD-NFR-004 | — | PAC-NFR-004 | — |
| PRD-NFR-005 | — | PAC-NFR-005 | — |
| PRD-NFR-006 | BR-021 | PAC-NFR-006 | UC-003 |
| PRD-NFR-007 | — | PAC-NFR-007 | UJ-001 through UJ-005 |
| PRD-NFR-008 | BR-008 | PAC-NFR-008 | — |
| PRD-NFR-009 | BR-013 | PAC-NFR-009 | UC-004 |
| PRD-NFR-010 | — | PAC-NFR-010 | — |
| PRD-NFR-011 | — | PAC-NFR-011 | — |
| PRD-NFR-012 | — | PAC-NFR-012 | UJ-001 |
| PRD-NFR-013 | — | PAC-FR-029 | UJ-005 |

# 7. Phase 1 exit mapping

| Methodology exit criterion | Where it is satisfied |
|---|---|
| Product scope | PRD §3. PAC-G-001 through PAC-G-008 bound that scope. |
| Stakeholders and roles | PRD §2. Journeys UJ-001 through UJ-005. |
| Primary workflows | UC-001 through UC-008. UJ-001 through UJ-005. |
| Functional requirements | PRD-FR-001 through PRD-FR-030, each with a scenario in §3. |
| Non-functional requirements | §4. Availability and accessibility are specified decisions, not open exclusions. |
| Business rules and constraints | BR-001 through BR-023. INV-001 through INV-008. |
| Measurable acceptance | §2, §3, §4, and §5. |
| External dependencies | PRD §4.5 and §7. |
| Initial ubiquitous language | PRD §4.6. |
