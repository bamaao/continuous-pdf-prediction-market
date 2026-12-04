# Market Read Model Software Design Specification

**Document ID:** SUB-SDS-READ
**Version:** 1.0.2
**Status:** Baselined
**Owner:** Software Architect
**Author:** Software Designer
**Reviewers:** Design Reviewer
**Created:** 2026-12-04
**Last Updated:** 2026-12-04

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-04 | Software Designer | Projections, preview, and the fill journal from SUB-SRS-READ. |
| 1.0.1 | 2026-12-04 | Software Designer | Added the READ-CMP-002 component block. A-G5-006. |
| 1.0.2 | 2026-12-04 | Software Designer | Named API-CAT-008 in section 7.2 and on READ-SRS-FR-002. A-G5-007. Related-document pins updated. A-G5-008. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Software Architect | Approved | 2026-12-04 |
| Technical Reviewer | Design Reviewer | Complete | 2026-12-04 |
| Approver | Software Architect | Approved | 2026-12-04 |

G5-CPM-001 1.8.0 approves this text. The approval does not change the body and does not open a new version.

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| SUB-ARCH-READ | Market Read Model Architecture | 1.0.3 |
| SUB-SRS-READ | Market Read Model SRS | 1.0.1 |
| API-CPM-001 | API Specification | 1.0.2 |
| ICD-CPM-001 | Interface Control Document | 1.0.3 |
| DB-CPM-001 | Database Design Specification | 1.0.2 |
| SUB-SDS-NTF | Notification Software Design Specification | 1.0.2 |

# 1. Introduction

## 1.1 Purpose

Define the rebuildable projections and the replay journal. Neither is a chain aggregate.

## 1.2 Scope

Indexer, query port, quote preview, fill journal, operations read. This context does not submit a buy, a withdraw, or a keeper checkpoint.

## 1.3 References

SUB-ARCH-READ §5.1. IX-014, IX-015, IX-017, IX-022, IX-024.

# 2. Design Overview

## 2.1 Design Objectives

Show book, portfolio, coverage, and operations figures with lag. A preview is not the price the program charges. A projection row is not a receipt.

## 2.2 Design Principles

Chain accounts are translated at the indexer boundary. SQL rows can be wiped and rebuilt. Coverage is a displayed number and is not an admission input.

## 2.3 Architecture Constraints

READ-CMP-003 never submits a transaction. READ-CMP-005 never signs a withdraw. Canonical English on a card is catalog's row, not an edit of this projection.

# 3. Software Structure

## 3.1 Package Structure

| Path | Role |
|---|---|
| `crates/services/readpath/src/indexer.rs` | IX-014 translation |
| `crates/services/readpath/src/store.rs` | Projection schema and memory cache |
| `crates/services/readpath/src/api.rs` | Query port |
| `crates/services/quote` and `crates/math` | Preview |
| `crates/journal` | Append-only replay log |
| `crates/services/gateway` | Appends that log when a receipt is stored |

## 3.2 Module Structure

The indexer is the application service for IX-014. Preview is a domain service over the shared math crate. HTTP handlers are application services. `MemoryStore` is a cache of the PostgreSQL projections.

## 3.3 Component Structure

READ-CMP-001 indexer. READ-CMP-002 query port. READ-CMP-003 preview. READ-CMP-004 journal. READ-CMP-005 operations read.

## 3.4 Dependency Structure

Reads chain accounts, catalog listing fields, and the notification heartbeat. Writes only projection tables, the journal, and HTTP responses.

# 4. Detailed Component Design

## 4.1 Component Inventory

READ-CMP-001 through READ-CMP-005.

## 4.2 Component Responsibilities

### READ-CMP-001: Indexer

**Purpose:** Replace projection rows from account bytes.

**Responsibilities:** Map chain types to query types. Persist the slot. Rebuild by deleting and rewriting. Never create a fill that has no receipt and never move USDC.

**Inputs:** Account bytes and slot.

**Outputs:** Rows in `market_proj`, `position_proj`, `quote_proj`, `layer_proj`, `resolution_proj`, `pool_proj`.

**Dependencies:** Solana RPC, PostgreSQL.

**Public Interfaces:** IX-014.

**Internal Processing:** Decode, map, upsert, persist. A genesis change wipes projection tables and rebuilds.

**Data Access:** The projection tables. Not the chain accounts' owning programs.

**State Management:** A newer slot replaces the market row. It does not append a second ledger.

