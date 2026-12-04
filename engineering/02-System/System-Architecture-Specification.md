# System Architecture Specification

**Document ID:** SYS-ARCH-CPM-001
**Version:** 1.0.3
**Status:** Baselined
**Owner:** System Architect
**Author:** System Architect
**Reviewers:** Architecture Reviewer
**Created:** 2026-12-03
**Last Updated:** 2026-12-03

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-03 | System Architect | System architecture for the implemented product, allocated to eight bounded contexts. |
| 1.0.1 | 2026-12-03 | System Architect | Context-map rows for close time, the resolution window, the comment liveness fact, and the buy debit cite IX-020, IX-023, IX-022, and IX-007. |
| 1.0.2 | 2026-12-03 | System Architect | Closed A-G2-010. The context map names the heartbeat read as IX-024. R-ARCH-002 keeps the inbox payload and the heartbeat record distinct. |
| 1.0.3 | 2026-12-03 | System Architect | Closed A-G2-011. CMP-NTF states the heartbeat fields and keeps the inbox payload separate. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | System Architect | Approved | 2026-12-03 |
| Technical Reviewer | Architecture Reviewer | Complete | 2026-12-03 |
| Approver | Chief Architect | Approved | 2026-12-03 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| SYS-REQ-CPM-001 | System Requirements Specification | 1.0.3 |
| SYS-CTX-CPM-001 | System Context Specification | 1.0.3 |
| SYS-DEC-CPM-001 | System Decomposition Specification | 1.0.3 |
| SYS-INT-CPM-001 | System Interaction Specification | 1.0.3 |
| TECH-ARCH-CPM-001 | Technology Architecture Specification | 1.0.3 |
| ADR-CPM-001 | Architecture Decision Records | 1.0.3 |
| PRD-CPM-001 | Product Requirements Document | 1.0.2 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |

# 1. Introduction

## 1.1 Purpose

Describe how the complete system is organized so that the system requirements can be met, and record the structural decisions that later phases must keep.

## 1.2 Scope

Logical architecture, bounded contexts, application placement, data ownership, integration, and security boundaries. Network zones, subnets, and machine sizes are Phase 3. Subsystem internals are the subsystem architecture specifications. Commercial arithmetic stays in BR-CPM-001.

## 1.3 Architectural Objectives

1. Keep one public fill history and one USDC custody path.
2. Keep catalog, comments, and translations off the settlement path.
3. Give each domain model one owner.
4. Let several contexts share a process without sharing an aggregate.
5. Leave the operations screen unable to move funds.

## 1.4 References

SYS-REQ-CPM-001 1.0.3. ADR-001 through ADR-008.

# 2. Architecture Drivers

## 2.1 Business Drivers

The product sells outcome sets on a locked distribution family, underwrites each prediction market with one pool, and settles with one recovery rate or a refund of cost paid. Review opens trading and the risk auction together. Sells are closed.

## 2.2 Functional Requirements

SYS-FR-001 through SYS-FR-030. The allocation is SYS-DEC-CPM-001 §7 and SYS-REQ-CPM-001 §9. This architecture covers every row. Could-priority SYS-FR-030 is owned by Market Catalog. SUB-READ supports its display through IX-015.

## 2.3 Quality Attributes

| Attribute | Driver | Architectural response |
|---|---|---|
| Fill latency | SYS-NFR-001, under 10 ms on the fast path, excluding the person's network outside that path | Delegated trading book and a gateway that only forwards. |
| Settlement class | SYS-NFR-002 | Custody, resolution, votes, and fund movement stay on Solana and are not judged by the fill budget. |
| Fill durability | SYS-FR-028, SYS-CON-007 | The receipt defines the fill. The journal can replay density. A checkpoint does not define the fill. |
| Isolation | SYS-NFR-006 | One pool and one density per market. Custody does not pool collateral across markets. |
| Authority | SYS-NFR-005 | Session buys are bounded. Platform keys claim fees and write timeout. The operations screen is read-only. |
| Public fills | SYS-NFR-010 | The trading path is public. The read model is a projection. |
| No invented SLO | SYS-NFR-004, SYS-NFR-011 | No monthly availability percentage and no accessibility conformance level. |

