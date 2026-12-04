# Database Design Specification

**Document ID:** DB-CPM-001
**Version:** 1.0.2
**Status:** Baselined
**Owner:** Database Designer
**Author:** Database Designer
**Reviewers:** Design Reviewer
**Created:** 2026-12-04
**Last Updated:** 2026-12-04

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-04 | Database Designer | PostgreSQL tables and chain accounts along the aggregate boundaries in the SDS set. |
| 1.0.1 | 2026-12-04 | Database Designer | TABLE-006 through TABLE-012 use the column table. A-G5-004. |
| 1.0.2 | 2026-12-04 | Database Designer | Related-document pins updated. A-G5-008. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Database Designer | Approved | 2026-12-04 |
| Technical Reviewer | Design Reviewer | Complete | 2026-12-04 |
| Approver | Software Architect | Approved | 2026-12-04 |

G5-CPM-001 1.8.0 approves this text. The approval does not change the body and does not open a new version.

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| SUB-SDS-CAT | Market Catalog SDS | 1.0.2 |
| SUB-SDS-READ | Market Read Model SDS | 1.0.2 |
| SUB-SDS-TRD | Trading SDS | 1.0.3 |
| SUB-SDS-RSK | Risk Capital SDS | 1.0.1 |
| SUB-SDS-CUS | Custody SDS | 1.0.2 |
| SUB-SDS-RES | Resolution SDS | 1.0.2 |
| SUB-SDS-NTF | Notification SDS | 1.0.2 |
| SUB-SDS-ACC | Participant Access SDS | 1.0.2 |

# 1. Introduction

This document maps each aggregate to its store. A table that copies a chain account for display is a projection. It is not a second aggregate and it is not the authority for a fill, a rate, or a balance.

# 2. Data Architecture Overview

PostgreSQL holds catalog aggregates and read-model projections. Solana accounts hold trading, risk, custody, and resolution aggregates. Files hold the query-credential cookie's complement (the nonce is memory), the heartbeat, the inbox, the receipt, and the replay journal.

The schema is created by `migrate_journals` and `migrate_projections` in the Market API process. There is no separate migration tool in this baseline.

# 3. Data Ownership

| Store | Owner | Not the owner of |
|---|---|---|
| No table | SUB-ACC | Chain accounts |
| `listing_application`, `review_log`, `listing`, `market_comment`, `catalog_tag` | SUB-CAT | Density, USDC |
| Market, grid, session, nonce, position accounts | SUB-TRD | The journal file, the listing row |
| Risk book, layer, quote, seat | SUB-RSK | A second close time |
| User vault, board, tap, pools, claim, mint token account | SUB-CUS | Projection rows |
| Resolution account | SUB-RES | `rho_raw`, which is the ledger |
| `market_proj`, `position_proj`, `quote_proj`, `layer_proj`, `resolution_proj`, `pool_proj`, `ledger_proj`, and the `fill_journal` index | SUB-READ | The chain accounts they mirror |
| Journal file `crates/journal` | SUB-READ | The receipt, which is SUB-TRD |
| Receipt files | SUB-TRD | `trades_root` |
| Heartbeat file and `events.jsonl` | SUB-NTF | Balances |

# 4. Logical Data Model

The logical entities are the aggregates in the SDS documents. This section does not rename them.

Catalog: ListingApplication contains review log entries. Listing and Comment are separate. Read model: MarketProjection contains the displayed views for one slot. FillJournalEntry is the file record, not `fill_journal`. Chain: MarketBook, TradingSession, RiskPool, UserVault, MarketLedger, ResolutionCase.

# 5. Entity Definitions

Status on an application is 0 pending, 1 approved, 2 rejected, 3 duplicate. Resolution phase is 0 Open, 1 Proposed, 2 Voting, 3 Finalized, 4 Failed, 5 Voided. Those integers are storage of the ubiquitous states. They are not a second glossary.

# 6. Physical Database Model

PostgreSQL. Amounts that fit in `BIGINT` are minor units. Values that do not (`beta`, `rho_raw`, position `q_raw`) are `TEXT` so the projection does not round them. Chain accounts are Anchor accounts. Their byte layouts are the program `SIZE` constants. This document names the fields the design relies on and does not restate every padding byte.

# 7. Table Definitions

### TABLE-001: listing_application

