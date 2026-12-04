# Market Catalog Software Requirements Specification

**Document ID:** SUB-SRS-CAT
**Version:** 1.0.0
**Status:** Baselined
**Owner:** Requirements Lead
**Author:** Requirements Engineer
**Reviewers:** Requirements Reviewer
**Created:** 2026-12-03
**Last Updated:** 2026-12-04

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-03 | Requirements Engineer | Initial SRS for the Market Catalog bounded context. Listing behavior only. Trading and the risk pool perform the open. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Requirements Lead | Approved | 2026-12-04 |
| Technical Reviewer | Requirements Reviewer | Complete | 2026-12-04 |
| Approver | Requirements Lead | Approved | 2026-12-04 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| SUB-ARCH-CAT | Market Catalog Architecture Specification | 1.0.3 |
| SYS-REQ-CPM-001 | System Requirements Specification | 1.0.3 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |
| PAC-CPM-001 | Product Acceptance Criteria | 1.0.2 |
| SYS-CTX-CPM-001 | System Context Specification | 1.0.3 |
| G2-CPM-001 | Gate G2 — System Architecture Baseline Review | 1.8.0 |

The glossary is SUB-ARCH-CAT §5.1. This SRS does not redefine those terms and does not choose a storage layout.

---

# 1. Introduction

## 1.1 Purpose

Specify the software behavior of Market Catalog: applications, review decisions, one event key, region hiding, comments, and optional display translation.

## 1.2 Scope

In scope: the application, the review decision, the lobby gate, canonical English, the block list, comments, and optional locale and cover.

Out of scope: creating trading state, opening the risk pool, pricing, settlement, and the liveness fact used to admit a comment. Those stay with the owning contexts. Field-level schemas belong to the later design baseline.

## 1.3 Definitions

Authoritative glossary: SUB-ARCH-CAT §5.1.

| Term | Authoritative definition |
|---|---|
| Application | SUB-ARCH-CAT §5.1 |
| Event key | SUB-ARCH-CAT §5.1 |
| Canonical English | SUB-ARCH-CAT §5.1 |
| Review decision | SUB-ARCH-CAT §5.1 |
| Block list | SUB-ARCH-CAT §5.1 |
| Unclassified country | SUB-ARCH-CAT §5.1 |
| Comment | SUB-ARCH-CAT §5.1 |
| Translation | SUB-ARCH-CAT §5.1 |

Prediction market and open the prediction market keep the product definitions.

## 1.4 References

SYS-FR-004, SYS-FR-005, SYS-FR-006, SYS-FR-025, SYS-FR-026, SYS-FR-030. Supporting SYS-FR-007 and SYS-NFR-003 by carrying the reviewed family and the requested grid. SYS-NFR-005 for the live-listing gate. SYS-NFR-007 for canonical identity. SYS-NFR-009 for comments and region. SYS-IF-005. BR-001, BR-016, BR-017, BR-018, BR-019.

# 2. Software Overview

## 2.1 Product Perspective

Market Catalog is the listing authority. An application is not a live prediction market. Approval records a decision. Trading and Risk Capital perform the open.

## 2.2 Software Functions

Accept an application. Decide approve, reject, or duplicate. Refuse a second event key. Hide a listing by region. Accept a comment on a live market. Optionally store a labeled translation and a cover.

## 2.3 User Classes

The applicant, identified by a wallet public key. An allowlisted reviewer. A commenter with a wallet identity. A reader whose country may be unclassified.

## 2.4 Operating Environment

Listing and review are not on the 10 millisecond fill path. The signed create that follows approval is a settlement-chain action of Trading, signed by the reviewer wallet.

## 2.5 Constraints

No monthly availability percentage (SYS-NFR-004). No accessibility conformance level (SYS-NFR-011). BR-016 through BR-019 and BR-001 are cited, not copied (SYS-NFR-008). Locale and cover do not enter payable capital.

## 2.6 Assumptions

