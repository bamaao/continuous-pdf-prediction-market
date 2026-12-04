# Market Catalog Software Design Specification

**Document ID:** SUB-SDS-CAT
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
| 1.0.0 | 2026-12-04 | Software Designer | Application, listing, comment, and region hide from SUB-SRS-CAT and the Market API catalog modules. |
| 1.0.1 | 2026-12-04 | Software Designer | Added the CAT-CMP-003 component block. A-G5-006. |
| 1.0.2 | 2026-12-04 | Software Designer | Related-document pins updated. A-G5-008. |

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
| SUB-ARCH-CAT | Market Catalog Architecture | 1.0.3 |
| SUB-SRS-CAT | Market Catalog SRS | 1.0.0 |
| API-CPM-001 | API Specification | 1.0.2 |
| ICD-CPM-001 | Interface Control Document | 1.0.3 |
| DB-CPM-001 | Database Design Specification | 1.0.2 |
| SEC-CPM-001 | Security Specification | 1.0.4 |

# 1. Introduction

## 1.1 Purpose

Define the catalog aggregates and the HTTP commands that implement SUB-SRS-CAT.

## 1.2 Scope

Application, review log, listing, comment, tags, region hide, canonical English, optional locale and cover. Chain create is IX-004 and is not performed by a catalog row.

## 1.3 References

SUB-ARCH-CAT §5.1. IX-002, IX-003, IX-015, IX-018, IX-021, IX-022.

# 2. Design Overview

## 2.1 Design Objectives

One event key. Pending is not live. Approve does not open the market. English identity is frozen after open. Locale, cover, and comments do not enter payable capital.

## 2.2 Design Principles

Three aggregates, three commit boundaries. Region hide is a pure function. Reviewer authority is the allowlist, not a chain signature. R-ARCH-001.

## 2.3 Architecture Constraints

PostgreSQL owns these rows. The market program does not read them. The signed create is the reviewer's later IX-004.

# 3. Software Structure

## 3.1 Package Structure

| Path | Role |
|---|---|
| `crates/services/readpath/src/domain/review.rs` | Application aggregate and `region_blocked` |
| `crates/services/readpath/src/domain/listing.rs` | Listing |
| `crates/services/readpath/src/domain/comment.rs` | Comment |
| `crates/services/readpath/src/domain/locale.rs` | Locale label |
| `crates/services/readpath/src/api.rs` | HTTP application service |
| `crates/services/readpath/src/infrastructure/pg.rs` | Repositories |

## 3.2 Module Structure

Domain modules do not import axum or sqlx. Application handlers in `api.rs` call domain types and repositories. PostgreSQL is the infrastructure adapter.

## 3.3 Component Structure

CAT-CMP-001 application and review. CAT-CMP-002 listing and region hide. CAT-CMP-003 comments. The architecture IDs are unchanged.

## 3.4 Dependency Structure

Catalog depends on Participant Access only for the applicant public key string. It depends on the read model only for IX-022, the fact that a market id is indexed. It does not read density.

# 4. Detailed Component Design

## 4.1 Component Inventory

CAT-CMP-001, CAT-CMP-002, CAT-CMP-003.

## 4.2 Component Responsibilities

### CAT-CMP-001: ListingApplication

**Purpose:** Accept, deduplicate, and review an application.

**Responsibilities:** Build `dup_key`. Keep status in {pending, approved, rejected, duplicate}. Append a review log row in the same transaction as the status change.

**Inputs:** Application fields. Review action and reviewer public key.

**Outputs:** Application row, or a duplicate refusal.

**Dependencies:** `REVIEWER_PUBKEYS`, `CPM_ENV`.

**Public Interfaces:** API-CAT-001, API-CAT-002, API-CAT-003. IX-002, IX-003.

**Internal Processing:** ALG-CAT-001 and ALG-CAT-002.

**Data Access:** `listing_application`, `review_log`.

**State Management:** Status byte. Terminal statuses do not return to pending.

**Error Handling:** A second pending event key does not insert another pending row. An unknown reviewer is refused when the allowlist is closed.

**Security Considerations:** SEC-004. Empty `REVIEWER_PUBKEYS` allows any public key only when `CPM_ENV` is not staging or production. Staging and production with an empty list allow nobody.

**Related SRS Requirements:** CAT-SRS-FR-001, CAT-SRS-FR-002, CAT-SRS-FR-003, CAT-SRS-FR-008, CAT-SRS-IF-001, CAT-SRS-IF-002, CAT-SRS-NFR-001.