## 2.4 Technical Constraints

SYS-CON-001 through SYS-CON-008. Technology constraints TC-001 through TC-004 in TECH-ARCH-CPM-001.

## 2.5 Architecture Risks

| ID | Risk | Treatment |
|---|---|---|
| R-ARCH-001 | `POST /v1/review` authorizes by comparing the submitted reviewer public key with an allowlist. The Market API does not check a wallet signature on that HTTP call. The create that opens the market is a separate signed chain transaction. A caller who can reach the API and who knows an allowlisted key can record a review decision. | Recorded here. Phase 3 must not expose that route as an open public write without a further control. The signed create remains mandatory for a live market under SYS-FR-005. This baseline does not add a new product requirement. |
| R-ARCH-002 | Notification state is a local file. Two hosts that do not share the file show different heartbeats. | Phase 3 places the file with the keeper and the Market API that reads it. The inbox payload stays `{ts, kind, market}`. The heartbeat record stays slot, time, last action, market, and ok. Neither record carries a balance. |
| R-ARCH-003 | Older narrative documents name Redis, NATS, yellowstone-grpc, and an OpenTelemetry stack that the build does not include. | ADR-006. Those names are not this architecture. |
| R-ARCH-004 | Projection lag can disagree with the latest receipt for a short time. | The read model must expose lag. It must not be treated as the receipt. SYS-FR-027 and SYS-NFR-010. |

# 3. Architecture Overview

## 3.1 Architectural Style

The runtime style is a hybrid of on-chain programs and a modular off-chain service, not a microservice mesh and not an off-chain matching engine.

On-chain, four programs are the consistency boundaries for trading, risk, custody, and resolution. Off-chain, one Market API process hosts several logical ports, an indexer builds projections, a gateway forwards signed buys, and a library computes previews. ADR-001 and ADR-002 record the choice.

The style is justified by the drivers: fills must be public chain receipts, custody must not sit on the fast path, and catalog text must not become a second market. A microservice split would add a broker the product does not require and the build does not contain. A monolith that priced fills in PostgreSQL would violate SYS-CON-007.

Domain-Driven Design still applies. Each logical subsystem below is one bounded context. Colocation is a deployment choice under Phase 3 and does not merge contexts.

## 3.2 Architecture Principles

| ID | Principle |
|---|---|
| AP-001 | The chain account is the ledger. PostgreSQL is catalog and projection. |
| AP-002 | One bounded context owns each aggregate. |
| AP-003 | A preview uses `crates/math` and does not accept a fill. |
| AP-004 | Commercial rules are cited, not copied. |
| AP-005 | A screen is not a subsystem. A crate is not a subsystem. |
| AP-006 | Query credentials do not spend. Trading sessions do not withdraw. |
| AP-007 | Do not document a component the build does not contain unless a product constraint names it. |

## 3.3 System Context

The context in SYS-CTX-CPM-001 is the context of this architecture. External actors ACT-001 through ACT-007. External systems EXT-001 through EXT-005. Trust boundaries TB-001 through TB-006.

## 3.4 High-Level Architecture Diagram

```mermaid
flowchart TB
    web["Web client"]
    cli["CLI and keeper"]
    wallet["Wallet"]
    api["Market API"]
    gw["Trading gateway"]
    idx["Indexer"]
    pg["PostgreSQL"]
    ntf["Notification log"]
    mkt["Trading program"]
    rsk["Risk program"]
    vlt["Custody program"]
    res["Resolution program"]
    er["Fast trading path"]
    l1["Settlement chain"]

    wallet --> web
    wallet --> cli
    web --> api
    web --> gw
    cli --> l1
    cli --> ntf
    api --> pg
    api --> ntf
    idx --> pg
    idx --> l1
    gw --> er
    mkt --> er
    mkt --> l1
    rsk --> l1
    vlt --> l1
    res --> l1
    er --> l1
```

The web client never opens PostgreSQL. The gateway never holds a trading key. Funds programs are not delegated to the fast path.

