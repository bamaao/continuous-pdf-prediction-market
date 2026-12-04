# Market Read Model Software Requirements Specification

**Document ID:** SUB-SRS-READ
**Version:** 1.0.1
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
| 1.0.0 | 2026-12-03 | Requirements Engineer | Initial SRS for the Market Read Model bounded context. Display and replay behavior only. The receipt and the balances stay with their owners. |
| 1.0.1 | 2026-12-03 | Requirements Engineer | Closed the read-model wording in B-G4-001. Keeper checkpoint is Trading's commit and stays off this screen. A settlement-chain checkpoint remains the negative fill criterion. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Requirements Lead | Approved | 2026-12-04 |
| Technical Reviewer | Requirements Reviewer | Complete | 2026-12-04 |
| Approver | Requirements Lead | Approved | 2026-12-04 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| SUB-ARCH-READ | Market Read Model Architecture Specification | 1.0.3 |
| SUB-ARCH-NTF | Notification Architecture Specification | 1.0.3 |
| SYS-REQ-CPM-001 | System Requirements Specification | 1.0.3 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |
| PAC-CPM-001 | Product Acceptance Criteria | 1.0.2 |
| G2-CPM-001 | Gate G2 — System Architecture Baseline Review | 1.8.0 |

The glossary is SUB-ARCH-READ §5.1. Coverage and recovery rate stay different words. This SRS does not choose a database product or a table layout.

---

# 1. Introduction

## 1.1 Purpose

Specify the software behavior of the Market Read Model: what a person and an operator can read, and what a read must not decide.

## 1.2 Scope

In scope: coverage display, portfolio and public result, the operations view, the fill journal used for replay, the liveness fact for comments, and display of locale and cover.

Out of scope: accepting a buy, moving USDC, writing the heartbeat, owning canonical English, and writing the recovery rate. Consistency boundaries stay in SUB-ARCH-READ.

## 1.3 Definitions

Authoritative glossary: SUB-ARCH-READ §5.1.

| Term | Authoritative definition |
|---|---|
| Projection | SUB-ARCH-READ §5.1 |
| Lag | SUB-ARCH-READ §5.1 |
| Preview | SUB-ARCH-READ §5.1 |
| Fill journal | SUB-ARCH-READ §5.1 |
| Operations view | SUB-ARCH-READ §5.1 |

Heartbeat keeps the Notification definition. This context displays it and does not redefine it.

## 1.4 References

SYS-FR-014, SYS-FR-027, SYS-FR-029. Supporting SYS-FR-010, SYS-FR-026, SYS-FR-028, SYS-FR-030. SYS-NFR-007, SYS-NFR-010, SYS-NFR-013. PAC-FR-014, PAC-FR-027, PAC-FR-029, PAC-FR-030, PAC-NFR-007, PAC-NFR-010, PAC-NFR-013.

# 2. Software Overview

## 2.1 Product Perspective

The read model is a projection. It is not a second trading book and not a second ledger.

## 2.2 Software Functions

Show coverage without deciding a buy. Show positions, vault cash, and the public result. Show the operations figures without a withdraw. Append a journal entry only for a receipted fill. Tell Catalog whether a market id is indexed as live. Display locale and cover without writing capital.

## 2.3 User Classes

The person reading a portfolio. Any reader of a public result. The operator reading the operations view. No signer role exists here.

## 2.4 Operating Environment

Reads are query operations. They are not the fast fill path and are not settlement. A projection may lag the chain. Lag must be visible.

## 2.5 Constraints

No monthly availability percentage (SYS-NFR-004). No accessibility conformance level (SYS-NFR-011). No commercial formula is restated (SYS-NFR-008). Rebuilding a projection does not create a fill and does not move USDC.

## 2.6 Assumptions

Trading, Custody, Resolution, Catalog, and Notification are the sources. When a source is unavailable, the read fails visibly or shows lag. It does not invent a healthy source.

# 3. Functional Requirements

## 3.1 Functional Requirement Inventory

