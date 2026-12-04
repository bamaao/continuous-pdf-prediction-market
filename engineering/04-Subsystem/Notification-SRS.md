# Notification Software Requirements Specification

**Document ID:** SUB-SRS-NTF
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
| 1.0.0 | 2026-12-03 | Requirements Engineer | Initial SRS for the Notification bounded context. No primary system function is owned here. The duties are the heartbeat and the inbox under SYS-FR-029, SYS-IF-007, and SYS-NFR-013. |
| 1.0.1 | 2026-12-03 | Requirements Engineer | Closed the Notification wording in B-G4-001. Keeper checkpoint names Trading's commit. This context still does not perform it. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Requirements Lead | Approved | 2026-12-04 |
| Technical Reviewer | Requirements Reviewer | Complete | 2026-12-04 |
| Approver | Requirements Lead | Approved | 2026-12-04 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| SUB-ARCH-NTF | Notification Architecture Specification | 1.0.3 |
| SYS-REQ-CPM-001 | System Requirements Specification | 1.0.3 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |
| PAC-CPM-001 | Product Acceptance Criteria | 1.0.2 |
| SYS-INT-CPM-001 | System Interaction Specification | 1.0.3 |
| G2-CPM-001 | Gate G2 — System Architecture Baseline Review | 1.8.0 |

The glossary is SUB-ARCH-NTF §5.1. This SRS does not publish another one. IX-024's five heartbeat facts are required behavior already stated in SYS-REQ-CPM-001 §4.3. This SRS does not add a field-level schema.

---

# 1. Introduction

## 1.1 Purpose

Specify the software behavior of Notification so that an operator can see keeper liveness and a person can see lifecycle alerts, without this context moving value or deciding settlement.

## 1.2 Scope

In scope: the heartbeat record and the inbox event.

Out of scope: closing a market, committing a delegated book, treating a settlement-chain checkpoint as a fill, withdrawing a vault, and displaying the operations screen. The keeper checkpoint is Trading's commit. The keeper is ACT-007 and is not this subsystem. Market Read Model displays the heartbeat. Consistency boundaries and the replace-or-append rule stay in SUB-ARCH-NTF.

## 1.3 Definitions

Authoritative glossary: SUB-ARCH-NTF §5.1.

| Term | Authoritative definition |
|---|---|
| Heartbeat | SUB-ARCH-NTF §5.1 |
| Inbox event | SUB-ARCH-NTF §5.1 |
| Kind | SUB-ARCH-NTF §5.1 |

Trading close keeps the product definition. This context records that a signal happened. It does not define the close rule.

## 1.4 References

Supporting SYS-FR-029. Supporting SYS-NFR-013. SYS-IF-007 for the keeper write path. IX-016 and IX-024 as named in SUB-ARCH-NTF §7. PAC-FR-029 and PAC-NFR-013.

# 2. Software Overview

## 2.1 Product Perspective

Notification is the record of liveness and alerts. It is not a ledger and not a settlement instruction.

## 2.2 Software Functions

Replace the current heartbeat. Append an inbox event. Refuse records that carry a balance, a density, or a recovery rate. Treat a missing or failed heartbeat as not healthy.

## 2.3 User Classes

The keeper (ACT-007) writes. The operator and the person read through Market Read Model. This context does not render the screen.

## 2.4 Operating Environment

Writers are in-process with the keeper and with services that already have a kind and a market id. Readers are the operations query. This SRS does not name a file format or a host path.

## 2.5 Constraints

No monthly availability percentage, maintenance window, or service-wide recovery-time objective (SYS-NFR-004). No accessibility conformance level (SYS-NFR-011). No commercial formula is restated (SYS-NFR-008). A missing heartbeat does not unwind a fill.

## 2.6 Assumptions

The keeper has already performed or failed its chain action before it asks for a heartbeat write. This context does not judge that action.

# 3. Functional Requirements

## 3.1 Functional Requirement Inventory

