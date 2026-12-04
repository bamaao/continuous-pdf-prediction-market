# System Decomposition Specification

**Document ID:** SYS-DEC-CPM-001
**Version:** 1.0.3
**Status:** Baselined
**Owner:** System Architect
**Author:** Subsystem Architect
**Reviewers:** Architecture Reviewer
**Created:** 2026-12-03
**Last Updated:** 2026-12-03

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-03 | Subsystem Architect | Eight bounded contexts and the allocation of SYS-REQ-CPM-001. |
| 1.0.1 | 2026-12-03 | Subsystem Architect | Closed A-G2-009. The liveness edge and the heartbeat edge name both directions. Catalog's comment support names SUB-READ. |
| 1.0.2 | 2026-12-03 | Subsystem Architect | Closed the remaining part of A-G2-008 and cited IX-024. SUB-READ supports SYS-FR-030. The heartbeat edge is IX-024. |
| 1.0.3 | 2026-12-03 | Subsystem Architect | Related-document pins follow the 1.0.3 correction set. No other statement changed. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | System Architect | Approved | 2026-12-03 |
| Technical Reviewer | Architecture Reviewer | Complete | 2026-12-03 |
| Approver | System Architect | Approved | 2026-12-03 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| SYS-REQ-CPM-001 | System Requirements Specification | 1.0.3 |
| SYS-ARCH-CPM-001 | System Architecture Specification | 1.0.3 |
| SYS-INT-CPM-001 | System Interaction Specification | 1.0.3 |
| ADR-CPM-001 | Architecture Decision Records | 1.0.3 |
| SUB-ARCH-ACC | Participant Access Architecture | 1.0.3 |
| SUB-ARCH-CAT | Market Catalog Architecture | 1.0.3 |
| SUB-ARCH-TRD | Trading Architecture | 1.0.3 |
| SUB-ARCH-RSK | Risk Capital Architecture | 1.0.3 |
| SUB-ARCH-CUS | Custody Architecture | 1.0.3 |
| SUB-ARCH-RES | Resolution Architecture | 1.0.3 |
| SUB-ARCH-READ | Market Read Model Architecture | 1.0.3 |
| SUB-ARCH-NTF | Notification Architecture | 1.0.3 |

# 1. Introduction

This document is the authority for subsystem allocation. Internal structure of each subsystem is in its architecture specification. Interactions are in SYS-INT-CPM-001.

# 2. Decomposition Principles

1. One bounded context is one logical subsystem.
2. The boundary follows domain responsibility, data ownership, and the transaction that must be atomic.
3. Screens, tables, and crate names do not define the boundary. ADR-002.
4. A shared process may host several ports. It does not merge aggregates.
5. A commercial formula has one owner in BR-CPM-001. Allocation names the subsystem that enforces the rule.
6. Security and deployment concerns are reconciled with these contexts. They do not replace them.

# 3. System Capability Inventory

| Capability | Product | Primary subsystem |
|---|---|---|
| CAP-001 Identity and USDC custody | PRD §4.1 | SUB-ACC for identity, SUB-CUS for USDC |
| CAP-002 Application, duplicate control, review | PRD §4.1 | SUB-CAT |
| CAP-003 Probability discovery | PRD §4.1 | SUB-TRD |
| CAP-004 Outcome-set purchase and claim | PRD §4.1 | SUB-TRD and SUB-CUS |
| CAP-005 Tail underwriting | PRD §4.1 | SUB-RSK |
| CAP-006 Accountable resolution | PRD §4.1 | SUB-RES |
| CAP-007 One-rate settlement, refund, surplus, fees | PRD §4.1 | SUB-RES for the rate, SUB-CUS for value |
| CAP-008 Language, region, comments, operations visibility | PRD §4.1 | SUB-CAT, SUB-READ, SUB-NTF |

CAP-001 is the only product capability with two primary subsystems, because identity and custody are different aggregates. The split matches SYS-FR-001 and SYS-FR-002.

# 4. Subsystem Inventory

| ID | Name | Bounded context | Architecture |
|---|---|---|---|
| SUB-ACC | Participant Access | BC-ACC | SUB-ARCH-ACC |
| SUB-CAT | Market Catalog | BC-CAT | SUB-ARCH-CAT |
| SUB-TRD | Trading | BC-TRD | SUB-ARCH-TRD |
| SUB-RSK | Risk Capital | BC-RSK | SUB-ARCH-RSK |
| SUB-CUS | Custody | BC-CUS | SUB-ARCH-CUS |
| SUB-RES | Resolution | BC-RES | SUB-ARCH-RES |
| SUB-READ | Market Read Model | BC-READ | SUB-ARCH-READ |
| SUB-NTF | Notification | BC-NTF | SUB-ARCH-NTF |