Participant Access has supplied the applicant public key. Market Read Model can say whether a market id is indexed as live. This context does not compute that fact.

# 3. Functional Requirements

## 3.1 Functional Requirement Inventory

| ID | Name | Source | Priority |
|---|---|---|---|
| CAT-SRS-FR-001 | Application is not live | SYS-FR-004 | Must |
| CAT-SRS-FR-002 | Review decision | SYS-FR-005 | Must |
| CAT-SRS-FR-003 | One event key | SYS-FR-006 | Must |
| CAT-SRS-FR-004 | Carry family and grid | SYS-FR-007, SYS-NFR-003 | Must |
| CAT-SRS-FR-005 | Region block | SYS-FR-025 | Must |
| CAT-SRS-FR-006 | Comments | SYS-FR-026 | Must |
| CAT-SRS-FR-007 | Canonical English | SYS-NFR-007 | Must |
| CAT-SRS-FR-008 | Official platform gate | SYS-NFR-005 | Must |
| CAT-SRS-FR-009 | External facts stay outside settlement | SYS-NFR-009 | Must |
| CAT-SRS-FR-010 | Translation and cover | SYS-FR-030 | Could |

## 3.2 Detailed Functional Requirements

### CAT-SRS-FR-001: Application is not live

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-004
**Related Business Rule:** BR-016
**Verification Method:** Test

**Requirement Statement:**

Market Catalog MUST accept an application that names one distribution family, the prior, the outcome domain, the trading close time, the report-open time, the resolution rule, and canonical English title, event, and description. An application MUST NOT be a live prediction market.

**Description:**

The lobby does not list a pending application as a live market.

**Preconditions:**

The applicant has a query credential. Close time is in the future at submission.

**Input:**

The fields named in the statement, plus the applicant public key.

**Processing Requirements:**

1. Store a pending application.
2. Reject a missing canonical English identity.
3. Reject an unsupported family.
4. Do not list the application in the live lobby.

**Output:**

A pending application, or a rejection.

**Postconditions:**

The application is pending, or it is refused as a duplicate under CAT-SRS-FR-003.

**Failure Conditions:**

Missing canonical English, an unsupported family, or a close time that is not in the future rejects the application and creates no live market.

**Acceptance Criteria:**

- [ ] AC-CAT-001: A complete application is pending and absent from the live lobby. PAC-FR-004.
- [ ] AC-CAT-002: Missing canonical English is rejected. PAC-FR-004.

**Related Interfaces:**

CAT-SRS-IF-001.

**Related Components:**

SUB-ARCH-CAT §4.

### CAT-SRS-FR-002: Review decision

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-005
**Related Business Rule:** BR-001
**Verification Method:** Test

**Requirement Statement:**

Market Catalog MUST let an allowlisted reviewer approve, reject, or mark duplicate. Approve MUST record the decision that trading and the risk auction are to open together. The applicant MUST NOT set protocol fee, platform identity, report window, challenge window, committee bond, or the risk-surplus share. Those values MUST be copied from the protocol. A rejected or duplicate application MUST NOT become a market. If the close time has passed, approval MUST NOT open a live market.

**Description:**

This context records the decision and the lobby gate. The reviewer wallet signs creation on the settlement chain. That signature is not a catalog password. Trading creates the trading state. Risk Capital opens the one pool.

**Preconditions:**

A pending application. For an approval that can open, current time is before the locked trading close, and committee bond is greater than zero.

**Input:**

Approve, reject, or duplicate, from a reviewer public key.

**Processing Requirements:**

1. Accept the decision only from an allowlisted reviewer.
2. On reject or duplicate, leave the application unopened.
3. On approve, record the protocol values, not applicant-chosen economics.
4. If close time has passed, do not present a live market.

**Output:**

A review decision. A live lobby entry only after creation succeeds and CAT-SRS-FR-008 holds.

**Postconditions:**

The market is eligible to be tradable only when creation succeeded. Otherwise the application remains unopened.