**Error Handling:** A row that cannot be decoded is skipped. The previous projection remains until a successful write.

**Security Considerations:** The indexer key cannot sign a vault instruction in this design.

**Related SRS Requirements:** READ-SRS-FR-008, READ-SRS-NFR-001.

**Related Test Cases:** TC-READ-FR-008, TC-READ-NFR-001.

### READ-CMP-002: Query port

**Purpose:** Answer display reads from projections.

**Responsibilities:** Serve market, portfolio, coverage, and operations reads. Do not sign a transaction and do not create a receipt.

**Inputs:** HTTPS or WebSocket request. IX-017.

**Outputs:** JSON or a socket frame from the projection rows.

**Dependencies:** READ-CMP-001 rows, catalog listing fields, and IX-024 for health.

**Public Interfaces:** API-READ-001 through API-READ-006.

**Internal Processing:** Read the projection. A missing heartbeat is not healthy. A preview is READ-CMP-003.

**Data Access:** Projection tables and the heartbeat read. Not the chain accounts on the request path.

**State Management:** None. A query does not write a projection.

**Error Handling:** An unknown market is an empty or 404 read, not a fabricated receipt.

**Security Considerations:** The operations routes do not accept a transaction. SEC-006.

**Related SRS Requirements:** READ-SRS-FR-001, READ-SRS-FR-002, READ-SRS-FR-003, READ-SRS-IF-001, READ-SRS-IF-002.

**Related Test Cases:** TC-READ-FR-001, TC-READ-FR-002, TC-READ-FR-003, TC-READ-IF-001, TC-READ-IF-002.

### READ-CMP-004: Fill journal

**Purpose:** Replay density after a trading-node crash.

**Responsibilities:** Append one `FillRecord` per receipted fill. The record carries seq, nonce, signature, previous root, and root.

**Inputs:** A gateway receipt that reached confirmed.

**Outputs:** An appended journal line and a new trades root.

**Dependencies:** The gateway process writes the file the read model owns.

**Public Interfaces:** `crates/journal`.

**Internal Processing:** ALG-READ-001.

**Data Access:** The journal directory. The PostgreSQL table `fill_journal` is a position-set index, not this log.

**State Management:** Append only. A fork of `prev_root` is an error.

**Error Handling:** A missing receipt is not repaired by a checkpoint. The journal does not outrank a missing receipt.

**Security Considerations:** The journal is not a spend authority.

**Related SRS Requirements:** READ-SRS-FR-004, READ-SRS-IF-004.

**Related Test Cases:** TC-READ-FR-004, TC-READ-IF-004.

### READ-CMP-003: Preview

**Purpose:** Show a price without submitting.

**Responsibilities:** Call the same math crate the program uses. Return the figure as a preview. Do not sign and do not write a receipt.

**Inputs:** Market id, mask or ticket, size.

**Outputs:** A preview payload.

**Dependencies:** `crates/math`.

**Public Interfaces:** API-READ-003 `GET /v1/markets/{market}/preview`.

**Internal Processing:** In-memory quote. No RPC send.

**Data Access:** The projection of the book, read only.

**State Management:** None.

**Error Handling:** A missing projection is not a fill.

**Security Considerations:** No key material.

**Related SRS Requirements:** READ-SRS-FR-007.

**Related Test Cases:** TC-READ-FR-007.

### READ-CMP-005: Operations read

**Purpose:** SYS-FR-029 figures, read only.

**Responsibilities:** Return lag, coverage inputs as figures, vault identity, pools, taps, and the IX-024 heartbeat. Do not expose a withdraw, a close, or a checkpoint control.

**Inputs:** The operations request.

**Outputs:** `GET /v1/ops/status` and related reads.

**Dependencies:** Projections and `read_heartbeat`.

**Public Interfaces:** API-READ-005. IX-017, IX-024.

**Internal Processing:** Assemble figures. Absence of the heartbeat is not healthy.

**Data Access:** Read.

**State Management:** None.

**Error Handling:** Lag is a number on the payload. It is not turned into a receipt.

**Security Considerations:** SEC-006. No signing endpoint on this route.

**Related SRS Requirements:** READ-SRS-FR-001, READ-SRS-FR-003, READ-SRS-FR-010, READ-SRS-IF-003.

**Related Test Cases:** TC-READ-FR-001, TC-READ-FR-003, TC-READ-FR-010, TC-READ-IF-003.

## 4.3 Component Interfaces