The web client, the CLI, the trading gateway, and the indexer are deployment units. They are not subsystems.

# 5. Subsystem Definitions

## SUB-ACC: Participant Access

### Purpose

Bind a wallet public key to a query credential.

### Bounded Context

BC-ACC. One context.

### Context Relationships

Customer-supplier upstream of SUB-CAT for the public key. Separate ways from SUB-TRD. ADR-003.

### Responsibilities

Issue and end the query credential. Refuse any use of that credential as a spend authority.

### Scope

SIWS sign-in and the query JWT.

### Out of Scope

Trading session, USDC, region block lists, market creation.

### Inputs

A wallet signature over a SIWS statement whose purpose is query.

### Outputs

A query credential, or no credential.

### Data Ownership

The query credential.

### Dependencies

EXT-001 Wallet.

### Exposed Interfaces

Web routes that issue and end the credential. The credential is not an instruction.

### Quality Requirements

SYS-FR-001. The part of SYS-NFR-005 that keeps a browser session from being a vault key.

### Related System Requirements

SYS-FR-001. Supporting role on SYS-FR-004.

## SUB-CAT: Market Catalog

### Purpose

Hold the application, the review decision, the canonical listing, comments, and the region block.

### Bounded Context

BC-CAT.

### Context Relationships

Downstream of SUB-ACC. Upstream of SUB-TRD, SUB-RSK, and SUB-READ for listing text. Downstream of SUB-READ for the comment liveness fact only. Translation rules are SYS-ARCH-CPM-001 §4.6. IX-022 is that fact.

### Responsibilities

Accept applications, enforce one event key, record review, publish canonical English, hide blocked regions, store comments and optional translations.

### Scope

Off-chain identity of a prediction market and the decision that asks Trading and Risk to open.

### Out of Scope

Density, the risk pool, USDC balances, the recovery rate.

### Inputs

Application payload, review command, comment, country header, optional locale and cover.

### Outputs

Application status, listing, hide decision, comment list.

### Data Ownership

Listing application, listing, comment, review log.

### Dependencies

SUB-ACC for the applicant public key. SUB-READ for IX-022, and only the fact that the market id is indexed. PostgreSQL. The signed create is performed by the reviewer through SUB-TRD. The catalog row does not open the market by itself.

### Exposed Interfaces

`/v1/listings`, `/v1/listings/applications`, `/v1/review`, `/v1/markets/{market}/comments`, `/v1/tags`, listing media.

### Quality Requirements

SYS-NFR-007, SYS-NFR-009, and Could-priority SYS-FR-030.

### Related System Requirements

SYS-FR-004, SYS-FR-005, SYS-FR-006, SYS-FR-025, SYS-FR-026, SYS-FR-030. Supporting SYS-FR-007 and SYS-NFR-003 for the requested grid.

## SUB-TRD: Trading

### Purpose

Run price discovery for one prediction market and bound the trading session.

### Bounded Context

BC-TRD.

### Context Relationships

Downstream of SUB-CAT. Upstream of SUB-RSK, SUB-CUS, SUB-RES, SUB-READ, and SUB-NTF as in the context map. Separate ways from SUB-ACC.

### Responsibilities

Lock the family, initialize and rewrite the density, accept buys, reject sells, freeze at close, enforce soft solvency, own the receipted fill and the trading session.

### Scope

The market program and the fast-path buy.

### Out of Scope

Query JWT, listing prose, quote ranking, vault accounting policy, the recovery rate.

### Inputs

Approved market parameters, signed buys, session open and revoke, close time.

### Outputs

Density, positions, receipts, session state, cost and fee amounts for custody.

### Data Ownership

Market book, trading session, receipted fill.

### Dependencies

Fast trading path, settlement chain, custody for the debit, catalog for the approved parameters.

### Exposed Interfaces

Market-program instructions, including `buy_set` and `buy_skellam_set`. `sell_set` and `sell_skellam_set` are exposed only as rejecting instructions. The trading gateway forwards signed transactions and is not the owner.

### Quality Requirements

SYS-NFR-001, SYS-NFR-003, SYS-NFR-010, SYS-FR-028.

### Related System Requirements

SYS-FR-003, SYS-FR-007, SYS-FR-008, SYS-FR-009, SYS-FR-010, SYS-FR-011, SYS-FR-012, SYS-FR-013, SYS-FR-028. Supporting SYS-FR-005, SYS-FR-014, SYS-NFR-006.

