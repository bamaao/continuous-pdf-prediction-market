# Business Architecture (ArchiMate)

**Document ID:** BA-AM-CPM-001
**Version:** 0.1.8
**Status:** Draft
**Language:** English
**Owner:** Product Owner
**Author:** Business Architect
**Reviewers:** —
**Created:** 2026-12-06
**Last Updated:** 2026-12-06

This file is the normative text. The Chinese reading copy is [Business-Architecture-ArchiMate-zh.md](Business-Architecture-ArchiMate-zh.md). Review and traceability use this English text.

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 0.1.0 | 2026-12-06 | Business Architect | Initial ArchiMate 3.2 business-layer model, derived from the product baseline. Not submitted for baseline approval. |
| 0.1.1 | 2026-12-06 | Business Architect | Made this English file the normative text, added the Chinese reading copy, and renamed model elements to the English ubiquitous language. |
| 0.1.2 | 2026-12-06 | Business Architect | Restated each business function by its result, the objects it changes, and the handoff to the next function. |
| 0.1.3 | 2026-12-06 | Business Architect | Opened §3 with the eight functions in the language of a person using the product. Architecture terms moved under a cross-reference heading. |
| 0.1.4 | 2026-12-06 | Business Architect | Cut the core business functions to seven: open, funds enter, buy risk, risk capital, committee result, risk settlement, and funds leave. The 100% total and collecting a calculated share are recorded as rules. |
| 0.1.5 | 2026-12-06 | Business Architect | Tightened the seven functions: player entry pays for purchases only; the committee may void before buying stops; fees, surplus, and the adjustment pool are not settlement steps; purchase, risk capital, and the result all enter settlement. |
| 0.1.6 | 2026-12-06 | Business Architect | Separated processes and events from functions. Each process has one starting event and one ending event, and carries one stretch of one function. Buying stopped is no longer a result of a purchase, and submitting the result no longer contains settlement. |
| 0.1.7 | 2026-12-06 | Business Architect | Added the branches of each process: the refusals and forks in opening, buying, locking, result submission, settlement, surplus, fees, and the region block. |
| 0.1.8 | 2026-12-06 | Business Architect | Split opening into create-and-submit, then platform review. Review has two branches, pass and not pass. Whether the market is a duplicate is a business rule, not its own process. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Product Owner | Not submitted | — |
| Technical Reviewer | — | Not submitted | — |
| Approver | Product Owner | Not submitted | — |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| PRD-CPM-001 | Product Requirements Document | 1.0.2 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |
| UC-CPM-001 | Use Case Specification | 1.0.2 |
| UJ-CPM-001 | User Journey Specification | 1.0.1 |
| — | Archi model `CPM-Business-Layer.archimate` (same directory) | 0.1.8 |
| — | Chinese reading copy `Business-Architecture-ArchiMate-zh.md` | 0.1.8 |

## 1. Purpose

Express the baselined product capabilities, roles, business processes, and business events as an ArchiMate 3.2 business-layer model.

This document is the reading specification for that model. The drawings live in `CPM-Business-Layer.archimate` in this directory. The file is an Archi 5 model. Business elements use Archi's default business-layer notation.

The model stays on the business layer. It does not enter the application or technology layers, and it does not allocate capabilities to subsystems. Wallets, Solana, MagicBlock, and the Circle USDC mint stay outside the system boundary and are not business roles.

## 2. Viewpoints

| View | ArchiMate viewpoint | Name in the model |
|---|---|---|
| Function decomposition | Business Function | 01 Business Function |
| How events trigger processes | Business Process Cooperation | 02 Business Process Cooperation: lifecycle |
| Create, submit, and review | Business Process | 03 Create, submit, and review |
| Buy | Business Process | 04 BP-002 Buy prediction risk |
| Lock cover | Business Process | 05 BP-003 Lock payout cover |
| Submit the result | Business Process | 06 BP-004 Submit the result |
| Surplus, fees, adjustment | Business Process | 07 Surplus, fee claim, and adjustment |

Relationship usage:

