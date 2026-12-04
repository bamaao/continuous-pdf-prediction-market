# Notification Architecture Specification

**Document ID:** SUB-ARCH-NTF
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
| 1.0.0 | 2026-12-03 | Domain Architect | Heartbeat and inbox. No capital fields. |
| 1.0.1 | 2026-12-03 | Domain Architect | This context provides the heartbeat to the read model and does not consume projections. |
| 1.0.2 | 2026-12-03 | Domain Architect | Closed A-G2-010. The heartbeat read is IX-024. IX-016 remains the inbox write. |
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

# 1. Introduction

## 1.1 Purpose

Define the Notification bounded context.

## 1.2 Scope

The heartbeat and the inbox record. Not a broker, and not an operations withdraw path.

## 1.3 References

Supporting SYS-FR-029 and SYS-NFR-013. ADR-006. R-ARCH-002.

# 2. Subsystem Overview

## 2.1 Responsibilities

Record keeper heartbeat and append inbox events of timestamp, kind, and market.

## 2.2 Functional Capabilities

Write heartbeat, append event, read the feed through the Market API port.

## 2.3 Boundaries

Does not store balances, density, recovery rate, or listing text. Does not decide close time.

## 2.4 Dependencies

The local file. The keeper writes the heartbeat. IX-016 appends the inbox record. SUB-READ reads the heartbeat through IX-024. This context does not read projections.

# 3. Architecture Overview

## 3.1 Architecture Style

A small log. In-process writes. File persistence.

## 3.2 Architecture Principles

The payload is `{ts, kind, market}` for an inbox event. A heartbeat is a separate record with slot, time, last action, market, and ok. Neither record is a ledger.

## 3.3 Architecture Diagram

```mermaid
flowchart LR
    keeper["Keeper"] --> log["Notification log"]
    api["Market API writer"] --> log
    log --> read["Read model display"]
```

# 4. Internal Application Architecture

## 4.1 Component Inventory

| Component ID | Component | Responsibility | Dependencies |
|---|---|---|---|
| NTF-CMP-001 | Heartbeat writer | Replace the current heartbeat | File |
| NTF-CMP-002 | Inbox append | Append one event | File |
| NTF-CMP-003 | Feed read | Return records to the query port | File |

## 4.2 Component Responsibilities

NTF-CMP-003 is a read. The HTTP route `/v1/notify` is a port of the Market API and does not own a second model.

## 4.3 Component Relationships

Writers share one file with the reader. Two hosts that do not share the file are the risk R-ARCH-002.

## 4.4 Internal Communication

Function calls in `crates/notify`. No network protocol inside the context.

# 5. Business Logic Architecture

## 5.1 Ubiquitous Language

| Term | Definition |
|---|---|
| Heartbeat | The latest keeper liveness record: slot, time, last action, market, and whether it was ok. |
| Inbox event | One alert: time, kind, and market id. It does not carry a balance or a density. |
| Kind | A short name of a lifecycle signal, such as close or commit. It is not a settlement instruction. |

Product terms such as trading close keep the PRD definitions. This context stores that a signal happened. It does not define the close rule.

## 5.2 Domain Model

Heartbeat and InboxEvent. No other nouns.

## 5.3 Aggregates

| Aggregate | Consistency boundary | Invariants |
|---|---|---|
| Heartbeat | The single current heartbeat record | Replacing it does not append a balance. A failed write is not a healthy heartbeat. |
| InboxEvent | One appended record | Fields are only time, kind, and market. No USDC amount. |

## 5.4 Entities and Value Objects

Kind and market id are value objects. The event is the aggregate root of one append.

## 5.5 Domain Services

Validate that an event has the three fields and nothing that looks like a transfer. Write the heartbeat atomically via a temporary file replace, as the crate does, so a reader does not observe a half-written JSON document when the replace succeeds.

## 5.6 Domain Events

| Event | Meaning |
|---|---|
| HeartbeatWritten | Operators can see a new liveness record. |
| InboxEventAppended | The feed has one more alert. |

## 5.7 Business Invariants

The log is not custody. A missing heartbeat does not unwind a fill.

## 5.8 Workflows

The keeper finishes a close or a checkpoint and writes the heartbeat. The operations screen reads it through the read model. The person may read inbox events. Neither read moves USDC.

## 5.9 State Machines

The heartbeat is a single slot of current state: present and ok, present and not ok, or absent. Absent is not healthy. An inbox event has no later transition. It stays appended.

# 6. Data Architecture

## 6.1 Data Ownership

Heartbeat file and inbox log.

## 6.2 Data Entities

The two aggregates. No projection table is the owner. The read model may cache a view.

## 6.3 Persistence Strategy

JSON file through `crates/notify`. Not PostgreSQL, not NATS, not Redis.

## 6.4 Data Lifecycle

The heartbeat is replaced. Inbox records append. They are operational. They are not required to reconstruct a fill.

# 7. External Interfaces

## 7.1 Provided Interfaces

IX-016 is the in-process inbox write. The keeper writes the heartbeat file. IX-024 is the in-process read of that file by SUB-READ. This context does not read projections. HTTP exposure is `/v1/notify`, owned as a port by this model and served by the Market API process.

## 7.2 Consumed Interfaces

Calls from the keeper and from services that have a kind and a market id.

## 7.3 Events

HeartbeatWritten and InboxEventAppended. They are not chain events.

## 7.4 External Integrations

None. No external push vendor is selected.

### Anti-corruption

Inbound lifecycle signals on IX-016 are reduced to time, kind, and market. Density, balances, and the recovery rate are dropped at this boundary. Outbound IX-024 gives SUB-READ only slot, time, last action, market, and ok. That is the translation rule in SYS-ARCH-CPM-001 §4.6.

# 8. Security Architecture

Writers are in-process. The file should be readable by the operations query and writable by the keeper. It must not contain a key. The feed is not an authorization to close a market or to withdraw.

# 9. Reliability and Error Handling

A failed heartbeat write leaves the previous file or no file. The operations view must not report a fresh ok heartbeat in that case. Trading continues on its own rules.

## 9.1 Test Strategy

| Case | Later evidence |
|---|---|
| Heartbeat appears on the operations read | PAC-FR-029, PAC-NFR-013 |
| Event payload has no balance | Inspection of the record written by `crates/notify` |
| Missing file is not a healthy heartbeat | PAC-NFR-013 |
| Reading the feed moves no USDC | PAC-FR-029 |

# 10. Deployment Mapping

Library `crates/notify`, used by the keeper and by `market-api`. Phase 3 must place one shared file for any split of those processes. R-ARCH-002.

# 11. Architecture Decisions

ADR-006. A broker was not selected.

# 12. Requirements Allocation

No primary SYS-FR. Supporting SYS-FR-029 and SYS-NFR-013. This is an explicit allocation, not an unowned context. The product obligation is the operations view, owned by the read model, which cannot show a heartbeat this context does not store.

# 13. Open Issues

R-ARCH-002 is the placement risk for Phase 3. The payload and the owner are decided.