| Column | Type | Nullable | Key | Description |
|---|---|---|---|---|
| id | BIGSERIAL | No | PK | Application id |
| applicant | TEXT | No | | Public key |
| family | SMALLINT | No | | Family byte |
| title | TEXT | No | | Canonical title candidate |
| tags | TEXT | No | | Tag list encoding |
| event | TEXT | No | | Event text |
| description | TEXT | No | | Description |
| topic | TEXT | No | | Topic |
| tag | TEXT | No | | Tag |
| blocked_regions | TEXT | No | | Block list |
| dup_key | TEXT | No | | Event key |
| status | SMALLINT | No | | 0 to 3 |
| reviewer | TEXT | No | | Empty until review |
| reason | TEXT | No | | Review reason |
| compose_json | TEXT | No | | Create parameters, not chain state |
| market | TEXT | No | | Empty until a later create |
| source_locale | TEXT | No | | Locale tag |
| i18n_json | TEXT | No | | Optional translations |
| image_id | TEXT | No | | Cover reference |
| created_at | TIMESTAMPTZ | No | | |
| reviewed_at | TIMESTAMPTZ | Yes | | |

**Indexes:** `listing_application_dup` on (`dup_key`, `status`).

**Constraints:** Status is the application state machine.

**Related Requirements:** CAT-SRS-FR-001, CAT-SRS-FR-003

### TABLE-002: review_log

| Column | Type | Nullable | Key | Description |
|---|---|---|---|---|
| id | BIGSERIAL | No | PK | |
| application_id | BIGINT | No | | The application |
| reviewer | TEXT | No | | Public key |
| action | TEXT | No | | approve, reject, or duplicate |
| reason | TEXT | No | | |
| created_at | TIMESTAMPTZ | No | | |

**Indexes:** None beyond the primary key.

**Constraints:** Written in the same transaction as the status change.

**Related Requirements:** CAT-SRS-FR-002

### TABLE-003: listing

| Column | Type | Nullable | Key | Description |
|---|---|---|---|---|
| market | TEXT | No | PK | Market id |
| title | TEXT | No | | Canonical English |
| category | TEXT | No | | |
| tags | TEXT | No | | |
| topic | TEXT | No | | |
| tag | TEXT | No | | |
| description | TEXT | No | | |
| event | TEXT | No | | Canonical English |
| blocked_regions | TEXT | No | | |
| source_locale | TEXT | No | | |
| i18n_json | TEXT | No | | Display only |
| image_id | TEXT | No | | Display only |
| updated_at | TIMESTAMPTZ | No | | |

**Indexes:** Primary key.

**Constraints:** English columns are not updated after open.

**Related Requirements:** CAT-SRS-FR-007, CAT-SRS-FR-010

### TABLE-004: market_comment

| Column | Type | Nullable | Key | Description |
|---|---|---|---|---|
| id | BIGSERIAL | No | PK | |
| market | TEXT | No | | |
| author | TEXT | No | | |
| body | TEXT | No | | |
| created_at | TIMESTAMPTZ | No | | |

**Indexes:** `market_comment_market_created` on (`market`, `created_at` DESC).

**Constraints:** No balance column.

**Related Requirements:** CAT-SRS-FR-006

### TABLE-005: catalog_tag

| Column | Type | Nullable | Key | Description |
|---|---|---|---|---|
| name | TEXT | No | PK | |
| updated_at | TIMESTAMPTZ | No | | |

**Indexes:** Primary key.

**Constraints:** Name is unique.

**Related Requirements:** CAT-SRS-FR-007

### TABLE-006: market_proj

| Column | Type | Nullable | Key | Description |
|---|---|---|---|---|
| market | TEXT | No | PK | Market id. Rebuilding replaces this row |
| slot | BIGINT | No | | Indexer slot |
| family | SMALLINT | No | | Family byte |
| status | SMALLINT | No | | Trading status |
| n | INTEGER | No | | Grid size |
| beta | TEXT | No | | Unrounded beta |
| p0 | JSONB | No | | Displayed prior |
| theta | JSONB | No | | Displayed theta |
| exposure | JSONB | No | | Displayed exposure |
| trading_revenue | BIGINT | No | | Copy of the market figure |
| premium_payable | BIGINT | No | | Copy |
| c_m | BIGINT | No | | Copy |
| c_r | BIGINT | No | | Copy |
| fee_bps | INTEGER | No | | Copy |
| fee_timing | SMALLINT | No | | Copy |
| traders | BIGINT | No | | Display count |
| tickets | BIGINT | No | | Display count |
| stake_usdc | BIGINT | No | | Display figure |
| board_phase | SMALLINT | No | | Displayed board phase |
| rho_raw | TEXT | No | | Displayed rate. Not a second rate |
| settle_cell | INTEGER | No | | Displayed cell |
| liability | BIGINT | No | | Displayed liability |
| c_p_board | BIGINT | No | | Displayed tap figure |
| c_p_alloc | BIGINT | No | | Displayed allocation |
| close_ts | BIGINT | No | | Copy |
| risk_lock_ts | BIGINT | No | | Copy |
| report_window_secs | BIGINT | No | | Copy |
| report_open_ts | BIGINT | No | | Copy |
| extra_a | TEXT | No | | Copy |
| extra_b | TEXT | No | | Copy |
| extra_u2 | SMALLINT | No | | Copy |
| delegated | BOOLEAN | No | | Copy |
| platform | TEXT | No | | Copy |
| creator | TEXT | No | | Copy |
| updated_at | TIMESTAMPTZ | No | | Projection write time |