## SUB-RSK: Risk Capital

### Purpose

Underwrite one prediction market with one pool.

### Bounded Context

BC-RSK.

### Context Relationships

Downstream of SUB-CAT and SUB-TRD. Upstream of SUB-CUS for lock amounts. Upstream of SUB-READ for pool accounts.

### Responsibilities

Open the pool with trading, accept up to 64 quotes, rank only for reward, lock collateral for this market only.

### Scope

The risk program.

### Out of Scope

Density, another market's collateral, the recovery-rate formula.

### Inputs

Market id, close time, signed quote, cancel of an unfilled quote.

### Outputs

Pool membership and locked amounts.

### Data Ownership

The risk pool and its quotes.

### Dependencies

SUB-CUS to lock USDC. SUB-TRD for close time.

### Exposed Interfaces

`open_book`, `quote`, `fill_next`, `cancel_unfilled` on the risk program.

### Quality Requirements

SYS-NFR-006. SYS-NFR-002 applies to its settlement-chain fund movement.

### Related System Requirements

SYS-FR-015. Supporting SYS-FR-005, SYS-FR-012, SYS-FR-014.

## SUB-CUS: Custody

### Purpose

Hold and move USDC.

### Bounded Context

BC-CUS.

### Context Relationships

Downstream of SUB-TRD, SUB-RSK, and SUB-RES. Conformist to amounts and to the published recovery rate. Upstream of SUB-READ for balance projections.

### Responsibilities

Deposit, withdraw of available funds, lock and release, fee ledger, payout, refund of cost paid, surplus pots, capped adjustment tap. Refuse a withdraw from the operations screen.

### Scope

The vault program.

### Out of Scope

Pricing, ranking, writing the recovery rate, listing text.

### Inputs

Signed value instructions and cross-program calls carrying amounts. The published rate or refund decision.

### Outputs

User vault balances and market ledgers.

### Data Ownership

User vault, fee ledger, surplus pots, adjustment pool, cover pool.

### Dependencies

Circle USDC mint. The rate published by SUB-RES. BR-008, BR-010, BR-011, and BR-012 are the rules it applies without restating them.

### Exposed Interfaces

Vault instructions for deposit, withdraw, locks, bonds, fees, payout, refund, and surplus. The program is not delegated to the fast path.

### Quality Requirements

SYS-NFR-002, the fee-claim and withdraw parts of SYS-NFR-005, SYS-FR-024.

### Related System Requirements

SYS-FR-002, SYS-FR-021, SYS-FR-022, SYS-FR-023, SYS-FR-024. Supporting SYS-FR-009, SYS-FR-015, SYS-FR-017, SYS-FR-018, SYS-FR-019, SYS-FR-020, SYS-FR-029.

## SUB-RES: Resolution

### Purpose

Record one realized outcome and one recovery rate, or a void or explicit failure.

### Bounded Context

BC-RES.

### Context Relationships

Downstream of SUB-TRD for domain and window. Upstream of SUB-CUS for the settlement instruction. Upstream of SUB-READ and SUB-NTF.

### Responsibilities

Committee submit, challenge, vote, wait when a vote misses both thresholds, platform timeout, write the rate before payout, declare void or explicit failure.

### Scope

The resolution program.

### Out of Scope

Oracle updates, density, USDC movement except by instructing custody, automatic failed resolution.

### Inputs

Signed submit, challenge, vote, finalize, void, and platform actions. Evidence reference.

### Outputs

Resolution case, including the rate or the void or explicit-failure decision.

### Data Ownership

The resolution case, including the stored recovery rate and the evidence attachment bytes. The Market API may store those bytes. Catalog and the read model do not own them. The hash on the case is the reference settlement uses.

### Dependencies

SUB-TRD for the window and domain. SUB-CUS for bonds and for applying the published decision. BR-008 for the rate.

### Exposed Interfaces

`open`, `submit_result`, `challenge`, `vote`, `finalize`, `void_resolution`, `admin_submit_result`, `admin_void_resolution`.

### Quality Requirements

SYS-NFR-002 and SYS-NFR-009.

### Related System Requirements

SYS-FR-016, SYS-FR-017, SYS-FR-018, SYS-FR-019, SYS-FR-020. Supporting SYS-FR-013 and SYS-FR-022.

## SUB-READ: Market Read Model

### Purpose

Answer queries without becoming a ledger.

### Bounded Context

BC-READ.

### Context Relationships

