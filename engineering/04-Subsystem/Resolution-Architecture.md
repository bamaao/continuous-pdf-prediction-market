# Resolution Architecture Specification

**Document ID:** SUB-ARCH-RES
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
| 1.0.0 | 2026-12-03 | Domain Architect | Outcome, challenge, vote, and the single recovery rate. |
| 1.0.1 | 2026-12-03 | Domain Architect | Domain and report window consumed from Trading are IX-023. |
| 1.0.2 | 2026-12-03 | Domain Architect | Related-document pins follow the 1.0.2 correction set. The case boundary is unchanged. |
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
| BR-CPM-001 | Business Rules Specification | 1.0.2 |
| ADR-CPM-001 | Architecture Decision Records | 1.0.3 |

# 1. Introduction

## 1.1 Purpose

Define the Resolution bounded context.

## 1.2 Scope

Who may write the realized outcome, how a dispute waits, and when one recovery rate or a refund path is published. Value movement is custody.

## 1.3 References

SYS-FR-016 through SYS-FR-020, SYS-NFR-009. BR-007, BR-008, BR-009, BR-013, BR-014, BR-015. A-003. C-003.

# 2. Subsystem Overview

## 2.1 Responsibilities

Accept a committee submission inside the report window, run challenge and vote, wait for the platform when neither threshold is met, let only the platform write or void after the deadline, and publish one rate before any winner payout.

## 2.2 Functional Capabilities

Open the case, submit, challenge, vote, finalize, void, platform submit, platform void.

## 2.3 Boundaries

No oracle. No density. No automatic failed resolution. No USDC transfer inside this aggregate except by instructing custody.

## 2.4 Dependencies

Trading for the window and the outcome domain. Custody for bonds and for applying the published decision. BR-008 for the rate.

# 3. Architecture Overview

## 3.1 Architecture Style

One on-chain resolution case per prediction market.

## 3.2 Architecture Principles

One writer class for the outcome: committee inside the window, platform after the deadline. One rate for every winner. Waiting is not failure.

## 3.3 Architecture Diagram

```mermaid
flowchart LR
    com["Committee"] --> case["ResolutionCase"]
    plat["Platform"] --> case
    case --> rate["Published rate or void"]
    rate --> cus["Custody"]
```

# 4. Internal Application Architecture

## 4.1 Component Inventory

| Component ID | Component | Responsibility | Dependencies |
|---|---|---|---|
| RES-CMP-001 | Resolution program | The case aggregate | Committee membership, platform key |
| RES-CMP-002 | Evidence reference | Point at the submitted evidence | Object bytes may be stored off chain. The reference is part of the case |
| RES-CMP-003 | Rate publication | Write liability, payable capital, and one rate | BR-008. Not restated |

## 4.2 Component Responsibilities

RES-CMP-003 runs only for a final outcome that is not void and not an explicit failure. It runs before claims.

## 4.3 Component Relationships

Finalize or platform write produces the publication. Custody consumes it in a later or composed instruction and does not replace it.

## 4.4 Internal Communication

Instructions on the settlement chain. Evidence bytes may be uploaded through the Market API as a blob. The blob is not the outcome.

# 5. Business Logic Architecture

## 5.1 Ubiquitous Language

Adopted from PRD-CPM-001 §4.6: report window, realized outcome, hit, recovery rate, cost paid.

| Term | Definition |
|---|---|
| Resolution case | The aggregate for one prediction market's outcome, dispute, and published settlement decision. |
| Waiting | A vote reached neither threshold. The case waits for the platform. It is not an explicit failure. |
| Explicit failure | A result the product records as failed resolution. It refunds cost paid. A missed vote is not this result. |
| Void | The platform or the void path ends the market without the recovery rate. Bond is not slashed when the platform voids for a missed report under BR-015. |
| Platform timeout | After the deadline, only the platform writes the outcome, slashing the bond, or voids, not slashing it. |

Bond slash details are BR-015. This glossary names the path and does not copy the rule text.

## 5.2 Domain Model

One ResolutionCase aggregate.

## 5.3 Aggregates

| Aggregate | Consistency boundary | Invariants |
|---|---|---|
| ResolutionCase | Outcome, challenge, votes, and the published decision of one market | No oracle write. Submission only in the window and only by a committee member. A missed threshold waits. One rate for all winners, written before payout, or a void or explicit failure that does not use the rate. Comments and country headers do not change the case. |

