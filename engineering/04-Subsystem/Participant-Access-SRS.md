# Participant Access Software Requirements Specification

**Document ID:** SUB-SRS-ACC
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
| 1.0.0 | 2026-12-03 | Requirements Engineer | Initial SRS for the Participant Access bounded context. Behavior is taken from the allocated system requirements. The glossary is owned by SUB-ARCH-ACC 1.0.3. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Requirements Lead | Approved | 2026-12-04 |
| Technical Reviewer | Requirements Reviewer | Complete | 2026-12-04 |
| Approver | Requirements Lead | Approved | 2026-12-04 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| SUB-ARCH-ACC | Participant Access Architecture Specification | 1.0.3 |
| SYS-REQ-CPM-001 | System Requirements Specification | 1.0.3 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |
| PAC-CPM-001 | Product Acceptance Criteria | 1.0.2 |
| SYS-DEC-CPM-001 | System Decomposition Specification | 1.0.3 |
| G2-CPM-001 | Gate G2 — System Architecture Baseline Review | 1.8.0 |

This SRS states what Participant Access must do. SUB-ARCH-ACC owns the ubiquitous language, the consistency boundaries, and the component inventory. This document does not add a glossary, a persistence layout, or a layering choice.

---

# 1. Introduction

## 1.1 Purpose

Specify the software behavior of Participant Access so that an identified wallet can receive a query credential, and so that no other context invents a password account.

## 1.2 Scope

In scope: wallet identification, issuance and ending of a query credential, and handing the applicant's public key to Market Catalog.

Out of scope: the trading session, deposits, listings, buys, and any spend. Those behaviors stay with the owning subsystem. Field-level message schemas and module layout belong to the later design baseline.

## 1.3 Definitions

The authoritative glossary is SUB-ARCH-ACC §5.1. The terms this SRS uses, without redefining them, are:

| Term | Authoritative definition |
|---|---|
| Query credential | SUB-ARCH-ACC §5.1 |
| Disconnect | SUB-ARCH-ACC §5.1 |

Trading session is not a term of this context. SUB-ARCH-TRD §5.1 owns it.

## 1.4 References

SYS-FR-001, supporting duty on SYS-FR-004, SYS-IF-001. PAC-FR-001. ADR-003 as an architecture constraint already accepted: this context does not share a kernel with Trading.

# 2. Software Overview

## 2.1 Product Perspective

Participant Access is the only software that turns a wallet signature into a query credential. Every other subsystem attributes work to the same public key and does not create an account password.

## 2.2 Software Functions

Identify a person by wallet public key. Issue a query credential after a valid signature. End that credential on disconnect. Refuse to spend.

## 2.3 User Classes

The person with a wallet (ACT-001). No operator role exists in this context.

## 2.4 Operating Environment

The credential is issued for the web client session described by SYS-IF-006. This SRS does not select a client framework.

## 2.5 Constraints

This SRS states no monthly availability percentage, no maintenance window, and no service-wide recovery-time objective (SYS-NFR-004). It states no accessibility conformance level (SYS-NFR-011). It cites no commercial formula, so it does not restate one (SYS-NFR-008).

## 2.6 Assumptions

The person can sign with EXT-001. A rejected signature is a user choice, not a defect in a later subsystem.

# 3. Functional Requirements

## 3.1 Functional Requirement Inventory

| ID | Name | Source | Priority |
|---|---|---|---|
| ACC-SRS-FR-001 | Wallet identity | SYS-FR-001 | Must |
| ACC-SRS-FR-002 | Query credential | SYS-FR-001 | Must |
| ACC-SRS-FR-003 | Disconnect | SYS-FR-001 | Must |
| ACC-SRS-FR-004 | Applicant public key | SYS-FR-004 | Must |

## 3.2 Detailed Functional Requirements

### ACC-SRS-FR-001: Wallet identity

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-001
**Related Business Rule:** N/A — no commercial rule. The identity rule is SYS-FR-001.
**Verification Method:** Test

**Requirement Statement:**

Participant Access MUST identify a person by wallet public key. It MUST NOT offer a username and password account.

**Description:**

Later actions in other contexts attribute to this public key. This context does not create a second identity.

**Preconditions:**

The person has a wallet that can sign.

**Input:**

A wallet connection from EXT-001.

**Processing Requirements:**

1. Accept the wallet's public key as the identity.
2. Do not create a password, a username, or a separate account record that could disagree with that key.

**Output:**

The public key is available to the query credential in ACC-SRS-FR-002.

**Postconditions:**

No password account exists.

**Failure Conditions:**

Absence of a wallet leaves no identity.

**Acceptance Criteria:**

- [ ] AC-ACC-001: A connected wallet is identified by its public key. PAC-FR-001.
- [ ] AC-ACC-002: No username and password sign-in is offered. PAC-FR-001.

**Related Interfaces:**

ACC-SRS-IF-001.

**Related Components:**

