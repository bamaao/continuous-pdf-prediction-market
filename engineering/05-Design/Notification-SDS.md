# Notification Software Design Specification

**Document ID:** SUB-SDS-NTF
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
| 1.0.0 | 2026-12-04 | Software Designer | Heartbeat file and inbox log from SUB-SRS-NTF and `crates/notify`. |
| 1.0.1 | 2026-12-04 | Software Designer | Added the NTF-CMP-003 component block. A-G5-006. |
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
| SUB-ARCH-NTF | Notification Architecture | 1.0.3 |
| SUB-SRS-NTF | Notification SRS | 1.0.1 |
| ICD-CPM-001 | Interface Control Document | 1.0.3 |
| DB-CPM-001 | Database Design Specification | 1.0.2 |
| API-CPM-001 | API Specification | 1.0.2 |

# 1. Introduction

## 1.1 Purpose

Define how Notification stores the heartbeat and the inbox record.

## 1.2 Scope

`crates/notify`. The keeper is the writer. The read model is the reader through IX-024 and `/v1/notify`. This context does not close a market and does not move USDC.

## 1.3 References

SUB-ARCH-NTF §5.1 is the glossary. IX-016 and IX-024.

# 2. Design Overview

## 2.1 Design Objectives

One current heartbeat. An append-only inbox of `{ ts, kind, market }`. A failed write is not a healthy heartbeat.

## 2.2 Design Principles

The heartbeat replaces. The inbox appends. Neither record contains a balance or a density. PostgreSQL is not the store.

## 2.3 Architecture Constraints

NTF-CMP-001 writes. NTF-CMP-002 appends. NTF-CMP-003 reads. Two hosts that do not share the directory are R-ARCH-002. The design does not add a second model on `/v1/notify`.

# 3. Software Structure

## 3.1 Package Structure

`crates/notify/src/lib.rs` is the whole context. The keeper in `crates/cli` calls it. The Market API reads it.

## 3.2 Module Structure

Domain types `Heartbeat` and `Event`. Application functions `write_heartbeat`, `read_heartbeat`, `append_event`, `last_events`. No chain types.

## 3.3 Component Structure

| ID | Module function |
|---|---|
| NTF-CMP-001 | `write_heartbeat`, `read_heartbeat` |
| NTF-CMP-002 | `append_event` |
| NTF-CMP-003 | `read_heartbeat`, `last_events` |

## 3.4 Dependency Structure

`serde` and the filesystem. No dependency on vault, market, or sqlx.

# 4. Detailed Component Design

## 4.1 Component Inventory

NTF-CMP-001, NTF-CMP-002, NTF-CMP-003.

## 4.2 Component Responsibilities

### NTF-CMP-001: Heartbeat

**Purpose:** Replace the current liveness record.

**Responsibilities:** Write the five fields atomically. A missing file reads as absent.

**Inputs:** `Heartbeat { slot, ts, last, market, ok }`.

**Outputs:** The file, or `Error::Io` / `Error::Json`.

**Dependencies:** The heartbeat path configured by the keeper.

**Public Interfaces:** `write_heartbeat`, `read_heartbeat`. IX-024.

**Internal Processing:** ALG-NTF-001.

**Data Access:** One JSON file.

**State Management:** Replacement, not append.

**Error Handling:** A failed write leaves the previous file or no file. The caller must not report that attempt as `ok: true`.

**Security Considerations:** The file is operational. It is not an authority to move USDC.

**Related SRS Requirements:** NTF-SRS-FR-001, NTF-SRS-FR-003, NTF-SRS-IF-001, NTF-SRS-NFR-001.

**Related Test Cases:** TC-NTF-FR-001, TC-NTF-FR-003, TC-NTF-IF-001, TC-NTF-NFR-001.

### NTF-CMP-002: Inbox

**Purpose:** Append one alert.

**Responsibilities:** Serialize exactly `ts`, `kind`, and `market`.

**Inputs:** `Event`.

**Outputs:** One JSON line on `events.jsonl`.

**Dependencies:** The notify directory.

**Public Interfaces:** `append_event`. IX-016.

**Internal Processing:** Create the directory, open append, write one line, flush.

