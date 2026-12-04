# Market Catalog Architecture Specification

**Document ID:** SUB-ARCH-CAT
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
| 1.0.0 | 2026-12-03 | Domain Architect | Application, listing, review, comments, and region policy. |
| 1.0.1 | 2026-12-03 | Domain Architect | Comment admission cites IX-021 and IX-022. SUB-READ supports SYS-FR-026. |
| 1.0.2 | 2026-12-03 | Domain Architect | SYS-FR-030 names SUB-READ as display support through IX-015. This context remains the owner of the locale strings and the cover. |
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
| SYS-INT-CPM-001 | System Interaction Specification | 1.0.3 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |
| ADR-CPM-001 | Architecture Decision Records | 1.0.3 |

# 1. Introduction

## 1.1 Purpose

Define the Market Catalog bounded context.

## 1.2 Scope

Off-chain identity of a prediction market. Opening the on-chain market is a translated command to Trading and Risk, not a catalog aggregate.

## 1.3 References

SYS-FR-004, SYS-FR-005, SYS-FR-006, SYS-FR-025, SYS-FR-026 with SUB-READ supporting through IX-022, SYS-FR-030 with SUB-READ supporting display through IX-015. BR-001, BR-016, BR-017, BR-018, BR-019. ADR-008. R-ARCH-001.

# 2. Subsystem Overview

## 2.1 Responsibilities

Applications, duplicate event keys, review decisions, canonical English listings, region hide, comments, optional translations and cover images.

## 2.2 Functional Capabilities

Submit, reject, duplicate, approve, edit block list, comment, tag, optional locale strings and cover. Display of those fields is IX-015.

## 2.3 Boundaries

Does not own density, USDC, the pool, or the recovery rate. A review row is not a live market.

## 2.4 Dependencies

PostgreSQL. Public key from Participant Access. IX-022, a liveness fact from the read model, and only that fact, before IX-021 stores a comment. Signed create is SUB-TRD. Pool open is SUB-RSK. Evidence bytes are not a catalog aggregate.

# 3. Architecture Overview

## 3.1 Architecture Style

Domain model in `readpath` with an HTTP port on `market-api`. Infrastructure persists through repositories. The HTTP port is not the aggregate.

## 3.2 Architecture Principles

Canonical English is the identity. Translations do not enter capital. Region policy is display. One event key, one application line.

## 3.3 Architecture Diagram

```mermaid
flowchart TB
    http["Catalog HTTP port"] --> app["ListingApplication"]
    http --> listing["Listing"]
    http --> comment["Comment"]
    app --> review["Review log"]
    listing --> hide["Region hide"]
```

# 4. Internal Application Architecture

## 4.1 Component Inventory

| Component ID | Component | Responsibility | Dependencies |
|---|---|---|---|
| CAT-CMP-001 | Application port | Submit and read applications | ListingApplication |
| CAT-CMP-002 | Review port | Record approve, reject, duplicate | Allowlist, review log |
| CAT-CMP-003 | Listing port | Canonical identity and optional locale | Listing |
| CAT-CMP-004 | Comment port | Comments on a live market | Listing projection of liveness |
| CAT-CMP-005 | Region policy | Hide using the block list and the country header | EXT-005 |

## 4.2 Component Responsibilities

CAT-CMP-002 records the decision. It does not sign the create. CAT-CMP-005 returns hide or show and writes no capital.

## 4.3 Component Relationships

Review approval is followed by the reviewer's signed create outside this context. The lobby reads the listing only after that create has produced a market the read model can show as live, and only when platform identity matches.

## 4.4 Internal Communication

One PostgreSQL transaction for an application write and its review log entry. Region hide is a pure function of the listing and the header.

# 5. Business Logic Architecture

## 5.1 Ubiquitous Language

Adopted unchanged from PRD-CPM-001 §4.6 where the term appears there: prediction market, open the prediction market.

| Term | Definition |
|---|---|
| Application | A submitted request that is not yet a live prediction market. |
| Event key | The identity that admits one application. A second submission is a duplicate. |
| Canonical English | The title, event, and description that identify the market. It does not change after open. |
| Review decision | Approve, reject, or duplicate, attributed to a reviewer public key. |
| Block list | Region codes on the listing. Empty means hide nobody. |
| Unclassified country | No usable country header. Default decision is allow. |
| Comment | Text on a live market. It is not capital. |
| Translation | Optional locale strings. Display only. Labeled when shown. |

## 5.2 Domain Model