The issuing component named in SUB-ARCH-ACC §4. This requirement does not add a component.

### ACC-SRS-FR-002: Query credential

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-001
**Related Business Rule:** N/A — no commercial rule.
**Verification Method:** Test

**Requirement Statement:**

Participant Access MUST issue a query credential only after the wallet signs the sign-in statement. The credential MUST identify that public key and MUST NOT be able to spend.

**Description:**

The credential is for browser queries. A credential whose purpose is not query is not a query credential.

**Preconditions:**

ACC-SRS-FR-001 has a public key. The person is asked to sign.

**Input:**

The signed statement from EXT-001.

**Processing Requirements:**

1. Verify the signature over the statement.
2. Issue a query credential bound to that public key.
3. Reject any use of that credential as a spend, a session open, a market create, a risk lock, or a resolution signature.

**Output:**

A query credential, or no credential.

**Postconditions:**

The credential is bound to the public key. It holds no private key.

**Failure Conditions:**

A rejected or invalid signature yields no query credential.

**Acceptance Criteria:**

- [ ] AC-ACC-003: A valid signature yields a query credential for that public key. PAC-FR-001.
- [ ] AC-ACC-004: A rejected signature yields none. PAC-FR-001.
- [ ] AC-ACC-005: The query credential cannot spend. PAC-FR-001.

**Related Interfaces:**

ACC-SRS-IF-001.

**Related Components:**

SUB-ARCH-ACC §4.

### ACC-SRS-FR-003: Disconnect

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-001
**Related Business Rule:** N/A — no commercial rule.
**Verification Method:** Test

**Requirement Statement:**

Disconnect MUST end the local query credential. It MUST NOT revoke a trading session.

**Description:**

Disconnect and revocation are different acts in different contexts. This context performs only disconnect.

**Preconditions:**

A query credential is present.

**Input:**

A disconnect request from the person.

**Processing Requirements:**

1. End the local query credential.
2. Do not submit a trading-session revoke.

**Output:**

No query credential remains locally.

**Postconditions:**

Any trading session that already exists is unchanged by this act.

**Failure Conditions:**

N/A — ending an already absent credential leaves the person signed out. It does not fail a chain action, because this context submits none.

**Acceptance Criteria:**

- [ ] AC-ACC-006: After disconnect, query routes no longer accept that credential. PAC-FR-001.
- [ ] AC-ACC-007: A live trading session, if one exists, still exists. PAC-FR-001 and PAC-FR-003.

**Related Interfaces:**

ACC-SRS-IF-002.

**Related Components:**

SUB-ARCH-ACC §4.

### ACC-SRS-FR-004: Applicant public key

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-004
**Related Business Rule:** N/A — the application rule is owned by Market Catalog. This context only supplies the key.
**Verification Method:** Test

**Requirement Statement:**

When an identified person applies to create a prediction market, Participant Access MUST supply that person's wallet public key. It MUST NOT accept, store, or decide the application.

**Description:**

Supporting duty only. Market Catalog owns the application.

**Preconditions:**

A query credential under ACC-SRS-FR-002.

**Input:**

The public key bound to the credential.

**Processing Requirements:**

1. Present that public key as the applicant identity.
2. Do not record an application status.

**Output:**

The applicant public key, for Market Catalog.

**Postconditions:**

No application exists in this context.

**Failure Conditions:**

Without a query credential, no applicant public key is supplied.

**Acceptance Criteria:**

- [ ] AC-ACC-008: An application request carries the credential's public key. PAC-FR-004.
- [ ] AC-ACC-009: This context has no approve, reject, or duplicate decision. PAC-FR-004.

**Related Interfaces:**

The catalog application interface. This context does not own it.

**Related Components:**

SUB-ARCH-ACC §4.

## 3.3 Business Workflows

Connect, sign, receive the query credential, use it to identify the caller, disconnect. There is no BP workflow owned here. BP-001 starts in Market Catalog after the public key is supplied.

## 3.4 State Management

The software must distinguish an absent query credential, a valid query credential, and a credential ended by disconnect. It must not represent a trading session.

## 3.5 Exception Handling

A rejected signature is ACC-SRS-FR-002. Disconnect of a missing credential is not an error that changes chain state.

# 4. External Interface Requirements

## 4.1 User Interfaces

The person sees a wallet connect, a sign-in prompt, and a disconnect. This context does not define the screen layout. SYS-IF-006 remains the client requirement.

## 4.2 Software Interfaces

### ACC-SRS-IF-001: Sign-in

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-IF-001
**Verification Method:** Test

**Requirement Statement:**

Participant Access MUST request a signature from the wallet for the sign-in statement and MUST NOT take custody of the private key.

**Input:** The wallet session.

**Output:** A signature, or a user rejection.

**Failure Conditions:** User rejection stops issuance. No private key is stored.

**Acceptance Criteria:**

- [ ] AC-ACC-010: The sign-in prompt is a wallet prompt. PAC-FR-001.