# 4. Logical Architecture

## 4.1 Logical Components

Logical components are the bounded contexts. They are specified as subsystems in SYS-DEC-CPM-001.

| Component ID | Name | Subsystem |
|---|---|---|
| BC-ACC | Participant Access | SUB-ACC |
| BC-CAT | Market Catalog | SUB-CAT |
| BC-TRD | Trading | SUB-TRD |
| BC-RSK | Risk Capital | SUB-RSK |
| BC-CUS | Custody | SUB-CUS |
| BC-RES | Resolution | SUB-RES |
| BC-READ | Market Read Model | SUB-READ |
| BC-NTF | Notification | SUB-NTF |

## 4.2 Responsibilities

| Context | Responsibility |
|---|---|
| BC-ACC | Query credential for a wallet public key. |
| BC-CAT | Application, review decision, canonical listing, region block, comments, optional translation. |
| BC-TRD | Family, density, buys, trading session, close, receipted fills. |
| BC-RSK | One pool per market, quotes, rank for reward only, 64-quote cap. |
| BC-CUS | USDC vault, fees, payout, refund, surplus pots, adjustment tap. |
| BC-RES | Realized outcome, challenge, vote, platform timeout, one recovery rate, void. |
| BC-READ | Projections, coverage display, portfolio read, operations read. |
| BC-NTF | Heartbeat and inbox records. |

## 4.3 Component Relationships

Relationships are the context map in §4.6. Dependency direction for deployment is SYS-DEC-CPM-001 §6.

## 4.4 Logical Data Flows

```mermaid
flowchart LR
    app["Application"] --> review["Review decision"]
    review --> book["Trading book and one risk pool"]
    book --> receipt["Receipted fill"]
    receipt --> density["Rewritten density"]
    receipt --> vault["USDC ledgers"]
    book --> outcome["Realized outcome"]
    outcome --> rate["One recovery rate or void"]
    rate --> vault
    receipt --> proj["Projection and journal"]
    book --> hb["Heartbeat and inbox"]
```

Coverage display reads the book and the pool and writes nothing.

## 4.5 Bounded Contexts

| Context ID | Name | Subsystem | Responsibility | Language owner | Data owned |
|---|---|---|---|---|---|
| BC-ACC | Participant Access | SUB-ACC | Query sign-in | SUB-ARCH-ACC §5.1 | Query credential |
| BC-CAT | Market Catalog | SUB-CAT | Listing lifecycle and comments | SUB-ARCH-CAT §5.1 | Application, listing, comment |
| BC-TRD | Trading | SUB-TRD | Price discovery and sessions | SUB-ARCH-TRD §5.1 | Market book, trading session, receipted fill |
| BC-RSK | Risk Capital | SUB-RSK | One pool | SUB-ARCH-RSK §5.1 | Risk pool and quotes |
| BC-CUS | Custody | SUB-CUS | USDC | SUB-ARCH-CUS §5.1 | User vault and market ledger |
| BC-RES | Resolution | SUB-RES | Outcome and rate | SUB-ARCH-RES §5.1 | Resolution case |
| BC-READ | Market Read Model | SUB-READ | Queries | SUB-ARCH-READ §5.1 | Projections and fill journal |
| BC-NTF | Notification | SUB-NTF | Operator and user alerts | SUB-ARCH-NTF §5.1 | Heartbeat and inbox event |

Each context is exactly one logical subsystem. Ubiquitous language is owned by that subsystem architecture and adopts PRD-CPM-001 §4.6 without changing those definitions.

## 4.6 Context Map

```mermaid
flowchart LR
    acc["BC-ACC"]
    cat["BC-CAT"]
    trd["BC-TRD"]
    rsk["BC-RSK"]
    cus["BC-CUS"]
    res["BC-RES"]
    read["BC-READ"]
    ntf["BC-NTF"]

    acc -->|public key| cat
    cat -->|approved parameters| trd
    cat -->|open market id| rsk
    trd -->|close time| rsk
    trd -->|cost and fee| cus
    rsk -->|lock amount| cus
    trd -->|domain and window| res
    read -->|liveness| cat
    res -->|rate or refund| cus
    trd -->|accounts| read
    rsk -->|accounts| read
    cus -->|accounts| read
    res -->|accounts| read
    cat -->|listing text| read
    trd -->|lifecycle kind| ntf
    res -->|lifecycle kind| ntf
    ntf -->|heartbeat| read
```