| Relationship | Meaning in this model |
|---|---|
| Composition | The root function composes the seven core business functions. Each main process still composes its own steps. |
| Aggregation | A function groups the processes that carry it. Opening groups create-and-submit and platform review. Deposit groups player deposit. Buying groups the purchase and the freeze. Risk capital groups the lock. The committee groups result submission. Settlement groups settlement at one rate and the refund. Withdrawal groups player withdrawal. Surplus allocation, fee claim, and the adjustment deposit are not grouped under the seven functions. |
| Assignment | A business role is assigned to perform a function. The relationship name is what that role does on that function. |
| Triggering | An event triggers a process. A process produces an event. An event does no work. Branch labels are the relationship names. |
| Access | A function reads or writes a business object. |

## 3. Business Functions

The core business functions are the seven below. Keeping the probabilities adding up to 100%, refusing a sale of shares, using one payout fraction for the whole market, and keeping fees apart from surplus are business rules these functions obey. They are not functions of their own.

**F1 Open a prediction market.** First the prediction market is created and submitted for review. Platform review has two branches only: pass, or not pass. After a pass, players may buy and risk capital may lock. Not pass leaves no market. Whether the market is a duplicate is a business rule, not a third review process. When the event is the same as one already pending or open, the submission does not reach review. When review finds a duplicate, that is not pass. English that does not identify the outcome, a stop time that has already passed, and a platform identity that is not the official protocol are also not pass.

**F2 Player funds enter.** The player deposits USDC from the player's own wallet. After the deposit is confirmed, that balance pays for a purchase. Locking collateral is F4, and risk capital does it. There is no separate username and password. Funds may enter before any one market opens.

**F3 Player buys prediction risk.** While the market is open, the player chooses a group of outcomes, pays that group's current share of the probability, and receives shares. A purchase the player can pay for is accepted. A sale does not take place; the shares remain. Each purchase makes the chosen slice more expensive, and the whole picture still adds up to 100%. When the stop time arrives, no further purchase is accepted and the picture freezes.

**F4 Risk capital establishes the market's payout cover.** Risk capital locks USDC on that one market, to cover the gap if buyers' payments are short of the payout. The loss stops at the locked amount. The same lock does not cover a second market. Every acceptable offer enters the one pool. A lower reward and an earlier lock decide only who stands further forward when a reward is shared, and that sharing happens only after a full payout still leaves a remainder.

**F5 The committee submits the market result.** When the reporting time arrives, the committee writes the value that actually occurred: a score, a number, or whether something happened. Evidence may be attached. The evidence does not become the result by itself. A disagreement opens a vote. Before buying stops, the committee itself may call the market off, return what the player paid, and write no payout fraction. After buying stops, the committee cannot call the market off. If the committee does not reach a result inside the report window, the platform writes the result or calls the market off. An outside score or price source does not write the result itself. Whether anyone has bought does not decide whether the committee may submit.

**F6 Settle the market's risk.** After the result is fixed, and before anyone collects, three figures are written: how much this result owes, how much money is available to pay it, and one payout fraction for the whole market. A share that contains the result is credited that fraction to the balance. A share that misses it is credited 0. If buyers' payments are short, risk capital is drawn up to the amount F4 locked. A market that is called off does not write this fraction: the player receives the money paid at purchase, and risk capital unlocks without a draw.

The trading fee, surplus, and the adjustment pool are not these three steps. The fee is booked on its own ledger at the F3 purchase and does not enter the payout fraction. The platform may take it at any later time, including after the market is called off. Surplus is shared only when the payout has been met in full and a remainder is left: twenty percent of this market's surplus goes into the cover pool, and the rest is then shared by rank between risk capital and the platform. Paying risk capital from the cover pool for losses accumulated across markets is outside these seven functions. The adjustment pool accepts only a separate deposit by the platform. Fees and surplus do not enter it.

**F7 Player funds leave.** The player withdraws USDC from the balance back to the player's own wallet. Collecting a settlement only credits the amount F6 already calculated into the balance. Taking that balance out is the exit, and it is not tied to this one settlement: the player may withdraw while other markets are still open.