| ID | Name | Source | Priority |
|---|---|---|---|
| READ-SRS-FR-001 | Coverage display | SYS-FR-014 | Must |
| READ-SRS-FR-002 | Portfolio and public result | SYS-FR-027 | Must |
| READ-SRS-FR-003 | Operations view | SYS-FR-029 | Must |
| READ-SRS-FR-004 | Fill journal | SYS-FR-028 | Must |
| READ-SRS-FR-005 | Liveness fact | SYS-FR-026 | Must |
| READ-SRS-FR-006 | Locale and cover display | SYS-FR-030 | Could |
| READ-SRS-FR-007 | Preview is not the price | SYS-FR-010 | Must |
| READ-SRS-FR-008 | Public projection | SYS-NFR-010 | Must |
| READ-SRS-FR-009 | English identity and explicit ticket | SYS-NFR-007 | Must |
| READ-SRS-FR-010 | Health signals | SYS-NFR-013 | Must |

## 3.2 Detailed Functional Requirements

### READ-SRS-FR-001: Coverage display

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-014
**Related Business Rule:** BR-004
**Verification Method:** Test

**Requirement Statement:**

While trading is open, the read model MUST display coverage. Coverage MUST NOT accept or reject a buy, and MUST NOT be presented as the recovery rate.

**Description:**

Coverage is computed for display from locked capital and theoretical maximum liability supplied by the owning contexts. The buy path ignores it.

**Preconditions:**

A live market with a readable book.

**Input:**

Locked-capital facts and the book facts needed to show theoretical maximum liability.

**Processing Requirements:**

1. Show coverage.
2. Do not offer an accept or reject decision.
3. Do not label coverage as the recovery rate.

**Output:**

A coverage figure, or a visible failure to compute it.

**Postconditions:**

No balance changes because coverage was displayed.

**Failure Conditions:**

If coverage cannot be computed, the display fails visibly. The buy path still follows Trading's soft-solvency rule.

**Acceptance Criteria:**

- [ ] AC-READ-001: Coverage is shown while trading is open and is not a buy decision. PAC-FR-014.
- [ ] AC-READ-002: An uncomputable coverage figure is a visible failure, not a silent number. PAC-FR-014.

**Related Interfaces:**

READ-SRS-IF-001.

**Related Components:**

SUB-ARCH-READ §4.

### READ-SRS-FR-002: Portfolio and public result

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-027
**Related Business Rule:** N/A — the read is SYS-FR-027.
**Verification Method:** Test

**Requirement Statement:**

The read model MUST show a person their positions, vault cash, and estimated coverage, and MUST show the public result of a market after it is known. The portfolio MUST NOT be a second trading book.

**Description:**

The sources are Custody, Trading, and Resolution. This context does not own the balances. Estimated coverage is a display figure.

**Preconditions:**

The person has a wallet public key. A projection or a source read is available.

**Input:**

The public key, and the source facts.

**Processing Requirements:**

1. Return positions and vault cash for that key.
2. Return the public resolution when it is known.
3. Do not move USDC.
4. Do not accept a buy through this read.

**Output:**

The portfolio and, when known, the public result.

**Postconditions:**

The read does not move USDC.

**Failure Conditions:**

A stale projection is labeled by its lag and is not presented as the fill receipt.

**Acceptance Criteria:**

- [ ] AC-READ-003: Portfolio shows positions, vault cash, and estimated coverage for the key. PAC-FR-027.
- [ ] AC-READ-004: A lagged projection is labeled and is not called the receipt. PAC-FR-027.

**Related Interfaces:**

READ-SRS-IF-002.

**Related Components:**

SUB-ARCH-READ §4.

### READ-SRS-FR-003: Operations view

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-029
**Related Business Rule:** N/A.
**Verification Method:** Test

**Requirement Statement:**

The operations view MUST show index lag, coverage, vault identity, adjustment-pool balance, cover-pool balance and its claim window, keeper heartbeat, and per-market adjustment taps by market name. It MUST NOT withdraw the vault. It MUST NOT expose keeper close, the keeper checkpoint, or an alert. The keeper checkpoint is Trading's commit of a delegated book.

**Description:**

The heartbeat is Notification's record: slot, time, last action, market, and ok. This view displays it. A missing heartbeat is shown as not healthy. Keeper writes stay on the keeper interface.

**Preconditions:**

The system is running, or a dependency is down.

**Input:**

The projection, the heartbeat read, and the pool figures.

**Processing Requirements:**

1. Show each named figure, or an explicit failure for the one that cannot be read.
2. Offer no withdraw control.
3. Offer no keeper close, no keeper checkpoint, and no alert action.

**Output:**

The operations view.

**Postconditions:**

Using the view does not move USDC.

**Failure Conditions:**

A missing heartbeat shown as healthy is a defect. A withdraw control on the view is a defect.

**Acceptance Criteria:**