IX-015 reads catalog canonical fields, locale, and cover for the card. IX-022 answers whether `market_proj` contains the id. IX-024 reads the heartbeat file and does not import inbox lines into that record.

## 4.4 Processing Logic

### ALG-READ-001: Append a replay record

**Purpose:** READ-SRS-FR-004.

**Inputs:** Receipted fill identity, previous root.

**Outputs:** One `FillRecord` or `Error::Fork`.

**Preconditions:** The gateway has a confirmed receipt for that nonce.

**Algorithm:**

1. Refuse the append when the previous root does not match the chain head.
2. Write seq, market, owner, nonce, signature, prev_root, root, and the set payload.
3. Do not require `Market.trades_root` to equal this root before the append counts.
4. Do not write the PostgreSQL `fill_journal` row as a substitute. That table's primary key is (`owner`, `market`, `set_hash`) and updates in place. Replay reads the file log.

**Complexity:** One append.

**Failure Conditions:** Fork. No density is invented from a checkpoint alone.

**Security Considerations:** The signature on the record is evidence. It is not replayed as a new spend by this function.

**Test Requirements:** TC-READ-FR-004.

# 5. Domain and Business Logic Design

## 5.1 Domain Model

MarketProjection and FillJournalEntry. The operations view is a query, not an aggregate. SUB-ARCH-READ §5.2.

## 5.2 Aggregates

### AGG-READ-001: MarketProjection

**Consistency Boundary:** One market's displayed book, positions, quotes, and resolution view for a slot.

**Ubiquitous Language Terms:** Projection. Lag. Preview. Coverage, as a displayed figure only.

**Entities:** Position, quote, and resolution views of that slot.

**Value Objects:** Coverage figure, lag, preview price.

**Invariants:** Rebuilding replaces rows. It does not create a fill that has no receipt. It does not move USDC.

**Domain Events:** ProjectionUpdated, ProjectionRebuilt.

**Repository Contract:** Upsert by market id. Wipe and load on genesis change. `persist_projections` writes the cache through to PostgreSQL.

**Related SRS Requirements:** READ-SRS-FR-002, READ-SRS-FR-005, READ-SRS-FR-008.

### AGG-READ-002: FillJournalEntry

**Consistency Boundary:** One receipted fill's replay record.

**Ubiquitous Language Terms:** Fill journal. Receipt, which remains Trading's.

**Entities:** One `FillRecord`.

**Value Objects:** Root, nonce, set hash.

**Invariants:** Append only for a receipted fill. Replay restores density. A checkpoint is not required for the entry to count.

**Domain Events:** JournalAppended.

**Repository Contract:** `crates/journal` append. Not `INSERT ... ON CONFLICT` of `fill_journal`.

**Related SRS Requirements:** READ-SRS-FR-004.

## 5.3 Entities and Value Objects

Lag is the slot distance used by `index_lag_slots`. A stale row stays displayable if lag is shown. Coverage and the recovery rate are different words and different fields.

## 5.4 Domain Services

Account-to-row translation. Preview math. The refusal to treat coverage as accept or reject is the absence of any write API from the coverage figure back to Trading or Risk.

## 5.5 Application Services

Indexer loop, HTTP query handlers, and the gateway's journal append. The gateway append is a port into this aggregate. The gateway does not own the journal.

## 5.6 Domain Events

ProjectionUpdated, ProjectionRebuilt, JournalAppended. They are not chain events.

## 5.7 Business Invariants

The projection is not a second history. English on the card comes from the listing row.

## 5.8 State Machines

A projection is current for a slot or lagging. There is no business lifecycle.

## 5.9 Algorithms

ALG-READ-001.

| Requirement | Design |
|---|---|
| READ-SRS-FR-001 | Coverage is computed for display from projection inputs. It is not passed to `quote` or `buy_set`. |
| READ-SRS-FR-002 | `GET /v1/owners/{owner}/positions` and API-CAT-008. A lagged row carries lag. |
| READ-SRS-FR-003 | Operations payload has no close, checkpoint, or withdraw action. |
| READ-SRS-FR-004 | ALG-READ-001. |
| READ-SRS-FR-005 | IX-022 is existence of the market id in the projection. |
| READ-SRS-FR-006 | Locale and cover are read from the listing and labeled. They are not projection capital fields. |
| READ-SRS-FR-007 | Preview route does not submit. |
| READ-SRS-FR-008 | Public list and detail routes read projections. |
| READ-SRS-FR-009 | The card uses catalog English. The outcome shown is the explicit ticket or mask, not a renamed identity. |
| READ-SRS-FR-010 | Health includes lag and the heartbeat. Absence is not healthy. |
| READ-SRS-IF-001 | Market display routes. |
| READ-SRS-IF-002 | Portfolio and result routes. |
| READ-SRS-IF-003 | `/v1/ops/status`. |
| READ-SRS-IF-004 | Journal replay. |
| READ-SRS-NFR-001 | A projection row is labeled with slot and lag and is not a receipt. The receipt remains the gateway record. |