### These two sentences are not business functions

| Earlier wording | Where it belongs |
|---|---|
| Keep the whole probability picture adding up to 100% | A business rule F3 obeys on every purchase. The purchase rewrites the picture, and the total stays 100%. |
| Buy the outcomes you chose, and later collect the share already calculated | The first clause is F3. The second is F6 writing the fraction, the player crediting that amount to the balance, and F7 withdrawing it. |

The English name, whether a region may take part, comments, and an operator reading system health are not core functions either. A region block stops a new purchase and a new risk-capital lock. A comment and the operations screen do not move funds.

```mermaid
flowchart TD
    open["F1 Open a prediction market"] --> buy["F3 Player buys prediction risk"]
    open --> cover["F4 Risk capital establishes payout cover"]
    buy --> settle["F6 Settle the market's risk"]
    cover --> settle
    result["F5 Committee submits the result"] --> settle
```

Diagram title: How a purchase, risk capital, and the result enter settlement for one market.

Purpose: Show the three paths that meet in settlement for this one market.

Description: After opening, a player may buy and risk capital may lock. The shares from the purchase, the collateral locked by risk capital, and the result the committee submits all enter settlement. Submitting the result does not depend on anyone having bought.

Assumption: F2 Player funds enter may precede this market's opening, and F7 Player funds leave is not tied to this settlement, so those two functions are not on this sequence. The 100% probability total, the single payout fraction, fees, surplus, and the adjustment pool are not on this figure either.

## 4. Business Roles and Assignment

| Business role | Core function performed |
|---|---|
| Applicant | F1 Submit the application |
| Reviewer | F1 Pass, or not pass |
| Player (trader) | F2 Deposit USDC; F3 buy prediction risk; credit the amount F6 calculated into the balance; F7 withdraw USDC |
| Risk capital (Risk LP) | F4 Lock collateral on one market; in F6, be drawn up to the locked amount when the payout is short |
| Committee member | F5 Submit, challenge, or vote; before buying stops, call the market off |
| Platform operator | F5 Write the result or call the market off when the committee does not finish inside the report window. Claiming fees, sharing surplus, and depositing adjustment funds are not recorded on F6 |
| Keeper | When the stop time arrives, end new F3 purchases and new F4 locks |

The read-only operator and the visitor do not perform these seven functions. The operations screen shows whether the system is running. A visitor inside a blocked region cannot make a new F3 purchase or a new F4 lock.

## 5. Business Objects

| Business object | Function that changes it |
|---|---|
| Application, prediction market, distribution family | F1 writes them at opening |
| Density | F1 writes the starting judgment; F3 rewrites it on each purchase; it freezes when buying stops |
| Outcome set, share, trading revenue | F3 writes them on a purchase |
| Fee ledger | F3 records the fee. The platform may take it at any later time, including after a void. The claim does not enter the payout fraction |
| Risk quote | F4 locks it; F6 draws it when the payout is short, or unlocks it when the market is called off |
| Realized outcome, committee bond | F5 writes them |
| Recovery rate, payable capital, settlement liability | F6 writes them after the result is fixed. A void does not write a recovery rate |
| Surplus, cover pool, platform surplus | Written only when a full payout still leaves a remainder. Twenty percent of this market's surplus enters the cover pool. Paying losses across markets from that pool is outside these seven functions |
| Adjustment pool | Increased only by a separate platform deposit. Fees and surplus do not enter it |
| Cost paid | F3 records what the player paid; a void returns that amount |

USDC stays outside the product boundary. F2 deposits it into the balance. F7 withdraws it from the balance to the wallet.

## 6. Business Processes and Business Events

A business function is a responsibility. It does not start or end with one market. A business process is one piece of work that runs to completion. A business event is a moment that has already happened: an event does no work. It triggers a process, or it is the end of a process.

One process carries one stretch of work inside one function. Player deposit, player withdrawal, fee claim, surplus allocation, and increasing the adjustment pool are each their own process.

### 6.1 Business Events