- [ ] AC-READ-005: The view shows the named figures and has no withdraw. PAC-FR-029.
- [ ] AC-READ-006: A missing heartbeat is not healthy. PAC-FR-029.

**Related Interfaces:**

READ-SRS-IF-003.

**Related Components:**

SUB-ARCH-READ §4.

### READ-SRS-FR-004: Fill journal

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-028
**Related Business Rule:** BR-023
**Verification Method:** Test

**Requirement Statement:**

The read model MUST keep an ordered fill journal of receipted fills so replay can restore the density. A settlement-chain checkpoint MUST NOT be required for an entry to count. The journal MUST NOT outrank a missing receipt, and replay MUST NOT invent a fill.

**Description:**

Supporting duty. Trading owns the receipt. The journal is not a second authority.

**Preconditions:**

A buy has a receipt, or a replay is requested after a trading node stops.

**Input:**

Receipted fills, in order.

**Processing Requirements:**

1. Append a journal entry only for a receipted fill.
2. Replay that order to restore the density.
3. Do not append an unreceipted request.

**Output:**

A restored density that matches the receipted fills, or a refusal to invent fills.

**Postconditions:**

The journal does not create a position the receipt does not support.

**Failure Conditions:**

An incomplete replay that invents a fill is a defect.

**Acceptance Criteria:**

- [ ] AC-READ-007: Replay restores density from receipted fills and does not wait for a settlement-chain checkpoint. PAC-FR-028.
- [ ] AC-READ-008: An unreceipted buy has no journal entry. PAC-FR-028.

**Related Interfaces:**

READ-SRS-IF-004.

**Related Components:**

SUB-ARCH-READ §4.

### READ-SRS-FR-005: Liveness fact

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-026
**Related Business Rule:** BR-019
**Verification Method:** Test

**Requirement Statement:**

The read model MUST tell Market Catalog whether a market id is indexed as live. That fact MUST NOT be written by a comment, and the read model MUST NOT store the comment.

**Description:**

Supporting duty. Catalog owns the comment.

**Preconditions:**

A market id is queried.

**Input:**

The market id.

**Processing Requirements:**

1. Answer whether the id is indexed as live.
2. Do not accept comment text.

**Output:**

Live, or not live.

**Postconditions:**

The projection's capital fields are unchanged by the question.

**Failure Conditions:**

Storing a comment in this context is a defect.

**Acceptance Criteria:**

- [ ] AC-READ-009: Catalog can read liveness, and a comment does not change the projection. PAC-FR-026.

**Related Interfaces:**

The liveness read named IX-022.

**Related Components:**

SUB-ARCH-READ §7.2.

### READ-SRS-FR-006: Locale and cover display

**Type:** Functional
**Priority:** Could
**Status:** Baselined
**Source System Requirement:** SYS-FR-030
**Related Business Rule:** BR-016
**Verification Method:** Test

**Requirement Statement:**

The read model MUST display the locale strings and the cover supplied by Market Catalog. It MUST prefer the user's locale, then a parent locale, then English. Non-English text MUST be labeled as a translation. The display MUST NOT write the projection's capital fields and MUST NOT replace canonical English.

**Description:**

Could priority, matching SYS-FR-030. Catalog owns the metadata.

**Preconditions:**

Canonical English identifies the market. Locale and cover may be absent.

**Input:**

The catalog metadata and the reader's locale.

**Processing Requirements:**

1. Select locale, then parent, then English.
2. Label a translation.
3. Leave capital fields unchanged.

**Output:**

The card text and the cover.

**Postconditions:**

Live market count and capital figures are unchanged.

**Failure Conditions:**

A display that drops canonical English with no way back is a defect.

**Acceptance Criteria:**

- [ ] AC-READ-010: The card can show a labeled translation and return to English. PAC-FR-030.

**Related Interfaces:**

IX-015.

**Related Components:**

SUB-ARCH-READ §7.2.

### READ-SRS-FR-007: Preview is not the price

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-010
**Related Business Rule:** BR-006
**Verification Method:** Test

**Requirement Statement:**

A preview price MUST be computed for display only. The read model MUST NOT be the pricing authority. The buy MUST be priced again by Trading.

**Description:**

Supporting duty. Showing a preview does not freeze the cost.

**Preconditions:**

A person is looking at an outcome set before signing.

**Input:**

The current displayed density and the set.

**Processing Requirements:**