| ID | Name | Source | Priority |
|---|---|---|---|
| NTF-SRS-FR-001 | Heartbeat record | SYS-FR-029, SYS-NFR-013 | Must |
| NTF-SRS-FR-002 | Inbox event | SYS-FR-029, SYS-IF-007 | Must |
| NTF-SRS-FR-003 | Failed write is not healthy | SYS-NFR-013 | Must |
| NTF-SRS-FR-004 | No value movement | SYS-FR-029 | Must |

## 3.2 Detailed Functional Requirements

### NTF-SRS-FR-001: Heartbeat record

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-029, SYS-NFR-013
**Related Business Rule:** N/A — liveness is not a commercial rule.
**Verification Method:** Test

**Requirement Statement:**

Notification MUST record the latest keeper heartbeat as slot, time, last action, market, and whether it was ok. A new heartbeat MUST replace the current one. The heartbeat MUST NOT use the inbox shape.

**Description:**

The five facts are the record SYS-REQ-CPM-001 §4.3 already requires. Replacing the current record is the behavior. This requirement does not choose a serialization.

**Preconditions:**

The keeper requests a heartbeat write after an action.

**Input:**

Slot, time, last action, market, and ok.

**Processing Requirements:**

1. Accept a write only when all five facts are present.
2. Replace the current heartbeat with that record.
3. Do not append the heartbeat onto the inbox.

**Output:**

One current heartbeat.

**Postconditions:**

A reader observes the new record or the previous complete record, not a mixture of the two.

**Failure Conditions:**

A write that omits a fact is refused. A failed write does not become a healthy heartbeat.

**Acceptance Criteria:**

- [ ] AC-NTF-001: The stored heartbeat has slot, time, last action, market, and ok. PAC-FR-029.
- [ ] AC-NTF-002: The heartbeat is not stored as time, kind, and market. PAC-NFR-013.

**Related Interfaces:**

NTF-SRS-IF-001. IX-024.

**Related Components:**

SUB-ARCH-NTF §4.

### NTF-SRS-FR-002: Inbox event

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-029, SYS-IF-007
**Related Business Rule:** N/A — an alert is not a commercial rule.
**Verification Method:** Test

**Requirement Statement:**

Notification MUST append an inbox event as time, kind, and market id only. It MUST drop any balance, density, or recovery rate presented with the signal. Kind MUST NOT be a settlement instruction.

**Description:**

Keeper alert is a write through the keeper interface, not through the operations screen. The inbox is that alert record.

**Preconditions:**

A caller has a lifecycle signal with a kind and a market id.

**Input:**

Time, kind, and market id. Any extra value facts are not part of the record.

**Processing Requirements:**

1. Append one inbox event with those three facts.
2. Discard balance, density, and recovery-rate digits at the boundary.
3. Do not replace older inbox events.

**Output:**

One additional inbox event.

**Postconditions:**

The feed has one more alert. No USDC amount is stored.

**Failure Conditions:**

A signal with no kind or no market id is refused and appends nothing.

**Acceptance Criteria:**

- [ ] AC-NTF-003: An accepted alert is time, kind, and market id. PAC-FR-029.
- [ ] AC-NTF-004: A recovery rate or a balance submitted with the signal is not readable from the inbox. PAC-NFR-009.

**Related Interfaces:**

NTF-SRS-IF-002. IX-016.

**Related Components:**

SUB-ARCH-NTF §4.

### NTF-SRS-FR-003: Failed write is not healthy

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-NFR-013
**Related Business Rule:** N/A.
**Verification Method:** Test

**Requirement Statement:**

A failed heartbeat write MUST leave the previous heartbeat or no heartbeat. Notification MUST NOT report a fresh ok heartbeat for a write that failed. An absent heartbeat MUST NOT be treated as healthy by this context.

**Description:**

Market Read Model displays the result. This context must not manufacture a healthy record to hide a failed write.

**Preconditions:**

A heartbeat write was attempted.

**Input:**

The outcome of the write.

**Processing Requirements:**

1. On failure, keep the previous complete record if one existed.
2. If none existed, leave the heartbeat absent.
3. Do not synthesize ok.

**Output:**

The previous record, or absence.

**Postconditions:**