**Data Access:** Append-only file.

**State Management:** No update in place.

**Error Handling:** A failed append does not change a fill and does not rewrite the heartbeat.

**Security Considerations:** The struct has no amount field. Serde will not add one.

**Related SRS Requirements:** NTF-SRS-FR-002, NTF-SRS-FR-004, NTF-SRS-IF-002.

**Related Test Cases:** TC-NTF-FR-002, TC-NTF-FR-004, TC-NTF-IF-002.

### NTF-CMP-003: Heartbeat and inbox read

**Purpose:** Return the current heartbeat and the trailing inbox lines.

**Responsibilities:** `read_heartbeat` and `last_events`. A read does not write. A missing heartbeat file is absence, not a healthy record.

**Inputs:** The notification directory.

**Outputs:** The five heartbeat fields, or absent. Inbox lines of `ts`, `kind`, and `market`.

**Dependencies:** The same directory the keeper writes.

**Public Interfaces:** IX-024 and `GET /v1/notify`.

**Internal Processing:** Read the files. Do not import an inbox line into the heartbeat.

**Data Access:** The heartbeat file and `events.jsonl`.

**State Management:** None. The read does not change either record.

**Error Handling:** A missing file is not stored as `ok: true`.

**Security Considerations:** The read returns no balance.

**Related SRS Requirements:** NTF-SRS-FR-003, NTF-SRS-NFR-001, NTF-SRS-IF-001.

**Related Test Cases:** TC-NTF-FR-003, TC-NTF-NFR-001, TC-NTF-IF-001.

## 4.3 Component Interfaces

IX-016 is the write from Trading or Resolution: kind and market id. IX-024 is the read of the heartbeat file by the read model. `/v1/notify` returns `last_events` and does not own a second schema. API-NTF-001.

## 4.4 Processing Logic

### ALG-NTF-001: Atomic heartbeat replace

**Purpose:** A reader must not observe a half-written JSON document when the replace succeeds.

**Inputs:** Path and `Heartbeat`.

**Outputs:** Replaced file, or an error.

**Preconditions:** The parent directory can be created.

**Algorithm:**

1. Create the parent directory if needed.
2. Serialize the five fields to `path` with extension `.json.tmp`.
3. Rename the temporary file onto the path. If rename fails, remove the destination and rename again.
4. On any error, return the error. Do not set `ok` inside this function. The caller sets `ok`.

**Complexity:** One file replace.

**Failure Conditions:** IO or JSON errors. Absence after a failed first write is not healthy.

**Security Considerations:** No secret in the record.

**Test Requirements:** TC-NTF-FR-001.

# 5. Domain and Business Logic Design

## 5.1 Domain Model

Heartbeat and InboxEvent. SUB-ARCH-NTF §5.2.

## 5.2 Aggregates

### AGG-NTF-001: Heartbeat

**Consistency Boundary:** The single current file.

**Ubiquitous Language Terms:** Heartbeat. The five fields are slot, time, last action, market, and ok.

**Entities:** The current record is the root.

**Value Objects:** Slot, timestamp, last action, market id, ok.

**Invariants:** Replacing the file does not append a balance. A failed write is not a healthy heartbeat.

**Domain Events:** HeartbeatWritten.

**Repository Contract:** `write_heartbeat` replaces. `read_heartbeat` returns `None` when the path does not exist.

**Related SRS Requirements:** NTF-SRS-FR-001, NTF-SRS-FR-003, NTF-SRS-NFR-001.

### AGG-NTF-002: InboxEvent

**Consistency Boundary:** One appended line.

**Ubiquitous Language Terms:** Inbox event. Kind. Market id.

**Entities:** One event.

**Value Objects:** Time, kind, market id.

**Invariants:** The serialized object has only `ts`, `kind`, and `market`. No USDC amount.

**Domain Events:** InboxEventAppended.

**Repository Contract:** `append_event` adds one line. `last_events` returns at most `limit` trailing lines.

**Related SRS Requirements:** NTF-SRS-FR-002, NTF-SRS-FR-004.

## 5.3 Entities and Value Objects

`Heartbeat` and `Event` as serialized above. Kind is a short name such as `close` or `commit`. It is not a settlement instruction.