1. Show a preview.
2. Do not record it as the fill price.

**Output:**

A preview.

**Postconditions:**

No position is created by the preview.

**Failure Conditions:**

Treating the preview as the receipt is a defect.

**Acceptance Criteria:**

- [ ] AC-READ-011: A preview creates no position. PAC-FR-010.

**Related Interfaces:**

READ-SRS-IF-001.

**Related Components:**

SUB-ARCH-READ §5.1 Preview.

### READ-SRS-FR-008: Public projection

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-NFR-010
**Related Business Rule:** N/A.
**Verification Method:** Test

**Requirement Statement:**

The projection of a receipted fill MUST be public. It MAY lag. It MUST NOT be a private history that contradicts the receipt.

**Description:**

Supporting duty. Trading owns the receipt.

**Preconditions:**

A receipted fill.

**Input:**

The public fill.

**Processing Requirements:**

1. Publish the projection of that fill.
2. If the projection lags, show lag rather than a different history.

**Output:**

The public projection.

**Postconditions:**

An operator-private store is not the only place the fill exists.

**Failure Conditions:**

A projection that contradicts the receipt and is presented as authoritative is a defect.

**Acceptance Criteria:**

- [ ] AC-READ-012: A third party can observe the fill from the public projection, and lag is not a second history. PAC-NFR-010.

**Related Interfaces:**

READ-SRS-IF-002.

**Related Components:**

SUB-ARCH-READ §8.

### READ-SRS-FR-009: English identity and explicit ticket

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-NFR-007
**Related Business Rule:** BR-016
**Verification Method:** Test

**Requirement Statement:**

The read model MUST present a prediction market by the canonical English identity Catalog owns, and MUST present a ticket as the explicit outcome set Trading recorded.

**Description:**

A translation under READ-SRS-FR-006 does not replace the canonical identity.

**Preconditions:**

A live market and a position.

**Input:**

The canonical identity and the outcome set.

**Processing Requirements:**

1. Show the English identity on the market card.
2. Show the outcome set on the ticket.
3. Do not edit the English identity.

**Output:**

The card and the ticket.

**Postconditions:**

The identity and the set match their owners.

**Failure Conditions:**

A live market card with no canonical English identity is a defect. An unlabeled balance in place of the set is a defect.

**Acceptance Criteria:**

- [ ] AC-READ-013: Lobby and ticket views show the English identity and the set. PAC-NFR-007.

**Related Interfaces:**

READ-SRS-IF-001, READ-SRS-IF-002.

**Related Components:**

SUB-ARCH-READ §5.7.

### READ-SRS-FR-010: Health signals

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-NFR-013
**Related Business Rule:** N/A.
**Verification Method:** Test

**Requirement Statement:**

An operator MUST be able to see whether the index is lagging, whether the keeper heartbeat is current, and whether the read path answers. Those signals MUST NOT include a vault withdraw. A silent healthy status while the heartbeat is absent MUST NOT be returned.

**Description:**

This is the health obligation beside the fuller operations view in READ-SRS-FR-003.

**Preconditions:**

The processes are deployed.

**Input:**

Index lag, the heartbeat, and the read path's own ability to answer.

**Processing Requirements:**

1. Return the signals or an explicit failure.
2. If the heartbeat is absent, do not report healthy.

**Output:**

Health, or an explicit failure.

**Postconditions:**

No USDC moves.

**Failure Conditions:**

A silent healthy status while the heartbeat is absent is a defect.

**Acceptance Criteria:**

- [ ] AC-READ-014: Absent heartbeat is not a healthy status. PAC-NFR-013.

**Related Interfaces:**

READ-SRS-IF-003.

**Related Components:**

SUB-ARCH-READ §9.

## 3.3 Business Workflows

The person reads a portfolio during and after BP-002 and BP-004. The operator reads health. Replay is the supporting step of SYS-FR-028. None of these reads is a trading or settlement workflow.

## 3.4 State Management

A projection is current for a slot, or lagging. Stale remains displayable if lag is shown. Lag is not a business lifecycle of the market. The market's trading and resolution states stay with their owners.

## 3.5 Exception Handling

Indexer failure surfaces as lag or a failed read. It does not unset a receipt. See §8.

# 4. External Interface Requirements

## 4.1 User Interfaces

Lobby, market, portfolio, and the read-only operations screen are client screens under SYS-IF-006. This SRS requires the data on them and forbids a withdraw on the operations screen.