Absence remains distinguishable from ok.

**Failure Conditions:**

Reporting ok after a failed write is the defect.

**Acceptance Criteria:**

- [ ] AC-NTF-005: After a failed write, a reader does not observe a new ok heartbeat. PAC-NFR-013.

**Related Interfaces:**

NTF-SRS-IF-001.

**Related Components:**

SUB-ARCH-NTF §9.

### NTF-SRS-FR-004: No value movement

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-029
**Related Business Rule:** N/A.
**Verification Method:** Test

**Requirement Statement:**

Reading or writing a heartbeat or an inbox event MUST NOT withdraw a vault, close a market, or change a fill.

**Description:**

The operations screen's refusal to withdraw is owned by Custody and by Market Read Model. This context contributes by having no such action.

**Preconditions:**

A heartbeat or inbox record exists.

**Input:**

A read or a write of those records.

**Processing Requirements:**

1. Update only the heartbeat or the inbox.
2. Do not submit a value movement.

**Output:**

The record change, or a read of it.

**Postconditions:**

No USDC moves because of this context.

**Failure Conditions:**

A request to withdraw or to close, presented to this context, is not an operation of this context and MUST be refused.

**Acceptance Criteria:**

- [ ] AC-NTF-006: Heartbeat and inbox operations move no USDC. PAC-FR-029.

**Related Interfaces:**

NTF-SRS-IF-001, NTF-SRS-IF-002.

**Related Components:**

SUB-ARCH-NTF §8.

## 3.3 Business Workflows

The keeper finishes or fails a trading close, a keeper checkpoint on Trading, or an alert, then writes the heartbeat. The keeper checkpoint is the commit of a delegated book. It is not an inbox event and it is not a fill. A lifecycle signal may also append an inbox event. Neither write is BP-001 through BP-005. Those processes remain in their owning contexts.

## 3.4 State Management

The heartbeat is present and ok, present and not ok, or absent. Absent is not healthy. An inbox event has no later transition.

## 3.5 Exception Handling

See §8. Trading continues on Trading's rules when the heartbeat is absent.

# 4. External Interface Requirements

## 4.1 User Interfaces

This context has no screen. The operations screen is Market Read Model under SYS-FR-029.

## 4.2 Software Interfaces

### NTF-SRS-IF-001: Heartbeat write and read

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-029, SYS-IF-007
**Verification Method:** Test

**Requirement Statement:**

The keeper MUST be able to write the heartbeat, and Market Read Model MUST be able to read the five facts in IX-024. The operations screen MUST NOT be the writer.

**Input:** The five heartbeat facts from the keeper.

**Output:** The current heartbeat for the read model.

**Failure Conditions:** A failed write follows NTF-SRS-FR-003.

**Acceptance Criteria:**

- [ ] AC-NTF-001.
- [ ] AC-NTF-007: The operations screen does not write the heartbeat. PAC-FR-029.

### NTF-SRS-IF-002: Inbox append

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-IF-007
**Verification Method:** Test

**Requirement Statement:**

A caller that already has a kind and a market id MUST be able to append one inbox event. The append MUST NOT accept a settlement instruction.

**Input:** Time, kind, market id.

**Output:** The appended event.

**Failure Conditions:** NTF-SRS-FR-002.

**Acceptance Criteria:**

- [ ] AC-NTF-003.

## 4.3 Communication Interfaces

IX-024 is an internal read of the heartbeat by Market Read Model. This SRS does not add a message broker. SYS-REQ-CPM-001 states that no product requirement selects one.

## 4.4 Protocol Requirements

The heartbeat facts and the inbox facts stay distinct on every read.

# 5. Data Requirements

## 5.1 Input Data

Heartbeat: slot, time, last action, market, ok. Inbox: time, kind, market id.

## 5.2 Output Data

The current heartbeat. The appended inbox events.

## 5.3 Data Validation

Heartbeat writes missing one of the five facts are refused. Inbox writes missing kind or market id are refused. Value facts are not valid inbox fields.

## 5.4 Data Integrity

