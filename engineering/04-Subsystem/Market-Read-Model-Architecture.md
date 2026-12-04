# Market Read Model Architecture Specification

**Document ID:** SUB-ARCH-READ
**Version:** 1.0.3
**Status:** Baselined
**Owner:** Subsystem Architect
**Author:** Domain Architect
**Reviewers:** Architecture Reviewer
**Created:** 2026-12-03
**Last Updated:** 2026-12-03

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-03 | Domain Architect | Projections, coverage display, portfolio, and the operations read. Not a ledger. |
| 1.0.1 | 2026-12-03 | Domain Architect | Closed A-G2-008. §1.3 and §12 name the same supporting requirements as SYS-REQ §9, including SYS-FR-026, SYS-NFR-007, and SYS-NFR-010. |
| 1.0.2 | 2026-12-03 | Domain Architect | Closed the remaining part of A-G2-008. §1.3 and §12 also support SYS-FR-030. The heartbeat read is IX-024. |
| 1.0.3 | 2026-12-03 | Domain Architect | Related-document pins follow the 1.0.3 correction set. No other statement changed. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | System Architect | Approved | 2026-12-03 |
| Technical Reviewer | Architecture Reviewer | Complete | 2026-12-03 |
| Approver | System Architect | Approved | 2026-12-03 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| SYS-DEC-CPM-001 | System Decomposition Specification | 1.0.3 |
| SYS-ARCH-CPM-001 | System Architecture Specification | 1.0.3 |
| ADR-CPM-001 | Architecture Decision Records | 1.0.3 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |

# 1. Introduction

## 1.1 Purpose

Define the Market Read Model bounded context.

## 1.2 Scope

Queries, coverage display, the fill journal used to replay density, and the read-only operations view.

## 1.3 References

Owner of SYS-FR-014, SYS-FR-027, SYS-FR-029, SYS-NFR-013, and SYS-OP-002. Supporting SYS-FR-010, SYS-FR-026, SYS-FR-028, SYS-FR-030, SYS-NFR-007, and SYS-NFR-010. ADR-001, ADR-005, ADR-006.

# 2. Subsystem Overview

## 2.1 Responsibilities

Project chain accounts into query rows, compute a preview with the shared math, show coverage without enforcing it, show a person's positions and vault view, and show operator figures including lag and heartbeat.

## 2.2 Functional Capabilities

Market list and detail, quote preview, portfolio, ops status, health, WebSocket display, journal append for a receipted fill.

## 2.3 Boundaries

Does not accept a fill, does not withdraw, does not write the outcome, does not own canonical English.

## 2.4 Dependencies

The four chain contexts, catalog listing fields through IX-015, the notification heartbeat through IX-024, PostgreSQL, `crates/math`. This context provides SUB-CAT only the liveness fact in IX-022.

# 3. Architecture Overview

## 3.1 Architecture Style

Anti-corruption layer over the chain, with repositories in the read path. The indexer writes. The HTTP port reads. The quote library does not persist an authority.

## 3.2 Architecture Principles

A projection is rebuildable. Lag is visible. A preview is not a receipt. Coverage is not the recovery rate.

## 3.3 Architecture Diagram

```mermaid
flowchart LR
    chain["Chain accounts"] --> idx["Indexer"]
    idx --> proj["Projection"]
    journal["Fill journal"] --> proj
    math["crates/math"] --> preview["Preview"]
    proj --> http["Query port"]
    preview --> http
    hb["Heartbeat read"] --> http
```

# 4. Internal Application Architecture

## 4.1 Component Inventory

| Component ID | Component | Responsibility | Dependencies |
|---|---|---|---|
| READ-CMP-001 | Indexer | Translate account changes into rows | Solana client, PostgreSQL |
| READ-CMP-002 | Query port | HTTP and WebSocket | Projections, catalog read |
| READ-CMP-003 | Quote preview | In-memory price from the shared math | `crates/quote`, `crates/math` |
| READ-CMP-004 | Fill journal | Replay input for density | `crates/journal` |
| READ-CMP-005 | Ops read | Lag, coverage, vault identity, pools, taps, heartbeat | Projections and SUB-NTF |

## 4.2 Component Responsibilities

READ-CMP-003 never submits a transaction. READ-CMP-005 never signs a withdraw.

## 4.3 Component Relationships

The indexer and the query port share the projection tables. They do not share the chain aggregates. The journal is written when a receipted fill is known and is read on replay.

## 4.4 Internal Communication

In-process calls and SQL transactions. One indexer unit of work may update the market projection and related rows for the same slot. That transaction is not a chain transaction.

# 5. Business Logic Architecture

## 5.1 Ubiquitous Language

Adopted from PRD-CPM-001 §4.6: coverage, recovery rate. They stay different words.

| Term | Definition |
|---|---|
| Projection | A rebuildable row derived from chain accounts or from the journal. Not a ledger. |
| Lag | How far the projection is behind the chain. A lagged row is not a receipt. |
| Preview | A price computed for display before the person signs. The program recomputes on the buy. |
| Fill journal | The ordered record used to restore density after a trading-node crash. It does not outrank a missing receipt. |
| Operations view | The read-only figures required by SYS-FR-029. |