## 4.2 Software Interfaces

### READ-SRS-IF-001: Market display

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-014, SYS-NFR-007
**Verification Method:** Test

**Requirement Statement:**

A reader MUST be able to read a live market's canonical identity, coverage, and a preview. The read MUST NOT accept a buy.

**Input:** Market id.

**Output:** Identity, coverage or a visible failure, and a preview.

**Failure Conditions:** READ-SRS-FR-001.

**Acceptance Criteria:**

- [ ] AC-READ-001.

### READ-SRS-IF-002: Portfolio and result

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-027
**Verification Method:** Test

**Requirement Statement:**

A reader MUST be able to read positions, vault cash, and estimated coverage for a public key, and the public result when it is known.

**Input:** Public key and market id.

**Output:** The portfolio facts. Lag is labeled when the projection is stale.

**Failure Conditions:** READ-SRS-FR-002.

**Acceptance Criteria:**

- [ ] AC-READ-003.

### READ-SRS-IF-003: Operations and health

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-029, SYS-NFR-013
**Verification Method:** Test

**Requirement Statement:**

An operator MUST be able to read the operations figures and the health signals. The interface MUST NOT accept a withdraw, a keeper close, a keeper checkpoint, or an alert. The keeper checkpoint is Trading's commit of a delegated book.

**Input:** An operations read.

**Output:** The figures, or an explicit failure. Heartbeat absence is not healthy.

**Failure Conditions:** READ-SRS-FR-003 and READ-SRS-FR-010.

**Acceptance Criteria:**

- [ ] AC-READ-005.
- [ ] AC-READ-014.

### READ-SRS-IF-004: Journal replay

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-028
**Verification Method:** Test

**Requirement Statement:**

Replay MUST accept the ordered receipted journal and MUST restore density without requiring a settlement-chain checkpoint.

**Input:** The journal of receipted fills.

**Output:** Restored density, or a refusal to invent fills.

**Failure Conditions:** READ-SRS-FR-004.

**Acceptance Criteria:**

- [ ] AC-READ-007.

## 4.3 Communication Interfaces

The heartbeat is read as IX-024's five facts. Locale and cover are read as IX-015. Liveness is IX-022. Chain accounts are translated into display facts. A display push may fan out a projection update. That push is not a receipt. No message-broker protocol is required.

## 4.4 Protocol Requirements

Reads do not authorize writes. Portfolio reads filtered by a public key do not become that key's signer.

# 5. Data Requirements

## 5.1 Input Data

Chain facts, catalog identity and optional locale, the heartbeat, receipted fills, locked-capital facts.

## 5.2 Output Data

Coverage, preview, portfolio, public result, operations figures, health, liveness, journal order.

## 5.3 Data Validation

A journal entry requires a receipt. Coverage that cannot be computed is not a zero presented as success. An absent heartbeat is not ok. Canonical English is shown as Catalog supplied it.

## 5.4 Data Integrity

Rebuilding replaces displayed rows and does not create a fill. The projection is not a second history. Capital fields are not written by locale, cover, or comments.

## 5.5 Data Retention

Displayed rows may be dropped and rebuilt from the chain and the journal. Dropping them does not drop a receipt. The journal remains the replay record of receipted fills.

# 6. Non-Functional Requirements

## 6.1 Performance

No query-latency number is allocated. The 10 millisecond budget remains Trading's fill path. This SRS does not add one.

## 6.2 Availability

N/A — §2.5.

## 6.3 Reliability

### READ-SRS-NFR-001: Lag is not a receipt

**Category:** Reliability
**Priority:** Must
**Source:** SYS-FR-027, SYS-FR-028
**Verification Method:** Test

**Requirement Statement:**

A lagged or rebuilt projection MUST NOT be treated as the existence condition of a fill.

**Measurement Method:**

Compare a lagged projection with a receipt, and rebuild after dropping displayed rows.

**Workload Conditions:**

One receipted fill and one stopped indexer.

**Acceptance Threshold:**

The receipt still defines the fill. The rebuild does not invent a fill. Lag is labeled. PAC-FR-027 and PAC-FR-028.

**Verification Environment:**

The product acceptance environment for those scenarios.

## 6.4 Security

The operations view has no withdraw. Reads do not authorize writes. READ-SRS-FR-003.

## 6.5 Privacy

The portfolio is the person's own public-key facts. Fills stay public under READ-SRS-FR-008. No additional privacy target is allocated.