## 5.4 Entities and Value Objects

Vote is an entity. Realized outcome, evidence hash, and the published rate are value objects. The rate is absent until publication.

## 5.5 Domain Services

Decide whether a signer may submit, challenge, or vote. Decide platform authority. Compute the rate by BR-008 at publication time and store that one number.

## 5.6 Domain Events

| Event | Meaning |
|---|---|
| OutcomeSubmitted | A committee value is on the case. |
| Challenged / Voted | The dispute moved. |
| WaitingForPlatform | Neither threshold. Not a failure. |
| RatePublished | Claims may start. |
| Voided / ExplicitlyFailed | Refund path. Rate unused. |

## 5.7 Business Invariants

BR-007, BR-008, BR-009, BR-013, BR-014, BR-015. A-003.

## 5.8 Workflows

BP-004. Notification may record a kind and a market id when the case changes. The kind carries no rate digits required for settlement. Settlement reads the case.

## 5.9 State Machines

```mermaid
stateDiagram-v2
    [*] --> None
    None --> Submitted: committee submit
    Submitted --> Challenged
    Challenged --> Voted
    Voted --> RatePublished: threshold met
    Voted --> WaitingForPlatform: neither threshold
    WaitingForPlatform --> RatePublished: platform writes
    WaitingForPlatform --> Void: platform voids
    None --> Void: platform void after deadline
    Voted --> ExplicitFailure: explicit failed result
    RatePublished --> [*]
    Void --> [*]
    ExplicitFailure --> [*]
```

Explicit failure, when recorded, is a terminal state like void for the refund rule. It is reached only by an explicit result, not by the waiting transition.

# 6. Data Architecture

## 6.1 Data Ownership

The resolution case, including the stored rate, and the evidence attachment bytes. A Market API route may hold the bytes. That route is a port of this context, not a catalog or read-model aggregate.

## 6.2 Data Entities

Resolution program account. Evidence bytes, if stored by the Market API, are an attachment. The hash on the case is the reference this aggregate owns.

## 6.3 Persistence Strategy

Settlement-chain account. Not delegated to the fast path.

## 6.4 Data Lifecycle

The case remains after publication so claims can read the same rate. It is not rebuilt from PostgreSQL.

# 7. External Interfaces

## 7.1 Provided Interfaces

`open`, `submit_result`, `challenge`, `vote`, `finalize`, `void_resolution`, `admin_submit_result`, `admin_void_resolution`. IX-011 and IX-012.

## 7.2 Consumed Interfaces

IX-023 reads market id, outcome domain, and report window from the trading market account. Custody for bonds and for IX-013.

## 7.3 Events

Case account changes for the read model. A notification kind for the inbox. Neither event is a second rate.

## 7.4 External Integrations

EXT-002. No oracle system.

### Anti-corruption

IX-023 inbound from Trading is market id, outcome domain, and report window, read from the trading market account. Density is not copied. Outbound to Custody is the published decision. Custody's translation is conformist, defined on the custody side.

# 8. Security Architecture

Committee membership gates submit, challenge, and vote. Platform timeout checks the platform authority. A trading session cannot report. SYS-NFR-005. External facts cannot write the case. SYS-NFR-009.

# 9. Reliability and Error Handling

An unauthorized signer changes nothing. A claim that arrives before publication fails in custody. A second publication does not create a second rate for a subset of winners.

## 9.1 Test Strategy

| Case | Later evidence |
|---|---|
| Committee submit, oracle has no path | PAC-FR-016 |
| Missed threshold waits; platform write slashes; platform void does not | PAC-FR-017 |
| No payout before the rate | PAC-FR-018 |
| Two winners, one rate | PAC-FR-019 |
| Void refunds cost paid | PAC-FR-020 |
| Comment or region does not change the rate | PAC-NFR-009 |

# 10. Deployment Mapping

`programs/resolution` on the settlement chain. Evidence HTTP is a catalog or read-path attachment and is not this aggregate's store of the outcome.

# 11. Architecture Decisions

ADR-004. The rate has one statement, in BR-008.

# 12. Requirements Allocation

Owner of SYS-FR-016, SYS-FR-017, SYS-FR-018, SYS-FR-019, SYS-FR-020, and SYS-NFR-009. Supporting SYS-FR-013 and SYS-FR-022. Participant in SYS-NFR-002.

# 13. Open Issues

None. Waiting versus explicit failure is decided by A-003 and is not open.