ListingApplication, Listing, and Comment are separate aggregates. They do not share a transaction with the chain.

## 5.3 Aggregates

| Aggregate | Consistency boundary | Invariants |
|---|---|---|
| ListingApplication | One application and its review log | One event key. Pending is not live. Approve does not itself create chain state. |
| Listing | Canonical identity, block list, optional locale and cover | English frozen after open. Locale and cover do not create a second market and do not enter payable capital. |
| Comment | One comment thread entry | Only on a live market. No balance field. |

## 5.4 Entities and Value Objects

Review log entries are entities inside ListingApplication. Region code, locale tag, and event key are value objects.

## 5.5 Domain Services

`region_blocked` decides a classified country against the block list. `listing_geo_hidden` applies the empty-list and unclassified rules, including the operator fail-closed switch only when the list is non-empty.

## 5.6 Domain Events

| Event | Meaning |
|---|---|
| ApplicationSubmitted | A pending application exists. |
| ApplicationRejected | It will not open. |
| ApplicationMarkedDuplicate | The event key is taken. |
| ApplicationApproved | The reviewer may sign create. The market is not live until create succeeds. |
| CommentAdded | Display text only. |

## 5.7 Business Invariants

BR-016, BR-017, BR-018, BR-019, and BR-001's rule that approval is what starts the request to open trading and the auction together. The catalog records that decision. Trading and Risk perform it.

## 5.8 Workflows

BP-001 through the review decision. The chain create is IX-004 and IX-005.

## 5.9 State Machines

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

Approved is not a trading-open state. Trading open lives in SUB-TRD.

# 6. Data Architecture

## 6.1 Data Ownership

Application, listing, comment, tags, and review log. Not projections of θ, and not the vault.

## 6.2 Data Entities

The aggregates above. Optional cover bytes are listing metadata.

## 6.3 Persistence Strategy

PostgreSQL through the catalog repositories. The Next.js process does not open the database.

## 6.4 Data Lifecycle

Applications remain as history after a decision. Listings remain after trading close so the lobby can name the market. Comments exist only while the market is live.

# 7. External Interfaces

## 7.1 Provided Interfaces

The catalog routes named in SYS-DEC-CPM-001 for SUB-CAT. IX-002, IX-003, IX-015, IX-018, and IX-021. IX-002 is an application. IX-021 is a comment.

## 7.2 Consumed Interfaces

Country header EXT-005. Public key from the caller. IX-022 is the liveness fact: the market id is present in the read-model projection. Density and balances are not imported.

## 7.3 Events

The domain events in §5.6. No broker publication.

## 7.4 External Integrations

None besides the header and the wallet public key.

### Anti-corruption

Toward Trading, the outbound parameters are family, prior, domain, grid, close time, and report-open time. Application status words are not part of that message. Toward the read model, IX-015 copies canonical English, optional locale, and the cover for the display card. Capital figures are not copied.

# 8. Security Architecture

Review authorization is allowlist equality on the submitted reviewer public key. That is R-ARCH-001. The signed create is not this context's authentication. Comments attribute to a wallet public key and cannot move funds. Region hide is not an authorization to settle.

# 9. Reliability and Error Handling

A rejected write leaves the previous application row. A duplicate write does not open a second market. A missing country header allows, unless the operator switch is on and the block list is non-empty.

## 9.1 Test Strategy

| Case | Later evidence |
|---|---|
| Pending application is absent from the live lobby | PAC-FR-004 |
| Second event key | PAC-FR-006 |
| Approve without a successful create | Not a live market. PAC-FR-005 |
| Blocked country hidden, unclassified allowed, empty list hidden for nobody | PAC-FR-025 |
| Comment does not change balances | PAC-FR-026 |
| Translation labeled, English recoverable, capital unchanged | PAC-FR-030 |

# 10. Deployment Mapping

`market-api` in the `readpath` crate. Colocation with the read model does not merge the aggregates.

# 11. Architecture Decisions

ADR-002 and ADR-008.

# 12. Requirements Allocation

Owner of SYS-FR-004, SYS-FR-005, SYS-FR-006, SYS-FR-025, SYS-FR-026, SYS-FR-030, and SYS-NFR-007. Supporting SYS-FR-007 and SYS-NFR-003. SUB-READ supports SYS-FR-026 through IX-022. This context remains the owner of the comment. SUB-READ supports SYS-FR-030 through IX-015. This context remains the owner of the locale strings and the cover.

# 13. Open Issues

R-ARCH-001 remains an architecture risk. It is not an unresolved product requirement.