## 5.2 Domain Model

MarketProjection is the aggregate of displayed book fields. FillJournalEntry is its own aggregate because replay is a sequence, not a column of the market row. Ops view is a query, not an aggregate.

## 5.3 Aggregates

| Aggregate | Consistency boundary | Invariants |
|---|---|---|
| MarketProjection | One market's displayed book, positions, quotes, and resolution view for a slot | Rebuilding replaces rows. It does not create a fill that has no receipt. It does not move USDC. |
| FillJournalEntry | One receipted fill's replay record | Append only for a receipted fill. Replay restores density. A checkpoint is not required for the entry to count. |

## 5.4 Entities and Value Objects

Coverage figure, lag, and preview price are value objects. They are not settlement inputs.

## 5.5 Domain Services

Translate chain accounts into projection fields. Compute preview and coverage from `crates/math`. Refuse to treat coverage as an accept or reject decision. That refusal is also enforced in Trading. This context simply does not offer the decision.

## 5.6 Domain Events

| Event | Meaning |
|---|---|
| ProjectionUpdated | A newer slot was stored. |
| ProjectionRebuilt | Rows were reconstructed. |
| JournalAppended | A receipted fill can be replayed. |

These events are not chain events.

## 5.7 Business Invariants

The projection is not a second history. Canonical English shown on a card comes from catalog and is not edited here. A translation label is catalog's rule, displayed here.

## 5.8 Workflows

Query portfolio. Display coverage beside a buy that Trading will accept or reject on its own rules. Operator opens the operations screen. Replay after a crash.

## 5.9 State Machines

A projection row has no business lifecycle beyond freshness: current for a slot, or lagging. Stale is still displayable if lag is shown.

# 6. Data Architecture

## 6.1 Data Ownership

Projection tables and the fill journal. Not the chain accounts they mirror.

## 6.2 Data Entities

Market, position, quote, layer, resolution, and pool projections. Journal entries. The names follow the read path. Ownership stays with this context even when the same process hosts catalog tables.

## 6.3 Persistence Strategy

PostgreSQL 16. Memory is a cache. `ALLOW_MEMORY_ONLY=1` is not the operating mode. Preview is not stored as authority.

## 6.4 Data Lifecycle

Rows may be dropped and rebuilt from the chain and the journal. SYS-OP-002. Dropping them does not drop a receipt.

# 7. External Interfaces

## 7.1 Provided Interfaces

IX-014's output, IX-017, `/v1/health`, `/v1/ops/status`, market WebSocket.

## 7.2 Consumed Interfaces

Chain reads, catalog listing fields through IX-015, the notification heartbeat through IX-024, math crate.

## 7.3 Events

ProjectionUpdated is internal. WebSocket fan-out is a display push and is not a receipt. There is no NATS subject. ADR-006.

## 7.4 External Integrations

EXT-002 as a reader. The fast path is read through the receipt and the journal, not by this context accepting buys.

### Anti-corruption

Chain account layouts are translated into query types at the indexer. Display nouns use the product language. A field named in a crate as a board is not a second product noun in this language. The public term remains prediction market.

# 8. Security Architecture

Reads do not authorize writes. The operations view has no withdraw route in this context. Portfolio reads are filtered by the requested public key and do not become that key's signer. SYS-NFR-010: the projection must not be a private ledger that can contradict the public receipt.

# 9. Reliability and Error Handling

Indexer failure surfaces as lag or a failed read. It does not unset a receipt. An incomplete journal replay must not invent fills. Health fails closed to "not healthy" rather than a silent success when the dependency it checks is down.

## 9.1 Test Strategy

| Case | Later evidence |
|---|---|
| Coverage displayed and not used as a reject | PAC-FR-014 |
| Portfolio and public result, read does not move USDC | PAC-FR-027 |
| Operations figures and no withdraw control | PAC-FR-029 |
| Replay restores density for receipted fills only | PAC-FR-028 |
| Public observability of a fill | PAC-NFR-010 |
| Heartbeat and health visible | PAC-NFR-013 |
| Rebuild matches chain and journal | SYS-OP-002 |

# 10. Deployment Mapping

`indexer` and `market-api` binaries in `crates/services/readpath`. The quote crate is a library. Colocation with catalog is a deployment fact, not a shared aggregate.

# 11. Architecture Decisions

ADR-001, ADR-005, ADR-006.

# 12. Requirements Allocation

Owner of SYS-FR-014, SYS-FR-027, SYS-FR-029, SYS-NFR-013, and SYS-OP-002. Supporting SYS-FR-010, SYS-FR-026, SYS-FR-028, SYS-FR-030, SYS-NFR-007, and SYS-NFR-010. SYS-FR-026 support is the liveness fact only. This context does not store the comment. SYS-FR-030 support is the display card in IX-015 only. This context does not own the locale strings or the cover.

# 13. Open Issues

R-ARCH-004, projection lag, is a standing risk with the treatment in SYS-ARCH-CPM-001. It is not an open product question.