| Upstream | Downstream | Type | Translation rule |
|---|---|---|---|
| BC-ACC | BC-CAT | Customer-Supplier | Catalog stores the wallet public key. It does not import the query JWT and does not treat the JWT as a spend signature. |
| BC-CAT | BC-TRD | Customer-Supplier | Anti-corruption. Trading accepts family, prior, domain, grid, close time, and report-open time. It does not import application status names. |
| BC-CAT | BC-RSK | Customer-Supplier | Anti-corruption. Risk accepts the market id and the fact that the auction opens with trading. It does not import listing text. |
| BC-TRD | BC-RSK | Customer-Supplier | IX-020. Published close time and market id, read from the trading market account. Risk does not import density and does not store a second close time. |
| BC-TRD | BC-CUS | Customer-Supplier | IX-007. Conformist to the signed cost and fee. Custody debits the payer and does not price the set. |
| BC-RSK | BC-CUS | Customer-Supplier | Conformist to the locked amount. Custody does not rank quotes. |
| BC-TRD | BC-RES | Customer-Supplier | IX-023. Anti-corruption. Resolution reads market id, outcome domain, and report window from the trading market account. It does not import density. |
| BC-RES | BC-CUS | Customer-Supplier | Conformist to the published rate, refund, or surplus instruction. Custody does not recompute the rate. BR-008 remains the rule. |
| BC-TRD, BC-RSK, BC-CUS, BC-RES | BC-READ | Anti-corruption layer | The read model keeps projection types. Chain accounts are translated. The projection is not a ledger. |
| BC-CAT | BC-READ | Customer-Supplier | IX-015. Conformist to canonical English, optional locale, and the cover used for the display card. Locale does not enter capital. |
| BC-READ | BC-CAT | Customer-Supplier | IX-022. Anti-corruption. Catalog accepts only a liveness fact for one market id, used to admit a comment under IX-021. Density and balances are not imported. |
| BC-TRD, BC-RES | BC-NTF | Anti-corruption layer | IX-016. An inbound lifecycle signal is stored as the inbox record `{ts, kind, market}` only. The heartbeat record is a separate aggregate. |
| BC-NTF | BC-READ | Customer-Supplier | IX-024. Anti-corruption. The read model accepts the current heartbeat only: slot, time, last action, market, and ok. It does not import inbox events, density, or balances. Absence is not a healthy heartbeat. |

BC-ACC and BC-TRD are separate ways. The query credential and the trading session are different aggregates and do not share a model. ADR-003.

No shared kernel is declared.

# 5. Application Architecture

## 5.1 Applications

| Application ID | Application | Binds contexts |
|---|---|---|
| APP-WEB | `apps/web` Next.js | Presents all contexts. Hosts the SIWS routes for BC-ACC. |
| APP-CLI | `crates/cli` | Keeper and operator commands against BC-TRD, BC-RSK, BC-RES, and BC-CUS. Writes the BC-NTF heartbeat. |
| APP-API | `market-api` in `readpath` | Ports for BC-CAT, BC-READ, and the read side of BC-NTF. |
| APP-IDX | `indexer` in `readpath` | Builds BC-READ projections. |
| APP-GW | `trading-gateway` | Forwards signed transactions for BC-TRD. Owns no aggregate. |

## 5.2 Services

| Service | Program | Context |
|---|---|---|
| SVC-MKT | `programs/market` | BC-TRD |
| SVC-RSK | `programs/risk` | BC-RSK |
| SVC-VLT | `programs/vault` | BC-CUS |
| SVC-RES | `programs/resolution` | BC-RES |

## 5.3 Modules