**Failure Conditions:**

A reviewer who is not allowlisted cannot decide. A passed close time does not produce a live market.

**Acceptance Criteria:**

- [ ] AC-CAT-003: Approve, reject, and duplicate are recorded. Only a successful approve can lead to a live lobby entry. PAC-FR-005.
- [ ] AC-CAT-004: Applicant-supplied protocol economics are ignored. PAC-FR-005.

**Related Interfaces:**

CAT-SRS-IF-002.

**Related Components:**

SUB-ARCH-CAT §4 and §8.

### CAT-SRS-FR-003: One event key

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-006
**Related Business Rule:** BR-017
**Verification Method:** Test

**Requirement Statement:**

Market Catalog MUST refuse a second application that names the same event key. It MUST NOT open two live prediction markets for that event.

**Description:**

One event has one listing. A race must leave at most one live market.

**Preconditions:**

An application or a live market already holds the event key.

**Input:**

A later application with that event key.

**Processing Requirements:**

1. Mark the later application duplicate or rejected.
2. Do not open a second live market.

**Output:**

One held event key.

**Postconditions:**

At most one live market exists for the event key.

**Failure Conditions:**

Two live markets for one event key is the defect.

**Acceptance Criteria:**

- [ ] AC-CAT-005: A second application for the same event key does not open a second market. PAC-FR-006.

**Related Interfaces:**

CAT-SRS-IF-001.

**Related Components:**

SUB-ARCH-CAT §4.

### CAT-SRS-FR-004: Carry family and grid

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-007, SYS-NFR-003
**Related Business Rule:** N/A — family immutability after open is Trading's rule.
**Verification Method:** Test

**Requirement Statement:**

Market Catalog MUST carry the reviewed distribution family and the requested grid size on the application. It MUST NOT store a second family after the market opens, and it MUST NOT be the authority that rewrites density.

**Description:**

Supporting duty. Trading locks the family. The grid rule's acceptance and default are Trading's. This context carries the request: omitted size is still the applicant's omission, and Trading applies the default of 256.

**Preconditions:**

An application names a family and may name a grid size.

**Input:**

Family and optional grid size.

**Processing Requirements:**

1. Keep the reviewed family with the application.
2. Pass that family and the requested size when the market is created.
3. Do not accept a later family change as a catalog edit of a live market.

**Output:**

The family and requested size for Trading.

**Postconditions:**

Catalog does not hold a competing family for the open market.

**Failure Conditions:**

An unsupported family never becomes an application under CAT-SRS-FR-001.

**Acceptance Criteria:**

- [ ] AC-CAT-006: The family Trading locks is the family on the approved application. PAC-FR-007.

**Related Interfaces:**

The parameter handoff named in SUB-ARCH-CAT §7.4.

**Related Components:**

SUB-ARCH-CAT §4.

### CAT-SRS-FR-005: Region block

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-025
**Related Business Rule:** BR-018
**Verification Method:** Test

**Requirement Statement:**

Market Catalog MUST hide a listing from a client whose classified country is on that listing's block list. When the country cannot be classified, the default MUST be allow. Fail-closed MUST be an operator switch and MUST apply only when the block list is non-empty. An empty block list MUST hide nobody.

**Description:**

The country comes from the optional headers in SYS-CTX-CPM-001 EXT-005, or from the operator default when that default is configured. This context does not require an embedded GeoIP database. Settlement, fills, and custody do not change because of the hide.

**Preconditions:**

A listing with a block list, and a request that may carry EXT-005.

**Input:**

The block list and the country classification, which may be absent.

**Processing Requirements:**

1. Hide the listing when the classified country is on the list.
2. Allow when the country is unclassified, unless the operator switch is on and the list is non-empty.
3. Hide nothing when the list is empty.
4. Reject a malformed region code at edit time.

**Output:**

The listing is visible or hidden for that request.

**Postconditions:**

On-chain positions are unchanged.

**Failure Conditions:**

