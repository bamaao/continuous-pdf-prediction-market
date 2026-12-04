# Technology Architecture Specification

**Document ID:** TECH-ARCH-CPM-001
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
| 1.0.0 | 2026-12-03 | System Architect | Technology baseline taken from the workspace build and from product constraints C-001 and C-002. Older narrative stack items that are not in the build are recorded as not selected. |
| 1.0.1 | 2026-12-03 | System Architect | Related-document pins follow the 1.0.1 correction set. No technology was added or removed. |
| 1.0.2 | 2026-12-03 | System Architect | Related-document pins follow the 1.0.2 correction set. No technology was added or removed. |
| 1.0.3 | 2026-12-03 | System Architect | Related-document pins follow the 1.0.3 correction set. No other statement changed. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | System Architect | Approved | 2026-12-03 |
| Technical Reviewer | Architecture Reviewer | Complete | 2026-12-03 |
| Approver | Chief Architect | Approved | 2026-12-03 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| PRD-CPM-001 | Product Requirements Document | 1.0.2 |
| SYS-ARCH-CPM-001 | System Architecture Specification | 1.0.3 |
| ADR-CPM-001 | Architecture Decision Records | 1.0.3 |
| ENG-DOC-STD-001 | Engineering Document Templates & Standards | 1.1.0 |

# 1. Introduction

## 1.1 Purpose

Record the technologies that implement the system, why they were selected, and the constraints they impose.

## 1.2 Scope

Selections that are in the workspace build, plus the chain and client constraints already locked by the product. This document does not authorize a second stack beside the one below.

## 1.3 Definitions

| Term | Meaning |
|---|---|
| Workspace build | The Cargo workspace and `apps/web` package as of this baseline. |
| Prior narrative stack | Statements in `docs/technical-architecture.md` and `docs/system-architecture.md` that name products the workspace does not compile against. |

## 1.4 References

C-001, C-002, PRD-NFR-012. ADR-CPM-001 ADR-006.

# 2. Technology Selection Principles

1. A product constraint wins over a later engineering preference. Solana, MagicBlock, Anchor, Next.js, and Circle USDC are constraints, not open choices.
2. One math implementation prices a preview and the chain. The preview is not a second market.
3. The ledger is the chain. PostgreSQL stores catalog rows and rebuildable projections.
4. A technology is selected only when the workspace build depends on it, or when a product constraint names it. A name that appears only in an older narrative document is not selected.

# 3. Technology Stack

## 3.1 Programming Languages

| Technology | Version in the build | Use |
|---|---|---|
| Rust | Edition 2021, workspace version 0.1.0 | Programs, services, CLI, math, notification log. |
| TypeScript | 5.9 | Web client and `packages/sdk`. |

## 3.2 Application Frameworks

| Technology | Version in the build | Use |
|---|---|---|
| Anchor | 0.32.1 | On-chain programs `market`, `risk`, `vault`, `resolution`. |
| ephemeral-rollups-sdk | 0.17.3 | Delegation of the trading book to the fast path. |
| session-keys | 3.1.1 | Trading-session token. The protocol session still owns remaining budget and allowed instructions. |
| Axum | 0.8 | Market API, indexer process HTTP, and trading gateway. |
| Tokio | 1 | Async runtime for those services. |
| sqlx | 0.8, features `runtime-tokio`, `postgres`, `json`, `tls-rustls-ring` | Catalog and projection persistence. |
| Next.js | 15.5 | The only user client. App Router. |
| React | 19.1 | Client UI. |
| Tailwind CSS | 3.4 | Client styling. |
| @solana/web3.js | 1.98 | Client transaction construction. `@solana/kit` is not a dependency. |
| Wallet adapter and Wallet Standard | The versions in `apps/web/package.json` | Phantom, Solflare, and Backpack. |

## 3.3 Databases

| Technology | Version | Use |
|---|---|---|
| PostgreSQL | 16, as required by `docs/architecture/ddd-sqlx.md` and the local database script | Listing, application, comments, fill journal, and projections. The driver does not pin the server version; the operational requirement is PostgreSQL 16. |

The Next.js process does not open PostgreSQL. `ALLOW_MEMORY_ONLY=1` is an emergency and unit-test switch, not the operating mode.

## 3.4 Messaging

No message broker is selected.

Inbox and heartbeat records are written through `crates/notify` as a local JSON log. Market data push uses Axum WebSocket on the Market API. Fill fan-out does not pass through NATS JetStream, Kafka, or RabbitMQ in this baseline.

## 3.5 Infrastructure

| Technology | Use |
|---|---|
| Solana RPC client `solana-client` / `solana-sdk` 2.2 | Gateway and indexer chain access. |
| S3-compatible object storage | Named by the prior narrative for evidence. The Market API in this build accepts evidence bytes on `POST /v1/markets/{market}/evidence` and serves them from the read path. A specific object-store product is not a crate dependency and is not selected here. |
| Android TWA shell (`apps/android-twa`) | Home-screen icon. It loads the same site. It is not a store application. |