A successful replace does not leave a mixture of the old and new heartbeat. Inbox append does not rewrite older events.

## 5.5 Data Retention

Heartbeat history beyond the current record is not required. Inbox events remain appended for the feed. Neither record is required to reconstruct a fill.

# 6. Non-Functional Requirements

## 6.1 Performance

No latency budget is allocated. The 10 millisecond fill target remains SYS-NFR-001 on Trading.

## 6.2 Availability

N/A — §2.5 and SYS-NFR-004.

## 6.3 Reliability

### NTF-SRS-NFR-001: Absence is visible

**Category:** Reliability
**Priority:** Must
**Source:** SYS-NFR-013
**Verification Method:** Test

**Requirement Statement:**

When the heartbeat is absent, Notification MUST present absence, not a healthy record.

**Measurement Method:**

Read the heartbeat after no successful write, and after a failed write.

**Workload Conditions:**

One keeper write path and one reader.

**Acceptance Threshold:**

The read is absence, or the previous complete record. It is not a new ok. PAC-NFR-013.

**Verification Environment:**

The product acceptance environment for PAC-NFR-013.

## 6.4 Security

Writers are the keeper and in-process callers. The record must not contain a key. The feed is not authorization to close or to withdraw. NTF-SRS-FR-004.

## 6.5 Privacy

Heartbeat and inbox identify a market and an action. They do not add a private account. SYS-NFR-010 remains Trading's rule for fills.

## 6.6 Scalability

N/A — no capacity target is allocated.

## 6.7 Maintainability

A new kind may be appended only if it remains a short lifecycle name and still carries no balance. Adding a balance field is a requirements change, not a compatible extension.

## 6.8 Observability

The heartbeat is the observability record this context owns. It does not include a vault withdraw. SYS-NFR-013.

# 7. Business Rules

None owned. This SRS does not restate a recovery rate, a surplus split, a fee rule, or an adjustment cap.

# 8. Error and Exception Requirements

| Condition | Required behavior | Requirement |
|---|---|---|
| Heartbeat missing a fact | Refuse the write | NTF-SRS-FR-001 |
| Heartbeat write fails | Previous record or absence; not a new ok | NTF-SRS-FR-003 |
| Inbox missing kind or market | Append nothing | NTF-SRS-FR-002 |
| Value facts on an alert | Drop them | NTF-SRS-FR-002 |
| Withdraw or close requested here | Refuse | NTF-SRS-FR-004 |

# 9. Operational Requirements

The keeper writes. Operators read through Market Read Model. No separate operator console is required in this context.

# 10. Acceptance Criteria

PAC-FR-029 and PAC-NFR-013, limited to the heartbeat and inbox duties. Display of the operations screen is accepted under SUB-SRS-READ.

# 11. Requirement Traceability

| SRS ID | System source | Architecture | Acceptance |
|---|---|---|---|
| NTF-SRS-FR-001 | SYS-FR-029, SYS-NFR-013 | SUB-ARCH-NTF §5.1, §5.3 | PAC-FR-029, PAC-NFR-013 |
| NTF-SRS-FR-002 | SYS-FR-029, SYS-IF-007 | SUB-ARCH-NTF §5.1, §7.4 | PAC-FR-029 |
| NTF-SRS-FR-003 | SYS-NFR-013 | SUB-ARCH-NTF §9 | PAC-NFR-013 |
| NTF-SRS-FR-004 | SYS-FR-029 | SUB-ARCH-NTF §8 | PAC-FR-029 |
| NTF-SRS-IF-001 | SYS-IF-007, IX-024 | SUB-ARCH-NTF §7.1 | PAC-FR-029 |
| NTF-SRS-IF-002 | SYS-IF-007, IX-016 | SUB-ARCH-NTF §7.1 | PAC-FR-029 |
| NTF-SRS-NFR-001 | SYS-NFR-013 | SUB-ARCH-NTF §9 | PAC-NFR-013 |

This context owns no primary SYS-FR. The supporting column of SYS-REQ-CPM-001 §9 for SUB-NTF is covered above.

# 12. Open Issues

None.