**Indexes:** Primary key.

**Constraints:** One row per market. The row is not a receipt and not the market account.

**Related Requirements:** READ-SRS-FR-008, READ-SRS-NFR-001

### TABLE-007: position_proj

| Column | Type | Nullable | Key | Description |
|---|---|---|---|---|
| position | TEXT | No | PK | Position account |
| owner | TEXT | No | | Owner public key |
| market | TEXT | No | | Market id |
| set_hash | TEXT | No | | Set hash |
| q_raw | TEXT | No | | Unrounded quantity |
| shares | BIGINT | No | | Display shares |
| cost_paid | BIGINT | No | | Copy of cost paid |
| claimed | BOOLEAN | No | | Display flag |
| paid_usdc | BIGINT | No | | Displayed credit |
| updated_at | TIMESTAMPTZ | No | | Projection write time |

**Indexes:** Primary key.

**Constraints:** A copy of the position for display. Not the claim account.

**Related Requirements:** READ-SRS-FR-002

### TABLE-008: quote_proj

| Column | Type | Nullable | Key | Description |
|---|---|---|---|---|
| quote | TEXT | No | PK | Quote account |
| market | TEXT | No | | Market id |
| lp | TEXT | No | | LP public key |
| layer_id | SMALLINT | No | | Layer |
| capacity | BIGINT | No | | Capacity |
| filled | BIGINT | No | | Filled |
| premium | BIGINT | No | | Premium |
| premium_owed | BIGINT | No | | Premium still owed |
| profit_share_bps | INTEGER | No | | Share |
| cancelled | BOOLEAN | No | | Cancelled |
| updated_at | TIMESTAMPTZ | No | | Projection write time |

**Indexes:** Primary key.

**Constraints:** Not the admission decision.

**Related Requirements:** READ-SRS-FR-008

### TABLE-009: layer_proj

| Column | Type | Nullable | Key | Description |
|---|---|---|---|---|
| layer | TEXT | No | PK | Layer account |
| market | TEXT | No | | Market id |
| layer_id | SMALLINT | No | | Layer id |
| attachment | BIGINT | No | | Attachment |
| thickness | BIGINT | No | | Thickness |
| filled | BIGINT | No | | Filled |
| quote_count | SMALLINT | No | | Quotes on the layer |
| updated_at | TIMESTAMPTZ | No | | Projection write time |

**Indexes:** Primary key.

**Constraints:** Display copy of the layer.

**Related Requirements:** READ-SRS-FR-008

### TABLE-010: resolution_proj

| Column | Type | Nullable | Key | Description |
|---|---|---|---|---|
| market | TEXT | No | PK | Market id |
| record | TEXT | No | | Resolution account |
| phase | SMALLINT | No | | Stored phase |
| family | SMALLINT | No | | Family |
| m | SMALLINT | No | | Threshold |
| n | SMALLINT | No | | Roster count |
| extensions | SMALLINT | No | | Extensions |
| votes_proposal | SMALLINT | No | | Proposal votes |
| votes_challenge | SMALLINT | No | | Challenge votes |
| refunds_due | BOOLEAN | No | | Refund flag |
| early_resolve | BOOLEAN | No | | Early flag |
| close_ts | BIGINT | No | | Close time copy |
| report_open_ts | BIGINT | No | | Report open |
| report_deadline | BIGINT | No | | Deadline |
| challenge_end | BIGINT | No | | Challenge end |
| vote_end | BIGINT | No | | Vote end |
| report_window_secs | BIGINT | No | | Window |
| challenge_secs | BIGINT | No | | Challenge length |
| proposer | TEXT | No | | Proposer |
| challenger | TEXT | No | | Challenger |
| authorized_reporter | TEXT | No | | Reporter |
| members | JSONB | No | | Roster display |
| proposed | JSONB | No | | Proposed outcome |
| challenged | JSONB | No | | Challenged outcome |
| final_outcome | JSONB | No | | Final outcome |
| evidence_hash | TEXT | No | | Hash only |
| slash_due | BOOLEAN | No | | Slash flag |
| updated_at | TIMESTAMPTZ | No | | Projection write time |

**Indexes:** Primary key.

**Constraints:** A copy of the case. Not the case account.

**Related Requirements:** READ-SRS-FR-002

### TABLE-011: pool_proj

| Column | Type | Nullable | Key | Description |
|---|---|---|---|---|
| id | SMALLINT | No | PK | Singleton id |
| available | BIGINT | No | | Display of the adjustment pool |
| slot | BIGINT | No | | Indexer slot |
| updated_at | TIMESTAMPTZ | No | | Projection write time |