| Business event | Process it triggers | Process it ends |
|---|---|---|
| Application submitted | Platform review | Create and submit for review. The duplicate rule did not stop this submission |
| No market opened | | Platform review does not pass. If the duplicate rule stops the submission, the path also ends here, and review does not start |
| Market opened | Buy; lock payout cover | Opening. Buying and locking may run in parallel from here |
| Insufficient balance | | This one purchase. No shares are created |
| Sell refused | | This one purchase. Existing shares stay |
| Buying stopped | Freeze the density, and accept no new lock | New purchases and new quotes. The moment is the stop time arriving. A purchase does not produce it |
| Report window opens | Submit the result | |
| Halted before close | The early void inside submitting the result | Only before buying stops |
| Outcome final | Settle at one rate | Submitting the result |
| Market voided | Refund cost paid | Submitting the result. No payout fraction is written |
| Payout credited | | Settle at one rate |
| Full payout leaves a remainder | Allocate surplus | |
| Fees accrued | Claim fees | Booked when a purchase is recorded. The claim may happen at any later time, including after a void |
| Explicit platform funding | Increase the adjustment pool | |
| Deposit confirmed | | Player deposit. It may precede this market's opening |
| Deposit rejected | | Player deposit. The mint is not Circle USDC, so there is no balance to spend |
| Buy rejected after stop | | This one purchase |
| Region blocked | | This purchase, this quote, or this comment. Settlement of a position that already exists is unchanged |
| Risk lock stopped | | New quotes. It may arrive before buying stops. Locks already made stay, and purchases may continue |
| Second market refused | | This lock. The other market does not gain this capital |
| Submission rejected | | This submission. The value is not the one the family requires, the report window is not open, or the committee tries to void after buying stopped |
| Feed updated | | The result is not written, and settlement does not start |
| No agreement | Continue waiting for the platform, inside result submission | Neither vote side reached the threshold, or the report window ended. No automatic extension and no automatic void |
| Claim rejected | | This claim. The payout fraction is not written yet |
| Rate below 1 | | Settle at one rate. Surplus does not start. Fees remain claimable |
| Fee claim rejected | | This fee claim. The caller is not the platform |
| Platform signs a cumulative loss | Pay the uncovered cumulative loss from the cover pool | Across markets. Not this market's settlement |
| Withdrawal requested | Player withdrawal | |
| USDC returned to the wallet | | Player withdrawal. Not tied to this market's settlement |

### 6.2 Business Processes

| Business process | Function it carries | Starting event | Ending event | Process steps |
|---|---|---|---|---|
| Create and submit for review | F1 | The applicant creates the market | Application submitted. If the duplicate rule stops it, the application is not stored and review does not start | State what is predicted, the starting likelihood, when buying stops, when the result may be reported, and how it is judged, then submit |
| Platform review | F1 | Application submitted | Pass opens the market. Not pass leaves no market | Read the submission. Pass opens buying and locking together. Not pass is the only other branch |
| Player deposit | F2 | Player sends a deposit | Deposit confirmed | Deposit USDC |
| Buy prediction risk | F3 | After the market has opened, the player confirms one purchase | Shares booked; or insufficient balance; or sell refused | Confirm the buy, book the cost and the fee, rewrite the density |
| Freeze the density | F3 | Buying stopped | Density frozen, no further purchase | Freeze and stop |
| Lock payout cover | F4 | After the market has opened, a quote is submitted | Locked into the one pool; or quote refused | Submit the quote, lock the collateral, join the one pool |
| Submit the result | F5 | Report window opens, or halted before close | Outcome final, or market voided | Before buying stops, the committee may void. Inside the window: submit, finalize with no challenge, or vote. If the window ends with no result, the platform writes the outcome or voids |
| Settle at one rate | F6 | Outcome final | Payout credited | Write one fraction for the whole market, then credit that amount to the balance. If buyers' payments are short, draw up to the lock. If they cover the payout, unlock the unused amount |
| Refund cost paid | F6 | Market voided | Cost paid returned, collateral unlocked | Return cost paid and unlock. Write no fraction |
| Player withdrawal | F7 | Withdrawal requested | USDC returned to the wallet | Withdraw USDC |
| Allocate surplus | None of the seven functions | Full payout leaves a remainder | Surplus shared | Twenty percent to the cover pool, then the rest to the platform or a ranked share to risk capital |
| Claim fees | None of the seven functions | Fees accrued | Platform has taken the fee | Platform claims fees |
| Increase the adjustment pool | None of the seven functions | Explicit platform funding | Adjustment pool increased | A separate platform deposit |