| Module | Role |
|---|---|
| `crates/math` and `crates/math-wasm` | Shared pricing implementation. Not a context. |
| `crates/services/quote` | In-memory preview for BC-READ. |
| `crates/journal` | Fill-journal record used by BC-READ under SYS-FR-028. |
| `crates/notify` | BC-NTF log. |
| `crates/client` | Instruction encoding for the CLI and services. |
| `packages/sdk` | Browser-side SIWS and client calls. |

## 5.4 Communication Model

Synchronous HTTPS for queries and catalog commands. WebSocket for display. Signed chain transactions for ledger changes. In-process calls inside `readpath` between the HTTP port and the notification log. No broker. Details, timeouts, and idempotency are SYS-INT-CPM-001.

## 5.5 Application component definitions

| ID | Name | Responsibility | Inputs | Outputs | Dependencies | Data ownership | Security boundary | Related requirements |
|---|---|---|---|---|---|---|---|---|
| CMP-WEB | Web client | Human workflows | Wallet signatures, API data | Signed transactions, catalog commands | APP-API, APP-GW, wallet | None of the ledgers | TB-001, TB-002, TB-003 | SYS-IF-006, SYS-NFR-012 |
| CMP-CLI | CLI and keeper | Lifecycle writes and heartbeat | Operator key, clock | Chain transactions, heartbeat | Solana RPC, BC-NTF | None | Operator key stays outside the browser | SYS-IF-007, SYS-OP-001 |
| CMP-API | Market API | Catalog and query HTTP | JSON, country header | JSON, WebSocket | PostgreSQL, BC-NTF | Catalog rows and projections through repositories | TB-002. Review allowlist is R-ARCH-001 | SYS-FR-004, SYS-FR-025, SYS-FR-027 |
| CMP-IDX | Indexer | Projection updates | Chain account changes | Projection rows | Solana RPC, PostgreSQL | Writes BC-READ | Read-only toward the chain | SYS-OP-002 |
| CMP-GW | Trading gateway | Forward signed buys | Signed transactions | Receipts from the fast path | Fast-path RPC | None | Does not hold keys. TC-002 | SYS-IF-003, SYS-NFR-001 |
| CMP-MKT | Trading program | Book and session | Signed instructions | Density, positions, receipts | Fast path and settlement chain | BC-TRD | Chain signature | SYS-FR-007 through SYS-FR-013, SYS-FR-028 |
| CMP-RSK | Risk program | Pool | Signed quotes | Quotes and locks | Settlement chain, custody CPI | BC-RSK | Chain signature | SYS-FR-015 |
| CMP-VLT | Custody program | USDC | Signed value instructions | Balances | USDC mint | BC-CUS | Chain signature. Not delegated to the fast path | SYS-FR-002, SYS-FR-021 through SYS-FR-024 |
| CMP-RES | Resolution program | Outcome and rate | Signed resolution instructions | Case state | Settlement chain | BC-RES | Committee or platform key | SYS-FR-016 through SYS-FR-020 |
| CMP-NTF | Notification log | Heartbeat and inbox | Lifecycle events | Heartbeat: slot, time, last action, market, and ok. Inbox: `{ts, kind, market}` | Local file | BC-NTF | Same host as the writer | SYS-FR-029, SYS-NFR-013 |

# 6. Data Architecture

## 6.1 Data Domains

| Domain | Owned by | Ledger? |
|---|---|---|
| Query credential | BC-ACC | No |
| Application, listing, comment, translation | BC-CAT | No |
| Density, position, trading session, fill receipt | BC-TRD | Yes, chain |
| Risk pool | BC-RSK | Yes, chain |
| User vault, fees, surplus, adjustment, cover | BC-CUS | Yes, chain |
| Resolution case, recovery rate, and evidence attachment | BC-RES | The case and the rate are chain state. The attachment bytes are off-chain and still owned by BC-RES. |
| Projection and fill journal | BC-READ | No |
| Heartbeat and inbox | BC-NTF | No |

## 6.2 Data Ownership

One writer per domain, named above. The read model writes only projections and the journal. A projection row is rebuildable under SYS-OP-002.

## 6.3 Data Flows