**Indexes:** Primary key.

**Constraints:** Display of the pool. Not the pool account.

**Related Requirements:** READ-SRS-FR-003

### TABLE-012: ledger_proj

| Column | Type | Nullable | Key | Description |
|---|---|---|---|---|
| id | SMALLINT | No | PK | Singleton id |
| genesis | TEXT | No | | Chain genesis the projections were built from |
| updated_at | TIMESTAMPTZ | No | | Projection write time |

**Indexes:** Primary key.

**Constraints:** The indexer wipes projections when genesis changes.

**Related Requirements:** READ-SRS-FR-008

### TABLE-013: fill_journal

| Column | Type | Nullable | Key | Description |
|---|---|---|---|---|
| owner | TEXT | No | PK | |
| market | TEXT | No | PK | |
| set_hash | TEXT | No | PK | |
| kind | TEXT | No | | |
| mask | TEXT | No | | |
| skellam_kind | SMALLINT | Yes | | |
| a | BIGINT | Yes | | |
| b | BIGINT | Yes | | |
| updated_at | TIMESTAMPTZ | No | | |

**Indexes:** The primary key.

**Constraints:** `ON CONFLICT` updates the row. This table is a set index. It is not FillJournalEntry. Replay uses the file journal.

**Related Requirements:** READ-SRS-FR-004, as the index that must not be used as the replay log.

### TABLE-014: Chain accounts

| Account | Aggregate | Fields the design relies on |
|---|---|---|
| Market | MarketBook | family, status, n, close_ts, risk_lock_ts, report window, delegated, trades_root, commit_ts, cost_basis, fees |
| Grid shard | MarketBook | Density of that shard |
| Session | TradingSession | authority, remaining, expiry, revoked |
| Fill nonce | MarketBook | next nonce |
| Position | MarketBook | set, cost paid, owner |
| Risk book, layer, quote | RiskPool | market, 64 slots, capacity, premium, time |
| User vault | UserVault | available, reserved, trade_pending, bond |
| Board | MarketLedger | rho_raw, phase, fees, surplus fields, claim bits |
| Resolution | ResolutionCase | phase, votes, deadlines, refunds_due, slash_due, evidence hash |

**Related Requirements:** The chain SRS rows traced in each SDS §14.

# 8. Relationships

`review_log.application_id` refers to `listing_application.id`. Comments and listings share a market id string with projections. That string is not a foreign key that cascades into a chain account. Deleting a projection does not delete a listing. Wiping projections does not delete the journal file.

# 9. Indexes

The indexes named on TABLE-001 and TABLE-004. Projection primary keys are the lookup. The 64-wide arrays on the layer account are the quote cap, not a SQL index.

# 10. Constraints

One event key does not yield two pending applications. One market id is one listing and one projection row. One position pays once, enforced by the claim account, not by `position_proj`. `fill_journal` uniqueness is the reason it cannot store two fills of the same set.

# 11. Transaction Design

An application status change and its review log row commit together. An indexer pass for one slot commits its projection writes together. That SQL transaction is not a chain transaction. A buy's chain transaction is the book, the nonce, the position, and the vault debit. `commit_book` does not include the vault. ALG-CUS-004 and ALG-CUS-006 are their own chain transactions.

# 12. Data Consistency

The projection may lag. Lag is visible and is not repaired by treating the row as a receipt. The board must match the market's revenue, fees, and cost basis before publication or refund. That check is `BoardNotSynced`. The journal file's `prev_root` must match. A mismatch is a fork, not a silent overwrite.

# 13. Data Migration

`CREATE TABLE IF NOT EXISTS` and `ADD COLUMN IF NOT EXISTS` in the two migrate functions. A new column needs a default so an old row still loads. A change that renames a ubiquitous field is a design revision, not a silent alter.

# 14. Backup and Recovery

PostgreSQL backups cover catalog and projections. Projections may also be rebuilt from chain accounts. The journal file and the receipt directory must be backed up with the host that writes them. The heartbeat is operational and is not a backup of a fill. Two hosts that do not share the notification directory are R-ARCH-002.

# 15. Data Retention

Applications, review logs, listings, and comments are kept. Projections are replaced. Receipts and journal lines are kept because they define or replay fills. Inbox lines append. The heartbeat is replaced. No product rule deletes a fill to save space.

# 16. Security and Privacy

Public keys are stored as text. No private key column exists. The query JWT is not a column. Country headers are not stored on the listing. SEC-CPM-001.

# 17. Performance Considerations

Comment reads use the market and time index. Quote admission scans at most 64 slots. Projection reads are served from the memory cache after load. The fill path does not read PostgreSQL.