A bounded trading session only decides which signature covers a later purchase. It is not a business process.

### 6.3 Triggering order for one market

```mermaid
flowchart TD
    create["Process: Create and submit for review"] -->|Duplicate rule does not apply| applied["Event: Application submitted"]
    create -->|Duplicate rule| none["Event: No market opened"]
    applied --> review["Process: Platform review"]
    review -->|Pass| live["Event: Market opened"]
    review -->|Does not pass| none
    live --> buy["Process: Buy prediction risk"]
    live --> lock["Process: Lock payout cover"]
    rlock["Event: Risk lock stopped"] --> qrej["Event: Quote refused"]
    close["Event: Buying stopped"] --> qrej
    close --> freeze["Process: Freeze the density"]
    win["Event: Report window opens"] --> result["Process: Submit the result"]
    halt["Event: Halted before close"] --> result
    result -->|No challenge or vote threshold| final["Event: Outcome final"]
    result -->|No agreement| wait["Process: Wait for the platform"]
    wait -->|Platform writes, bond slashed| final
    wait -->|Platform voids, bond not slashed| voided["Event: Market voided"]
    result -->|Committee voids before close| voided
    final --> settle["Process: Settle at one rate"]
    voided --> refund["Process: Refund cost paid"]
    settle --> credited["Event: Payout credited"]
    settle -->|Rate below 1| low["Event: Rate below 1"]
    settle -->|Full payout leaves a remainder| surplus["Event: Surplus conditions hold"]
    surplus --> alloc["Process: Allocate surplus"]
```

Diagram title: Business events trigger business processes, including the branches that change what follows.

Purpose: Show the branches that change the next process of this market. Branches that only end the current purchase or quote are listed in §6.4.

Description: Create and submit for review comes first. Whether the market is a duplicate is a rule: a duplicate never reaches review. Review has two branches, pass and not pass. After a pass, buying and locking run in parallel. Not pass leaves no market. A later attempt is a new application. Risk lock may stop new quotes before buying stops. Buying stopped freezes the density and stops new quotes. It does not submit the result. Result submission finalizes when there is no challenge or a vote reaches the threshold. With no agreement it only waits for the platform, which writes the result or voids. The committee may void only before buying stops. Settlement starts only after the outcome is final. A rate below 1 does not start surplus. A void refunds cost paid and writes no rate.

Assumption: Player deposit, player withdrawal, fee claim, increasing the adjustment pool, and cross-market cover reimbursement are not on this market's sequence. The English names match the model elements.

### 6.4 Branches of each process

The tables follow each use case's main path, alternatives, and exceptions. Refused paths are listed. Paths the product forbids are marked as paths that do not occur, so they are not mistaken for omissions.

**Create and submit for review.** This step has no review branch. The business rule “whether the market is a duplicate” applies here. The same distribution family, the same canonical English title, and the same trading event, when a market is already pending or open, is a duplicate. A translation is not another market.

| Branch | Where it goes | Source |
|---|---|---|
| The rule finds no duplicate | Application submitted. Platform review starts | UC-001 step 2 |
| The rule finds a duplicate | The application is not stored. No market opened. Review does not start | UC-001 2b; BR-017 |

**Platform review.** The only branches are pass and not pass. The later rows are reasons for not pass, not extra processes. After no market opened, the applicant may submit a new application. A submission that did not pass cannot be retried on the same row.