## 6.6 Scalability

The projection may cover many markets. No numeric query-capacity target is allocated beyond the isolation already required of the owning contexts.

## 6.7 Maintainability

Display nouns use the product language. A source-field name is not a second product term.

## 6.8 Observability

READ-SRS-FR-010 is the observability requirement. Index lag, heartbeat currency, and whether the read path answers are the signals. They include no vault withdraw.

# 7. Business Rules

| Rule | How this SRS uses it |
|---|---|
| BR-004 | READ-SRS-FR-001 cites coverage as display, not admission. |
| BR-016 | READ-SRS-FR-009 cites canonical English. |
| BR-019 | READ-SRS-FR-005 cites a comment as not a projection write. |
| BR-023 | READ-SRS-FR-004 cites replay of receipted fills. |

The recovery rate is displayed only when Resolution has published it. This SRS does not compute it.

# 8. Error and Exception Requirements

| Condition | Required behavior | Requirement |
|---|---|---|
| Coverage cannot be computed | Visible failure; buy path unchanged | READ-SRS-FR-001 |
| Stale projection | Label lag; do not call it the receipt | READ-SRS-FR-002 |
| Heartbeat absent | Not healthy; no withdraw | READ-SRS-FR-003, READ-SRS-FR-010 |
| Unreceipted buy | No journal entry | READ-SRS-FR-004 |
| Comment text presented here | Do not store it | READ-SRS-FR-005 |
| Preview | No position | READ-SRS-FR-007 |

# 9. Operational Requirements

Operators use the operations view and the keeper interface. The view is read-only. Keeper close, the keeper checkpoint, and alert are SYS-IF-007 and are not requests of this context. The keeper checkpoint is Trading's commit of a delegated book under TRD-SRS-FR-015. A settlement-chain checkpoint still does not define a fill.

# 10. Acceptance Criteria

PAC-FR-014, PAC-FR-026, PAC-FR-027, PAC-FR-028, PAC-FR-029, PAC-FR-030, PAC-NFR-007, PAC-NFR-010, and PAC-NFR-013.

# 11. Requirement Traceability

| SRS ID | System source | Architecture | Acceptance |
|---|---|---|---|
| READ-SRS-FR-001 | SYS-FR-014 | SUB-ARCH-READ §5.1 | PAC-FR-014 |
| READ-SRS-FR-002 | SYS-FR-027 | SUB-ARCH-READ §2.1 | PAC-FR-027 |
| READ-SRS-FR-003 | SYS-FR-029 | SUB-ARCH-READ §5.1 | PAC-FR-029 |
| READ-SRS-FR-004 | SYS-FR-028 | SUB-ARCH-READ §5.1 | PAC-FR-028 |
| READ-SRS-FR-005 | SYS-FR-026 | SUB-ARCH-READ §7.2 | PAC-FR-026 |
| READ-SRS-FR-006 | SYS-FR-030 | SUB-ARCH-READ §7.2 | PAC-FR-030 |
| READ-SRS-FR-007 | SYS-FR-010 | SUB-ARCH-READ §5.1 | PAC-FR-010 |
| READ-SRS-FR-008 | SYS-NFR-010 | SUB-ARCH-READ §8 | PAC-NFR-010 |
| READ-SRS-FR-009 | SYS-NFR-007 | SUB-ARCH-READ §5.7 | PAC-NFR-007 |
| READ-SRS-FR-010 | SYS-NFR-013 | SUB-ARCH-READ §9 | PAC-NFR-013 |
| READ-SRS-IF-001 | SYS-FR-014 | SUB-ARCH-READ §7.1 | PAC-FR-014 |
| READ-SRS-IF-002 | SYS-FR-027 | SUB-ARCH-READ §7.1 | PAC-FR-027 |
| READ-SRS-IF-003 | SYS-FR-029, SYS-NFR-013 | SUB-ARCH-READ §7.1 | PAC-FR-029, PAC-NFR-013 |
| READ-SRS-IF-004 | SYS-FR-028 | SUB-ARCH-READ §5.3 | PAC-FR-028 |
| READ-SRS-NFR-001 | SYS-FR-027, SYS-FR-028 | SUB-ARCH-READ §9 | PAC-FR-027, PAC-FR-028 |

SUB-READ owns SYS-FR-014, SYS-FR-027, and SYS-FR-029. The supporting duties match SYS-REQ-CPM-001 §9.

# 12. Open Issues

None.