A malformed region code is rejected and does not change the existing list.

**Acceptance Criteria:**

- [ ] AC-CAT-007: A listed country is hidden. An unclassified country is allowed by default. PAC-FR-025.
- [ ] AC-CAT-008: An empty block list hides nobody. PAC-FR-025.

**Related Interfaces:**

CAT-SRS-IF-003. SYS-IF-005.

**Related Components:**

SUB-ARCH-CAT §5.5. The service names there are architecture. This requirement states the decision, not a module split.

### CAT-SRS-FR-006: Comments

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-026
**Related Business Rule:** BR-019
**Verification Method:** Test

**Requirement Statement:**

Market Catalog MUST accept a comment on a live prediction market from an identified wallet. A comment MUST NOT change density, collateral, fees, or settlement. A comment on a market that is not live MUST be refused.

**Description:**

Liveness is the fact that the market id is indexed, supplied by Market Read Model. The comment does not write that projection.

**Preconditions:**

The market is indexed as live. The commenter has a wallet identity.

**Input:**

Comment text, market id, and the commenter's public key.

**Processing Requirements:**

1. Accept the comment only when the market is live.
2. Store and list the text.
3. Do not write density, collateral, fees, settlement, or the projection's capital fields.

**Output:**

A listed comment, or a refusal.

**Postconditions:**

Capital figures are unchanged.

**Failure Conditions:**

A comment on an unknown or not-yet-live market is refused.

**Acceptance Criteria:**

- [ ] AC-CAT-009: A comment on a live market is listed and moves no capital. PAC-FR-026.
- [ ] AC-CAT-010: A comment on a market that is not live is refused. PAC-FR-026.

**Related Interfaces:**

CAT-SRS-IF-004.

**Related Components:**

SUB-ARCH-CAT §4.

### CAT-SRS-FR-007: Canonical English

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-NFR-007
**Related Business Rule:** BR-016
**Verification Method:** Test

**Requirement Statement:**

Market Catalog MUST present a prediction market by its canonical English identity. That identity MUST NOT change after the market is open.

**Description:**

Market Read Model shows the identity. This context owns it. A translation does not replace it.

**Preconditions:**

A live market.

**Input:**

A request to read or to edit the identity.

**Processing Requirements:**

1. Provide title, event, and description in canonical English.
2. Reject a write that would change that English identity after open.

**Output:**

The canonical English identity, or a rejected edit.

**Postconditions:**

The open market's English identity is unchanged by a later edit.

**Failure Conditions:**

A live market with no canonical English identity is a defect. An after-open edit is rejected.

**Acceptance Criteria:**

- [ ] AC-CAT-011: Lobby identity is the canonical English identity. PAC-NFR-007.
- [ ] AC-CAT-012: English text does not change after open. PAC-FR-030.

**Related Interfaces:**

The listing read used by the lobby.

**Related Components:**

SUB-ARCH-CAT §4.

### CAT-SRS-FR-008: Official platform gate

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-NFR-005
**Related Business Rule:** N/A — the gate is SYS-NFR-005.
**Verification Method:** Test

**Requirement Statement:**

Market Catalog MUST show a market as live only when its platform identity is the official protocol.

**Description:**

This is the live-listing gate allocated to this context.

**Preconditions:**

A market exists or is being created.

**Input:**

The platform identity on that market.

**Processing Requirements:**

1. Compare it with the official protocol identity.
2. Withhold the live listing when they differ.

**Output:**

A live listing, or no live listing.

**Postconditions:**

An unofficial market is not shown as live.

**Failure Conditions:**

Showing an unofficial platform identity as a live market is the defect.

**Acceptance Criteria:**

- [ ] AC-CAT-013: A market whose platform identity is not official is absent from the live lobby. PAC-FR-005 and PAC-NFR-005.

**Related Interfaces:**

CAT-SRS-IF-002.

**Related Components:**

SUB-ARCH-CAT §8.