Chain writes flow from signed instructions to accounts, then to the indexer, then to query responses. Catalog writes flow from the Market API to PostgreSQL and do not by themselves open a market. Opening a market requires the signed create. USDC flows only through the custody program.

## 6.4 Persistence Strategy

| Data | Store |
|---|---|
| Chain aggregates | Program accounts on Solana, with the trading book delegable to the fast path |
| Catalog and projections | PostgreSQL 16 |
| Notification | JSON file via `crates/notify` |
| Preview | Memory, recomputed |

`ALLOW_MEMORY_ONLY=1` is not the operating persistence mode.

## 6.5 Consistency Model

| Boundary | Consistency |
|---|---|
| A buy | Atomic on the trading path: density, position, and debit agree, or that buy is not receipted |
| A settlement-chain instruction | Atomic on Solana |
| Catalog review versus on-chain create | Not one transaction. A live market requires the signed create. A review row alone is not a live market |
| Projection | Eventually consistent with the chain. Lag is visible |
| Notification | Consistent on the host that shares the file |

Cross-context value movement inside one chain transaction uses a cross-program call into custody. There is no distributed transaction across PostgreSQL and Solana.

## 6.6 Lifecycle

Applications remain until rejected, duplicated, or approved. Listings remain for display after close. Fills remain until claim, refund, or the market's terminal record. Projections may be dropped and rebuilt. Notification records are an operational log and are not capital.

# 7. Integration Architecture

## 7.1 Internal Interfaces

| Interface | From | To | Mechanism |
|---|---|---|---|
| IF-CAT-HTTP | Web client | BC-CAT | HTTPS `/v1/listings`, `/v1/review`, `/v1/markets/{id}/comments` |
| IF-READ-HTTP | Web client | BC-READ | HTTPS `/v1/markets`, `/v1/owners`, `/v1/ops/status` |
| IF-READ-WS | Web client | BC-READ | WebSocket `/v1/markets/{id}/ws` |
| IF-TRD-GW | Web client | Fast path via gateway | Signed transaction |
| IF-CHAIN | Client or keeper | Programs | Solana transaction |
| IF-NTF | Keeper or API | BC-NTF | In-process log write |
| IF-CPI-CUS | Trading, risk, and resolution programs | Custody | Cross-program invocation |

## 7.2 External Interfaces

SYS-IF-001 through SYS-IF-005.

## 7.3 Communication Protocols

HTTPS, WebSocket, Solana transactions, ephemeral-rollup transactions, SIWS, and SPL token. SYS-REQ-CPM-001 §4.4.

## 7.4 Event Architecture

Domain events inside a context are listed in that subsystem architecture. Across contexts, the integration events are chain account changes consumed by the indexer, and notification records. There is no event bus. A chain account change is the published language the read model translates.

# 8. Security Architecture

## 8.1 Trust Boundaries

TB-001 through TB-006 in SYS-CTX-CPM-001 §3.3.

## 8.2 Authentication

| Action | Authentication |
|---|---|
| Query session | SIWS, JWT purpose `query`, issued in the web app |
| Deposit, withdraw, session, buy, quote, report, vote, create | Wallet or session-key signature checked by the program |
| HTTP review decision | Allowlisted public key in the request. See R-ARCH-001 |
| Keeper writes | Operator key on the CLI |

The query JWT is not presented to the Market API in the current build. Catalog commands carry the wallet public key. Spend still requires a chain signature.

## 8.3 Authorization

SYS-NFR-005. Trading session instructions are limited to buys. Fee claim and platform timeout check the platform authority. Committee actions check membership. A market without the official platform identity is not shown as live. The 64-quote cap and the sell rejection authorize commands, not only people.

## 8.4 Key Management

User keys stay in the wallet. The trading gateway stores none. Operator and keeper keys stay outside the web client. This architecture does not select an HSM product, because no HSM library is in the build. Phase 3 may place the operator key. It must not put that key in the browser. Session loss is capped by remaining budget and term, which Trading enforces.

## 8.5 Data Protection

USDC accounts are program-controlled token accounts. PostgreSQL holds no withdrawal key. Country classification affects display only. Comments hold no balances. TLS to PostgreSQL uses the sqlx rustls feature. Public fills are intentionally public.