| Branch | Where it goes | Source |
|---|---|---|
| Pass, and the platform identity is the official protocol | Market opened. Buying and locking open together. Fees, the report window, and the bond are copied from the protocol. The applicant does not set them | UC-001 main |
| Not pass: English does not uniquely identify the outcome | No market opened | UC-001 2a |
| Not pass: review finds a duplicate | No market opened. This is still not pass, not another process | UC-001 4c; BR-017 |
| Not pass: review refuses | No market opened | UC-001 4b |
| Not pass: buying was already due to stop | No market opened | UC-001 4a |
| Not pass: the platform identity is not the official protocol | It is not shown as tradable. No market opened | UC-001 5a |

**Player deposit.**

| Branch | Where it goes | Source |
|---|---|---|
| Circle USDC deposit confirms | The balance may pay for a purchase | UJ-001 |
| The mint is not Circle USDC | Deposit rejected. No balance | UC-002 3e |

**Buy prediction risk.** Low coverage is a warning. A purchase the player can pay for is still accepted. With no trading session, the main wallet signs this purchase, and the price rules are the same. The session is not a process.

| Branch | Where it goes | Source |
|---|---|---|
| The player can pay, and the market is still open | Book the cost and the fee, rewrite the density, and receive shares. The default books the fee at the purchase | UC-002 main |
| The listing takes the fee at claim | The purchase charges only the contract cost. The fee is booked when a winning share is claimed. A miss or a void books no fee for that purchase | Product §1.2.7 |
| Coverage is low | The ticket warns. A purchase the player can pay for is still accepted. Theoretical maximum liability does not reject it | UC-002 1a |
| The balance is insufficient | This purchase ends. No shares | UC-002 3b |
| The player requests a sale | The sale is refused. Existing shares stay | UC-002 3d |
| A purchase is attempted after buying stopped | The purchase is rejected | UC-002 3c |
| The region is blocked, or the region cannot be classified and fail-closed is on | The purchase is rejected. Settlement of an existing position is unchanged | UC-008 |
| The region is outside the list, the list is empty, or the region cannot be classified and fail-closed is off | The purchase continues under the branches above | UC-008 1a, 1b, 1c |

**Freeze the density.** When buying stops, the density freezes. No further purchase is accepted, and trading does not reopen.

**Lock payout cover.** If collateral is below the size being covered, the unbacked size does not count as drawable capital. The amount actually locked may still join the pool. Rank does not keep a quote out.

| Branch | Where it goes | Source |
|---|---|---|
| The quote meets the minimum, the market has fewer than 64 quotes, and locking is still open | Lock the collateral and join the one pool | UC-003 main |
| Below the minimum, or it would be the 65th quote | Quote refused | UC-003 1a |
| Risk lock has stopped, or buying has stopped | The new quote is refused. Locks already made stay | UC-003 1b |
| The same lock is pointed at a second market | The second market does not gain that capital | UC-003 2b |
| The region is blocked | The quote is refused | UC-008 |

**Submit the result.** An outside score or price update does not write the result by itself. Evidence may be attached. The evidence does not become the result. An early void is not an early YES on a Bernoulli market.

| Branch | Where it goes | Source |
|---|---|---|
| The family value is submitted inside the window, and nobody challenges | Outcome final. The bond is not slashed | UC-004 main |
| A challenge opens a vote, and one side reaches the threshold | Outcome final. A timely result does not slash the bond | UC-004 3a |
| Before buying stops, the market is halted and the committee voids | Market voided. Cost paid is refunded. This does not write YES | UC-004 1a |
| The committee voids after buying stopped, or a submission arrives before the report window | That action is rejected | UC-004 1d |
| The submission says which line won, rather than the family value | Submission rejected | UC-004 1c |
| A feed updates and nobody submits | The result is not written. Settlement does not start | UC-004 1b |
| The report window ends with no submission, or neither vote side reaches the threshold | Wait for the platform. No automatic extension and no automatic void | UC-004 3b |
| The platform writes the result | Outcome final. The bond is slashed | UC-004 3c |
| The platform voids | Market voided. The bond is not slashed. No payout fraction is written | UC-004 3d |

**Settle at one rate.** A claim before the fraction is written is rejected. The claim uses the fill record. It does not depend on whether the visitor's browser still holds a local copy. A hit is paid the fraction. A miss is paid 0. Every winning share on the market uses the same fraction.