### CAT-SRS-FR-009: External facts stay outside settlement

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-NFR-009
**Related Business Rule:** BR-018, BR-019
**Verification Method:** Test

**Requirement Statement:**

A country header and a comment MUST NOT write the realized outcome or the recovery rate.

**Description:**

Resolution is the only writer of those facts. This context must not offer that write.

**Preconditions:**

A region hide or a comment.

**Input:**

The header or the comment text.

**Processing Requirements:**

1. Apply only the listing decision or the comment store.
2. Do not submit an outcome or a rate.

**Output:**

A hide decision or a comment.

**Postconditions:**

The realized outcome is unchanged.

**Failure Conditions:**

A comment or header that changes the recovery rate is a defect.

**Acceptance Criteria:**

- [ ] AC-CAT-014: Region hide and comments leave settlement accounts unchanged. PAC-NFR-009.

**Related Interfaces:**

CAT-SRS-IF-003, CAT-SRS-IF-004.

**Related Components:**

SUB-ARCH-CAT §2.3.

### CAT-SRS-FR-010: Translation and cover

**Type:** Functional
**Priority:** Could
**Status:** Baselined
**Source System Requirement:** SYS-FR-030
**Related Business Rule:** BR-016
**Verification Method:** Test

**Requirement Statement:**

Market Catalog MAY store optional BCP-47 strings for title, event, and description, and MAY store an optional cover image as listing metadata. Display MUST prefer the user's locale, then a parent locale, then English. Non-English text MUST be labeled as a translation and MUST be switchable back to English. Search MUST match canonical English and the requested locale. Locale strings and the cover MUST NOT create a second market and MUST NOT enter payable capital.

**Description:**

Could priority. Absence of a translation does not fail any Must requirement. Market Read Model displays the locale and the cover. This context owns the metadata.

**Preconditions:**

Canonical English already identifies the event.

**Input:**

Optional locale strings, an optional cover, and the reader's locale.

**Processing Requirements:**

1. Store the optional metadata against the existing listing.
2. Select locale, then parent, then English.
3. Label non-English text as a translation.
4. Do not create a market and do not write capital figures.

**Output:**

The selected text and the cover, or English alone.

**Postconditions:**

The live market count and capital figures are unchanged.

**Failure Conditions:**

A write that would alter canonical English after open is rejected under CAT-SRS-FR-007.

**Acceptance Criteria:**

- [ ] AC-CAT-015: A matching locale is labeled and can be switched back to English. PAC-FR-030.
- [ ] AC-CAT-016: Cover and locale do not create a second market. PAC-FR-030.

**Related Interfaces:**

The display handoff in SUB-ARCH-CAT §7.4. IX-015.

**Related Components:**

SUB-ARCH-CAT §4.

## 3.3 Business Workflows

BP-001 starts with CAT-SRS-FR-001 and CAT-SRS-FR-002. The open itself is Trading and Risk Capital. Comments and region hiding are not a separate business process in SYS-REQ-CPM-001 §3.3.

## 3.4 State Management

The software must distinguish a pending application, a rejected application, a duplicate application, and an approved application. An application is not a live market. Live listing is a separate fact and requires the official platform identity.

## 3.5 Exception Handling

See §8. A rejected write leaves the previous application.

# 4. External Interface Requirements

## 4.1 User Interfaces

The client provides create, review, lobby, and comment entry under SYS-IF-006. This SRS requires the behaviors above and does not specify layout.

## 4.2 Software Interfaces

### CAT-SRS-IF-001: Submit an application

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-004
**Verification Method:** Test

**Requirement Statement:**

An identified applicant MUST be able to submit one application. The submission MUST NOT create a live market.

**Input:** The application fields and the applicant public key.

**Output:** Pending, or rejected.

**Failure Conditions:** CAT-SRS-FR-001 and CAT-SRS-FR-003.

**Acceptance Criteria:**

- [ ] AC-CAT-001.

### CAT-SRS-IF-002: Review

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-005
**Verification Method:** Test