## 8.6 Audit

Review decisions store reviewer, action, and reason in the catalog review log. Chain transactions are publicly auditable. The notification log is an operational trace, not the audit of funds. Fund audit is the chain.

## 8.7 Threat model

| Threat | Control |
|---|---|
| Stolen query JWT spends funds | The JWT cannot spend. Programs ignore it. |
| Session used to withdraw | Session instruction allow-list. SYS-NFR-005. |
| Sell path changes inventory | The instruction rejects. SYS-FR-011. |
| Operations browser withdraws the vault | No such control. SYS-FR-029. |
| Forged HTTP review | R-ARCH-001. A live market still needs a signed create. |
| Oracle writes the outcome | No oracle instruction. SYS-FR-016. |
| Projection treated as a private ledger | Rebuild and the public chain. SYS-NFR-010. |
| Cross-market collateral draw | One pool and custody isolation. SYS-NFR-006. |

# 9. Reliability and Scalability

More than one market is required. Each market has its own density and its own pool. The Market API can be scaled for catalog and query because those ports do not own the ledger. The fast path scales with the delegated book, not with PostgreSQL. A single trading-node crash must not drop a receipted fill.

There is no monthly availability target. Recovery of the read model is rebuild. Recovery of a fill is the receipt and the journal.

Deployment feasibility: every logical context maps to a program or a binary that already exists in the workspace. Phase 3 can colocate the Market API, the indexer, and the notification file, or separate them, without changing ownership. The operated set is the dual chain path, one database, and one notification file.

# 10. Architecture Decisions

ADR-CPM-001 ADR-001 through ADR-008. Gate P3 accepted them on 2026-12-03. This architecture is built on those decisions.

# 11. Architecture Risks and Trade-offs

Risks R-ARCH-001 through R-ARCH-004 are in §2.5.

| Trade-off | Choice | Cost |
|---|---|---|
| Chain fill versus database fill | Chain receipt | Operators run a fast path and a settlement chain |
| Eight contexts versus eight services | Contexts, with colocated ports | A shared process is not a shared model |
| File notification versus a broker | File | Multi-host heartbeat needs one shared file location |
| HTTP review allowlist versus a signed review call | Allowlist plus a signed create | The queue can be marked ahead of the chain if the API is reachable |

# 12. Requirements Traceability

Every SYS-FR and SYS-NFR has an owner in SYS-REQ-CPM-001 §9.

| Requirement group | Where this architecture carries it |
|---|---|
| Identity and session | §4.6 separate ways, §8.2 |
| Catalog and review | §6.5, §8.2 |
| Trading and sells | §3.1, CMP-MKT |
| Risk and custody | §6.1, CMP-RSK, CMP-VLT |
| Resolution | CMP-RES and the context-map row to custody |
| Read model and operations | CMP-API, CMP-IDX, §9 |
| Notification | CMP-NTF |
| NFRs that forbid a numeric target | §2.3 and §9 |

# 13. Appendices

## 13.1 Deployment feasibility note

This note is not the deployment baseline. It shows that the logical architecture can be placed on the existing binaries.

| Deployment unit | Contexts hosted |
|---|---|
| Web client | BC-ACC credential issuance, and presentation of the other contexts |
| market-api | BC-CAT, BC-READ query, BC-NTF read |
| indexer | BC-READ write |
| trading-gateway | Forwarder for BC-TRD |
| On-chain programs | BC-TRD, BC-RSK, BC-CUS, BC-RES |
| CLI keeper | Invokes BC-TRD and BC-RES, writes BC-NTF |
| PostgreSQL | BC-CAT and BC-READ state |
| Notification file | BC-NTF state |

## 13.2 Diagram index

| Diagram | Section |
|---|---|
| System context | §3.3, by reference to SYS-CTX-CPM-001 §6 |
| High-level logical architecture | §3.4 and §4.5 |
| Application architecture | §5 and §3.4 |
| Major data flow | §4.4 |
| Major integration | §7.1 |
| Context map | §4.6 |