# 6. Data Design

## 6.1 Logical Data Model

AGG-READ-001 and AGG-READ-002.

## 6.2 Physical Data Model

Projection tables in DB-CPM-001 and the journal file. `fill_journal` is an index of sets and is named so that it is not mistaken for AGG-READ-002.

## 6.3 Database Schema

DB-CPM-001 §7 tables `market_proj`, `position_proj`, `quote_proj`, `layer_proj`, `resolution_proj`, `pool_proj`, `ledger_proj`, and the separate `fill_journal` index.

## 6.4 Indexes and Constraints

Primary keys are the account address or the market id, except `fill_journal` which is (`owner`, `market`, `set_hash`). That key is why it cannot be the replay log.

## 6.5 Data Access Strategy

Memory is a cache. The process refuses to serve as the system of record without PostgreSQL. Rebuild replaces rows for a slot. It is not a chain transaction.

# 7. API and Interface Design

## 7.1 Internal APIs

Indexer decode and `crates/journal`.

## 7.2 External APIs

API-READ-001 through API-READ-007. API-CAT-008, `GET /v1/markets/{market}/resolution`, is the public resolution projection. It is a read-model port. It does not read the case account.

## 7.3 Events

WebSocket `/v1/markets/{market}/ws` pushes projection updates. It does not push a receipt.

## 7.4 Serialization

JSON. Chain integers that exceed JSON safe integers are strings where the store already uses text (`beta`, `rho_raw`).

# 8. Error Handling

A missing projection on a route that requires one returns 503 until the indexer writes the row. That status is not a trading rejection and not a receipt.

# 9. Security Design

Read routes are not spend authorities. SEC-006. The operations route does not accept a transaction.

# 10. Concurrency and Transaction Design

One indexer unit of work may update several projection rows for the same slot in one SQL transaction. That transaction is not a chain transaction and not a fill.

# 11. Logging and Observability

Lag and the heartbeat are the health signals. They are separate from the inbox.

# 12. Configuration Management

`DATABASE_URL` is required for the projection store. The journal directory and the notification directory are configured on the gateway, the keeper, and the Market API so IX-024 and replay see the same files.

# 13. Deployment Considerations

Market API and indexer are deployment units, not subsystems. SUB-ARCH-READ §10.

# 14. Design Traceability

| Requirement | Design element | Test |
|---|---|---|
| READ-SRS-FR-001 | §5.9 | TC-READ-FR-001 |
| READ-SRS-FR-002 | API-READ-004, API-CAT-008 | TC-READ-FR-002 |
| READ-SRS-FR-003 | READ-CMP-005 | TC-READ-FR-003 |
| READ-SRS-FR-004 | ALG-READ-001 | TC-READ-FR-004 |
| READ-SRS-FR-005 | IX-022 | TC-READ-FR-005 |
| READ-SRS-FR-006 | §5.9 | TC-READ-FR-006 |
| READ-SRS-FR-007 | READ-CMP-003 | TC-READ-FR-007 |
| READ-SRS-FR-008 | READ-CMP-001 | TC-READ-FR-008 |
| READ-SRS-FR-009 | §5.9 | TC-READ-FR-009 |
| READ-SRS-FR-010 | READ-CMP-005 | TC-READ-FR-010 |
| READ-SRS-IF-001 | API-READ-001 | TC-READ-IF-001 |
| READ-SRS-IF-002 | API-READ-004 | TC-READ-IF-002 |
| READ-SRS-IF-003 | API-READ-005 | TC-READ-IF-003 |
| READ-SRS-IF-004 | `crates/journal` | TC-READ-IF-004 |
| READ-SRS-NFR-001 | §5.9 | TC-READ-NFR-001 |

# 15. Open Issues

None. `fill_journal` is intentionally not the replay aggregate. Treating it as one would contradict AGG-READ-002.