**Related Test Cases:** TC-CAT-FR-001 through TC-CAT-FR-003, TC-CAT-FR-008, TC-CAT-IF-001, TC-CAT-IF-002, TC-CAT-NFR-001.

### CAT-CMP-002: Listing and region hide

**Purpose:** Store canonical English and decide hide.

**Responsibilities:** Freeze English after the listing is the opened market. Apply the block list. Do not copy locale or cover into a chain account.

**Inputs:** Listing fields. Country headers. `GEOIP_FAIL_CLOSED`.

**Outputs:** Listing row. Hide or show.

**Dependencies:** None on chain programs.

**Public Interfaces:** API-CAT-004, IX-015, IX-018.

**Internal Processing:** ALG-CAT-003.

**Data Access:** `listing`.

**State Management:** English columns are not updated after open. Locale JSON and `image_id` may be stored and are display-only.

**Error Handling:** A hide decision does not delete the row.

**Security Considerations:** Country is a header, not an identity.

**Related SRS Requirements:** CAT-SRS-FR-004, CAT-SRS-FR-005, CAT-SRS-FR-007, CAT-SRS-FR-009, CAT-SRS-FR-010, CAT-SRS-IF-003.

**Related Test Cases:** TC-CAT-FR-004, TC-CAT-FR-005, TC-CAT-FR-007, TC-CAT-FR-009, TC-CAT-FR-010, TC-CAT-IF-003.

### CAT-CMP-003: Comments

**Purpose:** Store a comment on a listed market.

**Responsibilities:** Accept a comment after IX-022 says the market id is indexed. Store author, body, and time. Store no balance.

**Inputs:** Commenter wallet, market id, and the comment body.

**Outputs:** One `market_comment` row.

**Dependencies:** IX-022 for the liveness fact. Not the density.

**Public Interfaces:** IX-021. `POST /v1/markets/{market}/comments`.

**Internal Processing:** Refuse the insert when the market id is absent from the index. A second post is a second comment.

**Data Access:** `market_comment`. Not `market_proj`.

**State Management:** Append only.

**Error Handling:** No insert when IX-022 is absent.

**Security Considerations:** The comment is not a spend and not a review decision.

**Related SRS Requirements:** CAT-SRS-FR-006, CAT-SRS-IF-004.

**Related Test Cases:** TC-CAT-FR-006, TC-CAT-IF-004.

## 4.3 Component Interfaces

IX-021 posts a comment. IX-022 is the in-process read `indexed_market_row`. If the projection has no market id, the comment is refused. The read copies no density and no balance.

## 4.4 Processing Logic

### ALG-CAT-001: Event key

**Purpose:** CAT-SRS-FR-003.

**Inputs:** Family, title, event.

**Outputs:** `dup_key` = `family|trimmed-lower-title|trimmed-lower-event`.

**Preconditions:** Title and event are non-empty after trim.

**Algorithm:**

1. Normalize title and event by trim and lowercase.
2. Form the key with the family byte.
3. If a row with that key is already pending or approved, do not insert another application. Surface it as duplicate.
4. A repeat HTTP post is judged by this key, not by an idempotency header.

**Complexity:** One indexed lookup.

**Failure Conditions:** Duplicate. No second pending row.

**Security Considerations:** The key is not a secret.

**Test Requirements:** TC-CAT-FR-003.

### ALG-CAT-002: Review

**Purpose:** CAT-SRS-FR-002 and CAT-SRS-NFR-001.

**Inputs:** Application id, action `approve` or `reject` or `duplicate`, reviewer public key, reason.

**Outputs:** Updated status and one `review_log` row.

**Preconditions:** The application is pending. The reviewer is on the allowlist under SEC-004.

**Algorithm:**

1. Reject a public key that is not on `REVIEWER_PUBKEYS` when the list is closed.
2. Set status to approved (1), rejected (2), or duplicate (3).
3. Insert the log row in the same database transaction.
4. Do not submit a chain transaction. Approved means the reviewer may later sign IX-004.

**Complexity:** One transaction.

**Failure Conditions:** Unknown reviewer. Application not pending. No chain account is created on failure.

**Security Considerations:** SEC-004.

**Test Requirements:** TC-CAT-FR-002, TC-CAT-NFR-001.

### ALG-CAT-003: Region hide

**Purpose:** CAT-SRS-FR-005.

**Inputs:** `blocked_regions`, country header.

**Outputs:** Hidden or shown.

**Preconditions:** A listing row.

**Algorithm:**