Downstream anti-corruption layer over SUB-TRD, SUB-RSK, SUB-CUS, and SUB-RES. Downstream of SUB-CAT for listing text.

### Responsibilities

Project chain state, display coverage, show portfolio and public result, show the operations figures, keep the fill journal for replay display, and expose lag.

### Scope

Indexer, quote preview, and the query routes.

### Out of Scope

Accepting a fill, moving USDC, writing the outcome, owning canonical English.

### Inputs

Chain accounts, fill receipts for the journal, listing fields, heartbeat reads.

### Outputs

Query responses and WebSocket display. Coverage is display only.

### Data Ownership

Projection rows and the fill journal.

### Dependencies

The four chain contexts, SUB-CAT for listing text, SUB-NTF for the heartbeat this context displays through IX-024, `crates/math`, PostgreSQL. It supplies SUB-CAT only the liveness fact in IX-022. It displays optional locale through IX-015.

### Exposed Interfaces

`/v1/markets`, `/v1/owners/{owner}/positions`, `/v1/owners/{owner}/vault`, `/v1/ops/status`, `/v1/health`, and the market WebSocket.

### Quality Requirements

Supporting SYS-NFR-007 and SYS-NFR-010. Owner of SYS-NFR-013 and SYS-OP-002.

### Related System Requirements

Owner of SYS-FR-014, SYS-FR-027, and SYS-FR-029. Supporting SYS-FR-010, SYS-FR-026, SYS-FR-028, SYS-FR-030, SYS-NFR-007, and SYS-NFR-010. SYS-FR-026 support is IX-022 only. SYS-FR-030 support is the display card in IX-015 only.

## SUB-NTF: Notification

### Purpose

Record heartbeat and inbox events without recording capital.

### Bounded Context

BC-NTF.

### Context Relationships

Downstream anti-corruption layer of SUB-TRD and SUB-RES lifecycle signals. Read by SUB-READ.

### Responsibilities

Append `{ts, kind, market}`. Record the keeper heartbeat. Do not store balances or density.

### Scope

`crates/notify`.

### Out of Scope

A message broker, a second inbox model, any USDC field.

### Inputs

Keeper and service calls that name a kind and a market.

### Outputs

Heartbeat and inbox feed.

### Data Ownership

Heartbeat and inbox events.

### Dependencies

The local file. This context provides the heartbeat to SUB-READ through IX-024. It does not read projections.

### Exposed Interfaces

In-process write API. HTTP read is `/v1/notify` on the Market API, which is a port and not a second owner.

### Quality Requirements

SYS-NFR-013. The file must be the one the operations read uses. R-ARCH-002.

### Related System Requirements

Supporting SYS-FR-029 and SYS-NFR-013. No primary SYS-FR, because the product requirement is the operations view, which SUB-READ owns.

# 6. Subsystem Dependency Matrix

A cell is read from the row toward the column. Provider means the row supplies that column. Consumer means the row depends on that column. A dash means no dependency.

| Subsystem | ACC | CAT | TRD | RSK | CUS | RES | READ | NTF |
|---|---|---|---|---|---|---|---|---|
| SUB-ACC | — | Provider | — | — | — | — | — | — |
| SUB-CAT | Consumer | — | Provider | Provider | — | — | Provider of listing text, and consumer of a liveness fact | — |
| SUB-TRD | — | Consumer | — | Provider | Provider | Provider | Provider | Provider |
| SUB-RSK | — | Consumer | Consumer | — | Provider | — | Provider | — |
| SUB-CUS | — | — | Consumer | Consumer | — | Consumer | Provider | — |
| SUB-RES | — | — | Consumer | — | Provider | — | Provider | Provider |
| SUB-READ | — | Consumer of listing text, and provider of a liveness fact | Consumer | Consumer | Consumer | Consumer | — | Consumer |
| SUB-NTF | — | — | Consumer | — | — | Consumer | Provider of the heartbeat | — |

SUB-TRD's row is Provider toward RSK because Trading supplies close time. SUB-RSK's row is Consumer of TRD. Both statements match. IX-020 is that edge.

SUB-CAT's row toward READ is provider of listing text and consumer of a liveness fact. SUB-READ's row toward CAT is the opposite pair. Both statements match. IX-015 and IX-022 are those edges.

SUB-NTF's row is Provider of the heartbeat toward READ. SUB-READ's row is Consumer of NTF. Both statements match. IX-024 is that edge. Notification does not consume the read model.

# 7. System Requirement Allocation Matrix

