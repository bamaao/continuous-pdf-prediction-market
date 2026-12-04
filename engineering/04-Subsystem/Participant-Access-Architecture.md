# Participant Access Architecture Specification

**Document ID:** SUB-ARCH-ACC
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
| 1.0.0 | 2026-12-03 | Domain Architect | Query-credential context. Trading session is out of this context. |
| 1.0.1 | 2026-12-03 | Domain Architect | Related-document pins follow the 1.0.1 correction set. No change to the query credential. |
| 1.0.2 | 2026-12-03 | Domain Architect | Related-document pins follow the 1.0.2 correction set. No change to the query credential. |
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
| SYS-REQ-CPM-001 | System Requirements Specification | 1.0.3 |
| ADR-CPM-001 | Architecture Decision Records | 1.0.3 |
| PRD-CPM-001 | Product Requirements Document | 1.0.2 |

# 1. Introduction

## 1.1 Purpose

Define the internal architecture of Participant Access.

## 1.2 Scope

The query credential only. This document does not specify the trading session.

## 1.3 References

SYS-FR-001, ADR-003, SYS-CTX-CPM-001 TB-001.

# 2. Subsystem Overview

## 2.1 Responsibilities

Bind a wallet public key to a query credential and end that credential when the local session ends.

## 2.2 Functional Capabilities

SIWS challenge, SIWS verification, query JWT, logout.

## 2.3 Boundaries

In: wallet signatures for sign-in. Out: trading session, USDC, listings, region lists.

## 2.4 Dependencies

EXT-001. No dependency on SUB-TRD. Downstream consumers may store the public key.

# 3. Architecture Overview

## 3.1 Architecture Style

A small credential module inside the web application. It is not a chain program.

## 3.2 Architecture Principles

The credential purpose is `query`. The credential carries no secret key. Disconnect does not revoke a trading session.

## 3.3 Architecture Diagram

```mermaid
flowchart LR
    wallet["Wallet"] --> siws["SIWS routes"]
    siws --> cred["Query credential"]
    cred --> browser["Browser session"]
```

# 4. Internal Application Architecture

## 4.1 Component Inventory

| Component ID | Component | Responsibility | Dependencies |
|---|---|---|---|
| ACC-CMP-001 | SIWS challenge route | Issue a statement to sign | Wallet public key |
| ACC-CMP-002 | SIWS verify route | Check the signature and issue the JWT | EXT-001 |
| ACC-CMP-003 | Logout route | End the local credential | Browser session |
| ACC-CMP-004 | SDK guard `jwtCannotSpend` | Refuse a credential that could be mistaken for a key | JWT claims |

## 4.2 Component Responsibilities

ACC-CMP-002 is the only issuer. ACC-CMP-004 is a client-side check that the claims contain no secret and that the purpose is query.

## 4.3 Component Relationships

The wallet signs between the challenge and the verify route. The Market API is not on this path.

## 4.4 Internal Communication

HTTP between the browser and the Next.js routes. No call into PostgreSQL.

# 5. Business Logic Architecture

## 5.1 Ubiquitous Language

This section is the glossary for BC-ACC. Terms adopted from PRD-CPM-001 §4.6 keep those definitions and are not redefined.

| Term | Definition |
|---|---|
| Query credential | The SIWS-backed JWT whose purpose is `query`. It identifies a wallet public key for browser queries. It cannot spend. |
| Disconnect | Ending the local query credential. It is not revocation of a trading session. |

Trading session is not a term of this context. It is defined in SUB-ARCH-TRD.

## 5.2 Domain Model

One aggregate, the query credential. No other entity.

## 5.3 Aggregates

| Aggregate | Consistency boundary | Invariants |
|---|---|---|
| QueryCredential | One credential for one browser sign-in | Purpose is `query`. No private key material. Ending it does not submit a chain revoke. |

## 5.4 Entities and Value Objects

QueryCredential is the aggregate root. Wallet public key and expiry are value objects. The SIWS statement is a value object.

## 5.5 Domain Services

Verify the wallet signature over the statement. Issue the credential. No pricing service.

## 5.6 Domain Events

| Event | Meaning |
|---|---|
| QueryCredentialIssued | A public key has a query credential. |
| QueryCredentialEnded | The local credential is gone. Chain state is unchanged. |

## 5.7 Business Invariants

INV-ACC-001: a query credential cannot spend. INV-ACC-002: disconnect is local.

## 5.8 Workflows

Connect, sign the statement, receive the credential, call query routes as that public key, disconnect.

## 5.9 State Machines

```mermaid
stateDiagram-v2
    [*] --> Absent
    Absent --> Valid: SIWS verified
    Valid --> Absent: disconnect or expiry
```

# 6. Data Architecture

## 6.1 Data Ownership

This context owns the query credential. It does not own chain accounts.

## 6.2 Data Entities

The credential claims: public key, purpose, expiry. No balance field.

## 6.3 Persistence Strategy

The web app holds the credential for the browser session. It is not a PostgreSQL aggregate.

## 6.4 Data Lifecycle

Created at verify. Discarded at logout, expiry, or when the wallet disconnects locally.

# 7. External Interfaces

## 7.1 Provided Interfaces

`/api/siws/challenge`, `/api/siws/verify`, `/api/siws/logout` on the web app.

## 7.2 Consumed Interfaces

Wallet signature prompts. SYS-IF-001.

## 7.3 Events

QueryCredentialIssued and QueryCredentialEnded stay in the client. They are not chain events.

## 7.4 External Integrations

EXT-001 only.

### Anti-corruption

None consumed. This context does not translate a foreign domain model. Downstream catalog stores the public key and drops the JWT. That translation is catalog's rule, recorded in SYS-ARCH-CPM-001 §4.6.

# 8. Security Architecture

Authentication is the wallet signature on the SIWS statement. Authorization is limited to identifying the public key. The JWT is not forwarded as a chain signature. Stolen JWT risk is in SYS-ARCH-CPM-001 §8.7.

# 9. Reliability and Error Handling

A failed signature yields no credential and no chain write. There is no retry inside this context beyond the person signing again.

## 9.1 Test Strategy

| Case | Evidence expected later |
|---|---|
| Signature rejected | No credential. PAC-FR-001. |
| Credential claims | Purpose is query and no secret is present. SDK test `jwtCannotSpend`. |
| Disconnect | Local session ends. A trading session, if any, is unchanged. PAC-FR-001 and PAC-FR-003. |

This phase does not execute those tests.

# 10. Deployment Mapping

Issued by APP-WEB. Not deployed inside `market-api`.

# 11. Architecture Decisions

ADR-003. This context does not share a kernel with Trading.

# 12. Requirements Allocation

| Requirement | Role |
|---|---|
| SYS-FR-001 | Owner |
| SYS-FR-004 | Supporting, by supplying the applicant public key |
| SYS-IF-001 | Supporting for the sign-in prompt |

# 13. Open Issues

None. The trading session is not an open issue of this context. It is owned elsewhere by decision.