1. An empty block list hides nobody.
2. Read the first non-empty value among `cf-ipcountry`, `x-app-country`, and `x-country`, ignoring `xx`. If none, use `GEOIP_DEFAULT_COUNTRY` when set.
3. If still unknown and `GEOIP_FAIL_CLOSED=1`, treat the country as `__UNKNOWN__`.
4. `__UNKNOWN__` is hidden only when the block list is non-empty.
5. A real country is hidden when `region_blocked` matches the uppercase code by equality or prefix.
6. A missing country with the switch off is allow.

**Complexity:** Linear in the block list.

**Failure Conditions:** Hide is a read decision. It does not write.

**Security Considerations:** IX-018.

**Test Requirements:** TC-CAT-FR-005.

# 5. Domain and Business Logic Design

## 5.1 Domain Model

ListingApplication, Listing, and Comment. SUB-ARCH-CAT §5.2.

## 5.2 Aggregates

### AGG-CAT-001: ListingApplication

**Consistency Boundary:** One application and its review log.

**Ubiquitous Language Terms:** Application. Event key. Review decision.

**Entities:** Review log entries inside the application.

**Value Objects:** Event key, family, region codes, locale tag.

**Invariants:** One event key. Pending is not live. Approve does not create chain state.

**Domain Events:** ApplicationSubmitted, ApplicationRejected, ApplicationMarkedDuplicate, ApplicationApproved.

**Repository Contract:** Insert application. Update status and insert review log in one transaction. Lookup by `dup_key`.

**Related SRS Requirements:** CAT-SRS-FR-001, CAT-SRS-FR-002, CAT-SRS-FR-003.

### AGG-CAT-002: Listing

**Consistency Boundary:** Canonical identity of one opened market's catalog row.

**Ubiquitous Language Terms:** Canonical English. Block list. Translation. Cover.

**Entities:** The listing row.

**Value Objects:** Title, event, description, locale map, image id, block list.

**Invariants:** English frozen after open. Locale and cover do not create a second market and do not enter payable capital.

**Domain Events:** None that open a market. Display is IX-015.

**Repository Contract:** Insert listing. Do not update English columns after open.

**Related SRS Requirements:** CAT-SRS-FR-004, CAT-SRS-FR-007, CAT-SRS-FR-010.

### AGG-CAT-003: Comment

**Consistency Boundary:** One comment row.

**Ubiquitous Language Terms:** Comment.

**Entities:** One comment.

**Value Objects:** Author public key, body, market id.

**Invariants:** Only when IX-022 says the market id is indexed. No balance field.

**Domain Events:** CommentAdded.

**Repository Contract:** Insert one row. A second post is a second comment.

**Related SRS Requirements:** CAT-SRS-FR-006.

## 5.3 Entities and Value Objects

Status values: 0 pending, 1 approved, 2 rejected, 3 duplicate. `dup_key` is the event key.

## 5.4 Domain Services

`region_blocked` and the duplicate-key function. They do not settle.

## 5.5 Application Services

HTTP handlers for apply, review, comment, and listing read. `listing_geo_hidden` is applied on read. The compose route that builds a create transaction is a Trading application service and runs only after an approved application. It is not the approval itself.

## 5.6 Domain Events

The four application events and CommentAdded. They are not chain events.

## 5.7 Business Invariants

BR-016, BR-017, BR-018, BR-019 are cited and not copied. BR-001's split remains: catalog records the decision, Trading and Risk perform the open.

## 5.8 State Machines

```mermaid
stateDiagram-v2
    [*] --> Pending
    Pending --> Rejected
    Pending --> Duplicate
    Pending --> Approved
    Approved --> [*]
    Rejected --> [*]
    Duplicate --> [*]
```

Approved is not trading-open.

## 5.9 Algorithms

ALG-CAT-001, ALG-CAT-002, ALG-CAT-003.

| Requirement | Design |
|---|---|
| CAT-SRS-FR-001 | Status pending is not a market account. |
| CAT-SRS-FR-002 | ALG-CAT-002. |
| CAT-SRS-FR-003 | ALG-CAT-001. |
| CAT-SRS-FR-004 | Family and grid parameters stay on the application `compose_json` until the reviewer signs IX-004. |
| CAT-SRS-FR-005 | ALG-CAT-003. |
| CAT-SRS-FR-006 | Comment insert after IX-022. |
| CAT-SRS-FR-007 | English columns are the identity. |
| CAT-SRS-FR-008 | Create is refused unless the application for that identity is approved, except the local-only `ALLOW_UNREVIEWED_CREATE` switch which staging and production do not honor. |
| CAT-SRS-FR-009 | External facts in the description are not written onto the resolution case. |
| CAT-SRS-FR-010 | `i18n_json` and `image_id` are display fields. |
| CAT-SRS-IF-001 | API-CAT-001. |
| CAT-SRS-IF-002 | API-CAT-003. |
| CAT-SRS-IF-003 | IX-018. |
| CAT-SRS-IF-004 | API-CAT-005. |
| CAT-SRS-NFR-001 | SEC-004. |