## 5.4 Domain Services

The serializers refuse extra spend fields because the types do not have them. There is no pricing service.

## 5.5 Application Services

The keeper loop decides when to write. That loop is CMP-CLI, not this aggregate. This crate only stores the record the keeper passes.

## 5.6 Domain Events

HeartbeatWritten and InboxEventAppended. Neither is a chain event and neither is a fill.

## 5.7 Business Invariants

The log is not custody. A missing heartbeat does not unwind a fill.

## 5.8 State Machines

The heartbeat is present and ok, present and not ok, or absent. Absent is not healthy. An inbox line has no later transition.

## 5.9 Algorithms

ALG-NTF-001.

| Requirement | Design |
|---|---|
| NTF-SRS-FR-001 | Five-field `Heartbeat`. IX-024. |
| NTF-SRS-FR-002 | `Event` is `ts`, `kind`, `market`. IX-016. |
| NTF-SRS-FR-003 | A write error is not stored as `ok: true`. The keeper sets `ok: false` when the scan fails. |
| NTF-SRS-FR-004 | No amount field. No vault instruction. |
| NTF-SRS-IF-001 | `write_heartbeat` and `read_heartbeat`. |
| NTF-SRS-IF-002 | `append_event`. |
| NTF-SRS-NFR-001 | `read_heartbeat` returns `None` when the file is absent. The operations view must show that absence as not healthy. |

# 6. Data Design

## 6.1 Logical Data Model

One heartbeat document. An ordered inbox log.

## 6.2 Physical Data Model

JSON file and `events.jsonl`. DB-CPM-001 §3. Not a projection table.

## 6.3 Database Schema

None.

## 6.4 Indexes and Constraints

The inbox is ordered by append. `last_events` drops the prefix when the file is longer than the limit.

## 6.5 Data Access Strategy

The keeper and the Market API must share the directory. A read does not write.

# 7. API and Interface Design

## 7.1 Internal APIs

The four functions in §3.2.

## 7.2 External APIs

API-NTF-001 `GET /v1/notify` is a port. It returns the inbox lines. It does not define a second event shape.

## 7.3 Events

IX-016 schema is the `Event` struct. IX-024 schema is the `Heartbeat` struct.

## 7.4 Serialization

Pretty JSON for the heartbeat. One JSON object per line for the inbox.

# 8. Error Handling

`Error::Io` and `Error::Json`. Callers do not convert those into a fill. A heartbeat read of a missing file is `Ok(None)`, not an error.

# 9. Security Design

No authentication inside the crate. The directory permissions are the deployment control. SEC-CPM-001. The records cannot authorize a vault instruction.

# 10. Concurrency and Transaction Design

Replace-by-rename is the heartbeat transaction. Append plus flush is the inbox write. They are not one transaction with a chain instruction. A checkpoint that moves no USDC may still append `kind=commit`. That append is not the checkpoint.

# 11. Logging and Observability

The heartbeat is the liveness signal. The inbox is the alert feed. They stay different files.

# 12. Configuration Management

Heartbeat path and notify directory are process configuration of the keeper and of the Market API. Both must name the same directory for IX-024 to see the keeper's write.

# 13. Deployment Considerations

Local files. Not NATS and not Redis. SUB-ARCH-NTF §6.3.

# 14. Design Traceability

| Requirement | Design element | Test |
|---|---|---|
| NTF-SRS-FR-001 | AGG-NTF-001 | TC-NTF-FR-001 |
| NTF-SRS-FR-002 | AGG-NTF-002 | TC-NTF-FR-002 |
| NTF-SRS-FR-003 | §5.9 | TC-NTF-FR-003 |
| NTF-SRS-FR-004 | §5.7 | TC-NTF-FR-004 |
| NTF-SRS-IF-001 | IX-024 | TC-NTF-IF-001 |
| NTF-SRS-IF-002 | IX-016 | TC-NTF-IF-002 |
| NTF-SRS-NFR-001 | `read_heartbeat` None | TC-NTF-NFR-001 |

# 15. Open Issues

None. The shared-directory risk remains R-ARCH-002 and is not a new design choice.