**Requirement Statement:**

An allowlisted reviewer MUST be able to approve, reject, or mark duplicate. The decision MUST be attributed to the reviewer public key.

**Input:** The decision and the reviewer public key.

**Output:** The recorded decision.

**Failure Conditions:** A reviewer who is not allowlisted is refused.

**Acceptance Criteria:**

- [ ] AC-CAT-003.

### CAT-SRS-IF-003: Region classification input

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-IF-005, SYS-FR-025
**Verification Method:** Test

**Requirement Statement:**

Market Catalog MUST read the region only from the optional headers named for EXT-005, or from the operator default when that default is configured. It MUST NOT require an embedded GeoIP database.

**Input:** Optional country header, or the configured default.

**Output:** Classified country, or unclassified.

**Failure Conditions:** Absence is unclassified, not a country code.

**Acceptance Criteria:**

- [ ] AC-CAT-007.

### CAT-SRS-IF-004: Comment

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-026
**Verification Method:** Test

**Requirement Statement:**

An identified wallet MUST be able to submit a comment on a live market. The interface MUST NOT accept a capital change.

**Input:** Text, market id, public key, and the liveness fact.

**Output:** A stored comment, or a refusal.

**Failure Conditions:** CAT-SRS-FR-006.

**Acceptance Criteria:**

- [ ] AC-CAT-009.

## 4.3 Communication Interfaces

Outbound creation parameters are family, prior, domain, grid, close time, and report-open time. Application status words are not part of that message. IX-015 carries canonical English, optional locale, and the cover. Capital figures are not part of that message.

## 4.4 Protocol Requirements

Review authorization is allowlist equality on the reviewer public key, as already recorded in SUB-ARCH-CAT §8. This SRS requires the allowlist behavior and does not define a second authentication scheme.

# 5. Data Requirements

## 5.1 Input Data

Application fields, review decision, block list, country classification, comment text, optional locale and cover.

## 5.2 Output Data

Pending or decided application, live-listing visibility, comment list, selected locale text.

## 5.3 Data Validation

Canonical English is required. Family must be one of the five families Trading can lock. Region codes must be well formed. Comments require a live market id.

## 5.4 Data Integrity

One event key. English identity frozen after open. Comments and locale do not alter capital. A duplicate race leaves one live market.

## 5.5 Data Retention

Applications remain as history after a decision. Listings remain after trading close so the market can still be named. Comments exist only while the market is live.

# 6. Non-Functional Requirements

## 6.1 Performance

No fill-budget target is allocated. Listing and review are outside SYS-NFR-001.

## 6.2 Availability

N/A — §2.5.

## 6.3 Reliability

A rejected application write leaves the previous application. A duplicate write does not open a second market.

## 6.4 Security

### CAT-SRS-NFR-001: Reviewer allowlist

**Category:** Security
**Priority:** Must
**Source:** SYS-FR-005
**Verification Method:** Test

**Requirement Statement:**

Only an allowlisted reviewer public key MUST be able to record a review decision.

**Measurement Method:**

Submit a decision from a key on the list and from a key off the list.

**Workload Conditions:**

One pending application.

**Acceptance Threshold:**

The listed key's decision is recorded. The other is refused and the application stays pending. PAC-FR-005.

**Verification Environment:**

The product acceptance environment for PAC-FR-005.

## 6.5 Privacy

Region handling must not change settlement. SYS-FR-025 and CAT-SRS-FR-009. No additional privacy target is allocated.

## 6.6 Scalability

N/A — many markets are SYS-NFR-006, owned by Risk Capital with Trading isolating density. Catalog must be able to name each of those markets. No separate numeric capacity is allocated.

## 6.7 Maintainability

A change to a commercial formula must be made in BR-CPM-001, not in a second catalog statement.

## 6.8 Observability

N/A — the operations screen is Market Read Model. Catalog does not own keeper health.

# 7. Business Rules