Deployment topology, zones, and node counts belong to Phase 3. This baseline only records that the logical system can run as the processes already in the workspace.

## 3.6 Observability

The selected operator signals are the ones the product requires and the build exposes:

| Signal | Surface |
|---|---|
| Process health | `GET /v1/health` |
| Index lag, coverage, vault identity, pool figures, heartbeat | `GET /v1/ops/status`, shown on the read-only `/ops` screen |
| Keeper heartbeat | `crates/notify` heartbeat file |

OpenTelemetry, Prometheus, Grafana, and Loki are named in the prior narrative stack. They are not dependencies of the workspace. They are not selected. PRD-NFR-004 sets no monthly availability percentage, so no availability product is required to compute one.

## 3.7 Security Technologies

| Technology | Use |
|---|---|
| Wallet signatures | Spend, create, risk lock, resolution, and session changes. |
| SIWS and a JWT (`jose` in the web app) | Query session only. Purpose is `query`. |
| rustls via sqlx | TLS to PostgreSQL. |
| SHA-256 (`sha2`) | Set-hash and ticket identifiers. |

The Market API does not verify the query JWT. Review authorization on `POST /v1/review` compares the submitted reviewer public key with an operator allowlist. The wallet signature that creates the market is the on-chain transaction, which matches PRD-FR-005. See SYS-ARCH-CPM-001 §8 and risk R-ARCH-001.

# 4. Technology Selection Rationale

| Choice | Rationale | Limitation |
|---|---|---|
| Anchor programs on Solana and MagicBlock | C-002. Fast buys and L1 custody are both required, and they are different latency classes. | Two execution environments must be operated. |
| Next.js as the only user client | PRD-NFR-012 and C-002. A store application is out of scope. | Mobile behavior is the browser and the TWA. |
| Rust Axum for services | One language with the programs and the math crate. | The web query credential lives in the Next.js process, not in Axum. |
| PostgreSQL for catalog and projections | Durable off-chain identity and a rebuildable read model. The chain remains the ledger. | Operators must rebuild projections after index loss. That is acceptable because projections are not the ledger. |
| In-process quote math | Prevents a second pricing engine. | The preview can be ahead of a fill until the projection catches up. The fill still wins. |
| File notification log | Matches the implemented `crates/notify` and the inbox payload `{ts, kind, market}`. | A single file is not a multi-node bus. Keeper and Market API deployment must share that record or accept split views. Phase 3 places the file. |
| session-keys plus a protocol session account | A bounded trading session that cannot withdraw or report. | Two session-related objects exist. Trading owns the protocol session. Access owns only the query credential. |

# 5. Alternatives and Trade-offs

| Alternative | Why it was not selected |
|---|---|
| Off-chain matching engine | Would create a second ledger. Fills are chain receipts. |
| Microservices plus NATS JetStream | Named in the prior narrative. Not in the build. The product does not require a broker. |
| Redis as the quote authority | Named in the prior narrative. Not in the build. Quotes are computed from `crates/math`. |
| yellowstone-grpc indexer | Named in the prior narrative. Not in the build. The indexer process uses the Solana client libraries that are in `readpath`. |
| `@solana/kit` | Explicitly excluded by the client constraint. |
| Flutter, React Native, or a store client | PRD §3.2 and PRD-NFR-012. |
| Username and password accounts | PRD-FR-001. |
| A second stablecoin or an in-product swap | PRD-FR-024 and §3.2. |

# 6. Compatibility Requirements

| Pair | Rule |
|---|---|
| `crates/math` and `crates/math-wasm` | The browser preview and the on-chain fill use this math. A second pricing formula is not allowed. |
| Anchor IDL and `crates/client` | CLI and services encode instructions from the client crate derived from the programs. |
| `@solana/web3.js` 1.x and the web SDK | The web client uses this major line. |
| PostgreSQL 16 and sqlx 0.8 | Catalog and projections. |
| USDC mint on the target cluster | Mainnet uses the official Circle mint. Local and staging use the mint configured for that cluster. The asset is still USDC, not another symbol. |

# 7. Version Management

Workspace crate version is 0.1.0. Language and framework versions above are the ones resolved by `Cargo.toml` and `apps/web/package.json`. A dependency upgrade that changes instruction layout, session semantics, or math requires an ADR revision and a trace to the affected system requirements.

# 8. Technical Constraints

| ID | Constraint |
|---|---|
| TC-001 | Programs are Anchor 0.32.1. Production builds do not enable `genesis-open`. |
| TC-002 | The trading gateway dependency set has no key store. It forwards signed transactions. |
| TC-003 | Domain code in `readpath` does not name sqlx. Infrastructure binds the sqlx transaction. This is the application rule in `docs/architecture/ddd-sqlx.md`. |
| TC-004 | `sell_set` and `sell_skellam_set` exist as instructions and reject the call. Rejection is the implementation of closed sells, not a live sell path. |

# 9. Architecture Decisions

ADR-001 through ADR-008 in ADR-CPM-001. ADR-006 is the decision that Redis, NATS JetStream, yellowstone-grpc, and the OpenTelemetry stack are not part of this technology baseline.