| Branch | Where it goes | Source |
|---|---|---|
| Trading revenue covers the liability | The rate is 1. Risk capital is not drawn. Unused collateral unlocks. Surplus can exist when liability is below trading revenue | UC-003 4a; product §6.0 |
| Trading revenue is short, and payable capital still covers the liability | The rate is still 1. Trading revenue is used first, then risk capital up to the lock, then the allocated adjustment amount. Surplus is zero. Quoted premium from this market is zero | UC-006 2a; product §1.2.1 |
| Liability exceeds payable capital | The rate is below 1. Every winner receives that same rate. Surplus is zero. First-come-first-served does not occur | UC-005 4a |
| Risk capital defaults after locking only part of what it offered | Payable capital counts only the amount locked and received. An amount promised but not locked does not count | Product §11 |
| The market is voided | This process does not run. Refund cost paid runs instead | UC-005 1a |

**Refund cost paid.** The refund equals the money paid at purchase. Risk capital unlocks and is not drawn. No fraction is written. Fees already booked are not confiscated.

**Allocate surplus.** It starts only when the rate is 1 and trading revenue exceeds the liability. Twenty percent goes to the cover pool first.

| Branch | Where it goes | Source |
|---|---|---|
| This market has no risk capital | The rest is platform surplus | UC-006 main |
| This market has risk capital, and none was drawn | The rest is split at the agreed ratio. The risk-capital share is paid down rank, lowest premium then earlier lock, each quote at most its premium, until the share is gone | Product §1.2.1 |
| This market has risk capital, a draw happened, and a remainder still exists | The risk-capital share is weighted by each filled quote | Product §1.2.1 |
| The rate is below 1, or trading revenue is below the liability | This process does not start. Surplus, the cover slice, and quoted premium from this market are all zero | UC-006 2a |

**Claim fees.** A fee booked at purchase stays claimable after a void or a rate below 1. Only the platform may claim it. A trader or a reviewer who claims it is rejected. Fees and platform surplus are not swept into the adjustment pool.

**Increase the adjustment pool.** Only a separate platform deposit increases it. An automatic sweep of fees or surplus does not occur.

**Pay a cumulative loss from the cover pool.** After the platform signs, the uncovered cumulative loss of that risk capital across markets is paid, up to the amount available in the pool, and the same loss is not paid twice. Rank in this market does not decide who is paid first. The payment does not rewrite the cumulative result itself.

**Player withdrawal.** The withdrawal returns to the main wallet. It may happen while other markets are still open. Disconnecting does not cancel an authorized signing limit. Cancelling that limit takes a separate explicit act.



## 7. Traceability

| Model content | Source |
|---|---|
| Seven core functions | Open, funds enter, buy risk, risk capital, committee result, risk settlement, funds leave. The capabilities in PRD §4.1 remain traceable, and they are no longer the cut of the functions |
| Business rules | Probability total of 100%, no sale of shares, one payout fraction, separate ledgers. BR-CPM-001. Not functions |
| Nine roles | PRD §2.1 |
| Business objects | PRD §4.3 |
| Processes and events | Split out of PRD §4.2. Deposit is not inside the buy process. Submitting the result does not contain settlement. Locking does not contain a draw. Surplus, fee claim, and the adjustment deposit are each a process |
| Steps and branches | UC-001 through UC-006; UJ-001 through UJ-005 |

The model adds no capability beyond the baseline. Comments, the region block, and the operations read stay outside the seven core functions.

## 8. Model File

Install [Archi](https://www.archimatetool.com/) 5, or a compatible release, and open

`engineering/01-Product/CPM-Business-Layer.archimate`

The Views folder contains the seven diagrams named in §2. The business functions are the seven core functions. A business process is triggered by a business event and produces a business event when it ends.

This document is Draft. It is derived from PRD-CPM-001 1.0.2, UC-CPM-001 1.0.2, and UJ-CPM-001 1.0.1. It is not yet listed in those documents' related-document tables, and it has not been submitted for baseline review.