| Rule | How this SRS uses it |
|---|---|
| BR-001 | CAT-SRS-FR-002 cites the joint open as the content of approval. |
| BR-016 | CAT-SRS-FR-001 and CAT-SRS-FR-007 cite canonical English. |
| BR-017 | CAT-SRS-FR-003 cites one event key. |
| BR-018 | CAT-SRS-FR-005 cites the region policy, including unclassified allow. |
| BR-019 | CAT-SRS-FR-006 cites comments as not capital. |

# 8. Error and Exception Requirements

| Condition | Required behavior | Requirement |
|---|---|---|
| Missing canonical English or unsupported family | Reject the application | CAT-SRS-FR-001 |
| Close time already passed | Do not open | CAT-SRS-FR-002 |
| Second event key | Duplicate or reject; one live market | CAT-SRS-FR-003 |
| Unclassified country | Allow, unless fail-closed is on and the list is non-empty | CAT-SRS-FR-005 |
| Malformed region code | Reject the edit | CAT-SRS-FR-005 |
| Comment on a market that is not live | Refuse | CAT-SRS-FR-006 |
| English edit after open | Reject | CAT-SRS-FR-007 |
| Reviewer not allowlisted | Refuse the decision | CAT-SRS-NFR-001 |

# 9. Operational Requirements

The fail-closed switch is an operator switch. It does nothing when the block list is empty. No other operator duty is allocated to listing.

# 10. Acceptance Criteria

PAC-FR-004, PAC-FR-005, PAC-FR-006, PAC-FR-025, PAC-FR-026, PAC-FR-030, PAC-NFR-005 for the live gate, PAC-NFR-007, and PAC-NFR-009.

# 11. Requirement Traceability

| SRS ID | System source | Architecture | Acceptance |
|---|---|---|---|
| CAT-SRS-FR-001 | SYS-FR-004 | SUB-ARCH-CAT §2.1 | PAC-FR-004 |
| CAT-SRS-FR-002 | SYS-FR-005 | SUB-ARCH-CAT §5.1 | PAC-FR-005 |
| CAT-SRS-FR-003 | SYS-FR-006 | SUB-ARCH-CAT §5.1 | PAC-FR-006 |
| CAT-SRS-FR-004 | SYS-FR-007, SYS-NFR-003 | SUB-ARCH-CAT §7.4 | PAC-FR-007 |
| CAT-SRS-FR-005 | SYS-FR-025, SYS-IF-005 | SUB-ARCH-CAT §5.5 | PAC-FR-025 |
| CAT-SRS-FR-006 | SYS-FR-026 | SUB-ARCH-CAT §5.1 | PAC-FR-026 |
| CAT-SRS-FR-007 | SYS-NFR-007 | SUB-ARCH-CAT §5.1 | PAC-NFR-007 |
| CAT-SRS-FR-008 | SYS-NFR-005 | SUB-ARCH-CAT §8 | PAC-NFR-005 |
| CAT-SRS-FR-009 | SYS-NFR-009 | SUB-ARCH-CAT §2.3 | PAC-NFR-009 |
| CAT-SRS-FR-010 | SYS-FR-030 | SUB-ARCH-CAT §5.1 | PAC-FR-030 |
| CAT-SRS-IF-001 | SYS-FR-004 | SUB-ARCH-CAT §7.1 | PAC-FR-004 |
| CAT-SRS-IF-002 | SYS-FR-005 | SUB-ARCH-CAT §8 | PAC-FR-005 |
| CAT-SRS-IF-003 | SYS-IF-005 | SUB-ARCH-CAT §7.2 | PAC-FR-025 |
| CAT-SRS-IF-004 | SYS-FR-026 | SUB-ARCH-CAT §7.1 | PAC-FR-026 |
| CAT-SRS-NFR-001 | SYS-FR-005 | SUB-ARCH-CAT §8 | PAC-FR-005 |

# 12. Open Issues

None. SYS-FR-030 remains Could. It is specified, not unresolved.