SYS-REQ-CPM-001 §9 is the same allocation, with acceptance identifiers. The owners are repeated here so the decomposition can be read on its own. Where the two disagree, SYS-REQ-CPM-001 §9 wins and this section must be corrected.

| Owner | Requirements |
|---|---|
| SUB-ACC | SYS-FR-001 |
| SUB-CAT | SYS-FR-004, SYS-FR-005, SYS-FR-006, SYS-FR-025, SYS-FR-026, SYS-FR-030, SYS-NFR-007 |
| SUB-TRD | SYS-FR-003, SYS-FR-007, SYS-FR-008, SYS-FR-009, SYS-FR-010, SYS-FR-011, SYS-FR-012, SYS-FR-013, SYS-FR-028, SYS-NFR-001, SYS-NFR-003, SYS-NFR-010 |
| SUB-RSK | SYS-FR-015, SYS-NFR-006 |
| SUB-CUS | SYS-FR-002, SYS-FR-021, SYS-FR-022, SYS-FR-023, SYS-FR-024 |
| SUB-RES | SYS-FR-016, SYS-FR-017, SYS-FR-018, SYS-FR-019, SYS-FR-020, SYS-NFR-009 |
| SUB-READ | SYS-FR-014, SYS-FR-027, SYS-FR-029, SYS-NFR-013, SYS-OP-002 |
| SUB-NTF | No primary functional requirement. Supporting SYS-FR-029 and SYS-NFR-013 |
| Cross-cutting | SYS-NFR-002, SYS-NFR-004, SYS-NFR-005, SYS-NFR-008, SYS-NFR-011, SYS-NFR-012, SYS-OP-001, SYS-OP-003 |

| ID | Accountable statement |
|---|---|
| SYS-NFR-002 | Settlement-chain actions of SUB-CUS, SUB-RES, and SUB-RSK. None of them may apply the 10 ms fill budget to those actions. |
| SYS-NFR-004 | No subsystem adds a monthly availability percentage. |
| SYS-NFR-005 | Session in SUB-TRD, fee claim and withdraw in SUB-CUS, platform timeout in SUB-RES, live-listing gate in SUB-CAT. |
| SYS-NFR-008 | Documents cite BR-CPM-001. |
| SYS-NFR-011 | No subsystem claims a conformance level. |
| SYS-NFR-012 | The web client deployment unit. |
| SYS-FR-026 | SUB-CAT owns the comment. SUB-READ supports it with the liveness fact in IX-022. |
| SYS-FR-030 | SUB-CAT owns the locale strings and the cover. SUB-READ supports display through IX-015. |
| SYS-OP-001 | ACT-007, SUB-READ, and SUB-NTF. |
| SYS-OP-003 | The same constraint as SYS-NFR-004. |

# 8. Cross-Subsystem Responsibilities

| Responsibility | Accountable | Supporting | Why it is split |
|---|---|---|---|
| Open trading and the risk auction together | SUB-CAT for the decision and the lobby gate | SUB-TRD and SUB-RSK perform the opens | One product action, two chain aggregates |
| Debit a buy | SUB-TRD for the price and the receipt | SUB-CUS debits the payer's USDC for the cost and the fee. IX-007 | Price and cash are different models |
| Comment on an indexed market | SUB-CAT stores the comment | SUB-READ supplies IX-022 and does not store the comment | A comment is not a projection write |
| Settlement payout | SUB-RES for the rate | SUB-CUS for the transfer | Custody must not recompute the rate |
| Receipt durability | SUB-TRD for the receipt | SUB-READ for journal replay | The journal is not the receipt |
| Operations screen | SUB-READ for the figures | SUB-NTF for heartbeat, SUB-CUS to refuse withdraw | Display, alert, and custody stay apart |
| Identity on every action | SUB-ACC for the query credential | Other contexts store the same public key | One key, many aggregates |

# 9. Architecture Constraints

UI routes, PostgreSQL tables, and Rust crates must not be used to move a responsibility to a different subsystem. A new table in the Market API does not make the read model the owner of USDC. A new instruction does not make Trading the owner of the recovery rate.

# 10. Decomposition Decisions

| Decision | Record |
|---|---|
| Eight contexts | ADR-002 |
| Session split | ADR-003 |
| Region stays on the listing | ADR-008 |
| Keeper is an actor, not a context | The keeper holds no aggregate. It invokes Trading and Resolution and writes Notification. |
| Gateway is a forwarder, not a context | SYS-ARCH-CPM-001 APP-GW |
| No shared kernel | SYS-ARCH-CPM-001 §4.6 |