# 6. Data Design

## 6.1 Logical Data Model

The three aggregates. The review log is inside ListingApplication.

## 6.2 Physical Data Model

Tables `listing_application`, `review_log`, `listing`, `market_comment`, `catalog_tag`. DB-CPM-001. These rows are not `market_proj`.

## 6.3 Database Schema

DB-CPM-001 §7. The status and `dup_key` columns are this aggregate's storage. They are not a second domain model.

## 6.4 Indexes and Constraints

`listing_application_dup` on (`dup_key`, `status`). `market_comment_market_created` on (`market`, `created_at` DESC). `listing.market` and `catalog_tag.name` are primary keys.

## 6.5 Data Access Strategy

Application write and review log share one SQL transaction. Comment insert is its own transaction after the liveness read. The liveness read does not join chain account bytes into the comment row.

# 7. API and Interface Design

## 7.1 Internal APIs

Domain functions in `review.rs` and repositories in `pg.rs`.

## 7.2 External APIs

API-CAT-001 through API-CAT-007.

## 7.3 Events

Catalog domain events stay in PostgreSQL. They are not IX-016.

## 7.4 Serialization

JSON. `compose_json` is a JSON object stored as text. `i18n_json` is a JSON object stored as text. Tags are a text encoding of the tag list, not a second market id.

# 8. Error Handling

| Condition | Result |
|---|---|
| Duplicate event key | No new pending application |
| Reviewer not allowlisted | Request refused |
| Comment on a market id that is not indexed | Refusal, no insert |
| Hide | The listing is omitted from the shown set. The row remains |

# 9. Security Design

SEC-004. The review command is not a Solana signature. The applicant public key is a string attribute, not a query JWT.

# 10. Concurrency and Transaction Design

The duplicate check and the insert must see a committed pending row. The review transaction updates one application and inserts one log row. It does not include IX-004.

# 11. Logging and Observability

`review_log` is the audit of approve, reject, and duplicate. It stores reviewer, action, reason, and time.

# 12. Configuration Management

`REVIEWER_PUBKEYS`, `CPM_ENV`, `GEOIP_FAIL_CLOSED`, `GEOIP_DEFAULT_COUNTRY`, `ALLOW_UNREVIEWED_CREATE` (local only), `PLATFORM_PUBKEY`.

# 13. Deployment Considerations

Market API process and PostgreSQL. SUB-ARCH-CAT §10.

# 14. Design Traceability

| Requirement | Design element | Test |
|---|---|---|
| CAT-SRS-FR-001 | §5.8 | TC-CAT-FR-001 |
| CAT-SRS-FR-002 | ALG-CAT-002 | TC-CAT-FR-002 |
| CAT-SRS-FR-003 | ALG-CAT-001 | TC-CAT-FR-003 |
| CAT-SRS-FR-004 | §5.9 | TC-CAT-FR-004 |
| CAT-SRS-FR-005 | ALG-CAT-003 | TC-CAT-FR-005 |
| CAT-SRS-FR-006 | AGG-CAT-003 | TC-CAT-FR-006 |
| CAT-SRS-FR-007 | AGG-CAT-002 | TC-CAT-FR-007 |
| CAT-SRS-FR-008 | §5.9 | TC-CAT-FR-008 |
| CAT-SRS-FR-009 | §5.9 | TC-CAT-FR-009 |
| CAT-SRS-FR-010 | AGG-CAT-002 | TC-CAT-FR-010 |
| CAT-SRS-IF-001 | API-CAT-001 | TC-CAT-IF-001 |
| CAT-SRS-IF-002 | API-CAT-003 | TC-CAT-IF-002 |
| CAT-SRS-IF-003 | IX-018 | TC-CAT-IF-003 |
| CAT-SRS-IF-004 | API-CAT-005 | TC-CAT-IF-004 |
| CAT-SRS-NFR-001 | SEC-004 | TC-CAT-NFR-001 |

# 15. Open Issues

None in this context.