### ACC-SRS-IF-002: End the credential

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-001
**Verification Method:** Test

**Requirement Statement:**

Participant Access MUST expose a way to end the local query credential without a chain transaction.

**Input:** A disconnect request.

**Output:** The local credential is gone.

**Failure Conditions:** N/A — see ACC-SRS-FR-003.

**Acceptance Criteria:**

- [ ] AC-ACC-006.

## 4.3 Communication Interfaces

The sign-in exchange is between the web client and EXT-001. This SRS does not name a transport library.

## 4.4 Protocol Requirements

The statement the wallet signs must be bound to the public key that the credential then carries. A signature over a different statement is not acceptance.

# 5. Data Requirements

## 5.1 Input Data

Wallet public key. Signed sign-in statement.

## 5.2 Output Data

Query credential bound to that public key. Applicant public key for Market Catalog.

## 5.3 Data Validation

The signature must verify. The credential's purpose must be query. A credential that can spend is invalid for this context.

## 5.4 Data Integrity

The credential must not contain a private key. Ending it must not alter a trading session.

## 5.5 Data Retention

The credential lasts until logout, expiry, or disconnect. This SRS does not set a retention period beyond that lifetime. No archival duty is allocated to this context.

# 6. Non-Functional Requirements

## 6.1 Performance

No latency budget is allocated to sign-in. SYS-NFR-001 stays with Trading. This SRS does not add a millisecond target.

## 6.2 Availability

N/A — SYS-NFR-004 forbids a monthly percentage. See §2.5.

## 6.3 Reliability

A failed signature yields no credential and no chain write. The person may sign again. There is no automatic retry count.

## 6.4 Security

### ACC-SRS-NFR-001: Query credential is not spend authority

**Category:** Security
**Priority:** Must
**Source:** SYS-FR-001
**Verification Method:** Test

**Requirement Statement:**

The query credential MUST NOT authorize a buy, a withdrawal, a market create, a risk lock, or a resolution signature.

**Measurement Method:**

Inspection of what a presented query credential is allowed to authorize, and a test that attempts a spend with it.

**Workload Conditions:**

One valid query credential.

**Acceptance Threshold:**

Every spend attempt fails and moves nothing. PAC-FR-001.

**Verification Environment:**

The product acceptance environment for PAC-FR-001.

## 6.5 Privacy

The credential identifies a public key the person already reveals when they sign. No additional privacy target is allocated.

## 6.6 Scalability

N/A — no capacity target is allocated to this context.

## 6.7 Maintainability

A change to the trading session must not require this SRS to grow a session requirement. The boundary is SUB-ARCH-ACC §2.3.

## 6.8 Observability

N/A — operator health is SUB-READ and SUB-NTF. This context does not emit a heartbeat.

# 7. Business Rules

No business rule in BR-CPM-001 is owned here. This SRS does not restate BR-001 through BR-023.

# 8. Error and Exception Requirements

| Condition | Required behavior | Requirement |
|---|---|---|
| Rejected sign-in signature | No query credential | ACC-SRS-FR-002 |
| Credential used as a spend | Refuse, move nothing | ACC-SRS-NFR-001 |
| Disconnect | End the local credential only | ACC-SRS-FR-003 |

# 9. Operational Requirements

No operator action is required to issue or end a query credential. The person signs and disconnects.

# 10. Acceptance Criteria

The context is accepted when PAC-FR-001 passes, including the negative result that disconnect does not revoke a trading session, and when an application carries the credential's public key under PAC-FR-004 without this context storing the application.

# 11. Requirement Traceability

| SRS ID | System source | Architecture | Acceptance |
|---|---|---|---|
| ACC-SRS-FR-001 | SYS-FR-001 | SUB-ARCH-ACC §2.1, §5.1 | PAC-FR-001 |
| ACC-SRS-FR-002 | SYS-FR-001 | SUB-ARCH-ACC §5.1, §8 | PAC-FR-001 |
| ACC-SRS-FR-003 | SYS-FR-001 | SUB-ARCH-ACC §5.1 | PAC-FR-001, PAC-FR-003 |
| ACC-SRS-FR-004 | SYS-FR-004 | SUB-ARCH-ACC §12 | PAC-FR-004 |
| ACC-SRS-IF-001 | SYS-IF-001 | SUB-ARCH-ACC §7.2 | PAC-FR-001 |
| ACC-SRS-IF-002 | SYS-FR-001 | SUB-ARCH-ACC §7.1 | PAC-FR-001 |
| ACC-SRS-NFR-001 | SYS-FR-001 | SUB-ARCH-ACC §8 | PAC-FR-001 |

SYS-FR-001 is fully addressed by FR-001, FR-002, and FR-003. The supporting duty on SYS-FR-004 is FR-004 only.

# 12. Open Issues

None. The trading session is not an open issue of this SRS. SUB-SRS-TRD owns it.
