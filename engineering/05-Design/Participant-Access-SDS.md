# Participant Access Software Design Specification

**Document ID:** SUB-SDS-ACC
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
| 1.0.0 | 2026-12-04 | Software Designer | Implementation-ready design of the query credential from SUB-SRS-ACC and the SIWS routes. |
| 1.0.1 | 2026-12-04 | Software Designer | Added ACC-CMP-001 and ACC-CMP-003. A-G5-006. |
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
| SUB-ARCH-ACC | Participant Access Architecture | 1.0.3 |
| SUB-SRS-ACC | Participant Access SRS | 1.0.0 |
| API-CPM-001 | API Specification | 1.0.2 |
| ICD-CPM-001 | Interface Control Document | 1.0.3 |
| SEC-CPM-001 | Security Specification | 1.0.4 |
| DB-CPM-001 | Database Design Specification | 1.0.2 |

# 1. Introduction

## 1.1 Purpose

Define how Participant Access issues and ends a query credential so that SUB-SRS-ACC is implementable.

## 1.2 Scope

SIWS challenge, signature check, query JWT, and local disconnect. The trading session, USDC, and market creation are out of scope. They are SUB-SDS-TRD and SUB-SDS-CUS.

## 1.3 References

SUB-ARCH-ACC is the bounded context. Terms in §5.1 of that architecture are used here and are not redefined. IX-001 and IX-002 are ICD-CPM-001.

# 2. Design Overview

## 2.1 Design Objectives

Bind one wallet public key to one browser query credential. The credential must be unable to spend.

## 2.2 Design Principles

The wallet signature is the identity. No username and no password account are stored. The JWT carries `sub` and `purpose=query` only. Chain programs do not accept this JWT.

## 2.3 Architecture Constraints

ACC-CMP-002 is the only issuer. The Market API is not on this path. No PostgreSQL table is owned here. SUB-ARCH-ACC §4 and §6.

# 3. Software Structure

## 3.1 Package Structure

| Path | Role |
|---|---|
| `packages/sdk/src/siws.ts` | Statement text, signature check, claim shape, `jwtCannotSpend` |
| `apps/web/src/app/api/siws/challenge/route.ts` | Nonce issue |
| `apps/web/src/app/api/siws/verify/route.ts` | Signature check and JWT cookie |
| `apps/web/src/app/api/siws/logout/route.ts` | End the cookie |
| `apps/web/src/app/api/me/route.ts` | Read the cookie |
| `apps/web/src/lib/siws-store.ts` | Single-use nonce |

## 3.2 Module Structure

Domain module: `packages/sdk/src/siws.ts`. Application module: the three Next.js route handlers. Delivery is HTTP. The domain module does not import a chain client.

## 3.3 Component Structure

The components are the architecture inventory. ACC-CMP-001 is the wallet. ACC-CMP-002 is the verify route. ACC-CMP-003 is the nonce store. ACC-CMP-004 is `jwtCannotSpend`.

## 3.4 Dependency Structure

The verify route depends on the SDK and on `jose` for HS256. It does not depend on `programs/market`, `programs/vault`, or the Market API.

# 4. Detailed Component Design

## 4.1 Component Inventory

| ID | Name | SRS |
|---|---|---|
| ACC-CMP-001 | Wallet | ACC-SRS-FR-001, ACC-SRS-IF-001 |
| ACC-CMP-002 | Verify and issue | ACC-SRS-FR-001, ACC-SRS-FR-002, ACC-SRS-IF-001 |
| ACC-CMP-003 | Nonce store | ACC-SRS-IF-001 |
| ACC-CMP-004 | `jwtCannotSpend` | ACC-SRS-NFR-001 |

## 4.2 Component Responsibilities

### ACC-CMP-001: Wallet

**Purpose:** Hold the key that signs SIWS and chain transactions.

**Responsibilities:** Sign the SIWS message and the chain instructions the person chooses. The server does not receive the secret.

**Inputs:** The person.

**Outputs:** A signature over the SIWS message, or a signature over transaction bytes.

**Dependencies:** None inside this context. The issuer verifies the signature.

**Public Interfaces:** IX-001 from the wallet to the issuer.

**Internal Processing:** The wallet is outside the server. This component does not store a password.

**Data Access:** The key stays on the wallet.

**State Management:** None on the server.

**Error Handling:** A missing signature is not an identity.

**Security Considerations:** The query cookie is not this key. ACC-SRS-NFR-001.

**Related SRS Requirements:** ACC-SRS-FR-001, ACC-SRS-IF-001.

**Related Test Cases:** TC-ACC-FR-001, TC-ACC-IF-001.

### ACC-CMP-003: Nonce store

**Purpose:** One unused challenge per address.

**Responsibilities:** Store the nonce from the challenge route. A new challenge replaces the unused nonce. Verify consumes it once.

**Inputs:** Address and the issued nonce.

**Outputs:** The stored nonce, then removal on a successful verify.

**Dependencies:** ACC-CMP-002 consumes it.

**Public Interfaces:** `POST /api/siws/challenge` and `POST /api/siws/verify`.

**Internal Processing:** ALG-ACC-001 reads this store before it issues a cookie.

**Data Access:** Process memory. Not a chain account.

**State Management:** One nonce per address.

**Error Handling:** A reused nonce does not issue a cookie.

**Security Considerations:** The nonce is not a spend authority.

**Related SRS Requirements:** ACC-SRS-IF-001, ACC-SRS-FR-002.

**Related Test Cases:** TC-ACC-IF-001, TC-ACC-FR-002.

### ACC-CMP-002: Query credential issuer

**Purpose:** Turn a verified SIWS signature into a query JWT cookie.

**Responsibilities:** Check the nonce, verify the signature, refuse a claim that could spend, set `cpm_jwt`.

**Inputs:** `address`, `message`, `signature` (base64).

**Outputs:** HTTP 200 and an HttpOnly cookie, or 400 or 401 and no cookie.

**Dependencies:** ACC-CMP-003, ACC-CMP-004, `SIWS_SECRET` outside local.

**Public Interfaces:** `POST /api/siws/verify`. API-ACC-002.

**Internal Processing:** ALG-ACC-001.

**Data Access:** Nonce store only. No database.

**State Management:** The cookie is the credential. The server does not keep a session row.

**Error Handling:** Missing fields and a spent nonce are 400. A bad signature is 401. A missing production secret is 500 and issues nothing.

**Security Considerations:** SEC-001. The cookie is HttpOnly, SameSite=Lax, path `/`, max age 3600 seconds.

**Related SRS Requirements:** ACC-SRS-FR-001, ACC-SRS-FR-002, ACC-SRS-IF-001, ACC-SRS-NFR-001.

**Related Test Cases:** TC-ACC-FR-001, TC-ACC-FR-002, TC-ACC-IF-001, TC-ACC-NFR-001.

### ACC-CMP-004: Spend refusal

**Purpose:** Refuse a claim object that is not a query credential.

**Responsibilities:** Return true only when `purpose` is `query` and the object has neither `secret` nor `keypair`.

**Inputs:** The claim object.

**Outputs:** Boolean. The verify route issues a cookie only when the result is true.

**Dependencies:** None.

**Public Interfaces:** `jwtCannotSpend`.

**Internal Processing:** Field presence check. It does not inspect a chain transaction.

**Data Access:** None.

**State Management:** None.

**Error Handling:** A false result is HTTP 500 `claims not query-only` and no cookie.

**Security Considerations:** Chain instructions never read `cpm_jwt`. That is the spend refusal for session open, create, risk lock, and resolution.

**Related SRS Requirements:** ACC-SRS-NFR-001, ACC-SRS-FR-002.

**Related Test Cases:** TC-ACC-NFR-001, TC-ACC-FR-002.

## 4.3 Component Interfaces

Challenge, verify, logout, and `GET /api/me` are API-ACC-001 through API-ACC-004. IX-001 is the wallet edge. IX-002 is the public key handed to Catalog. The JWT is not sent to a chain program.

## 4.4 Processing Logic

### ALG-ACC-001: Issue the query credential

**Purpose:** Implement ACC-SRS-FR-002.

**Inputs:** Address, SIWS message, detached signature.

**Outputs:** Cookie or refusal.

**Preconditions:** A challenge nonce was stored for that address.

**Algorithm:**

1. Refuse to sign when `CPM_ENV` is staging or production and `SIWS_SECRET` is empty or the development default.
2. Require address, message, and signature. Otherwise 400.
3. Read `Nonce:` from the message. `takeNonce` must accept that pair once. Otherwise 400.
4. Verify the detached signature over the message bytes with the address public key. The message must contain the address and the sentence that the signature cannot `buy_set`, withdraw, or move USDC. Otherwise 401.
5. Build claims `{ sub: address, purpose: "query", exp: now+3600 }`. `jwtCannotSpend` must be true.
6. Sign an HS256 JWT whose subject is the address and whose claim `purpose` is `query`. Set cookie `cpm_jwt`. Do not put a private key in the token.

**Complexity:** One signature verification.

**Failure Conditions:** Any failed step writes no cookie.

**Security Considerations:** SEC-001.

**Test Requirements:** TC-ACC-FR-002.

# 5. Domain and Business Logic Design

## 5.1 Domain Model

One aggregate, QueryCredential. SUB-ARCH-ACC §5.2.

## 5.2 Aggregates

### AGG-ACC-001: QueryCredential

**Consistency Boundary:** One browser sign-in.

**Ubiquitous Language Terms:** Query credential. Disconnect. Wallet public key is the identity. Trading session is not a term of this context.

**Entities:** The aggregate root is the credential.

**Value Objects:** Wallet public key, expiry, SIWS statement, purpose `query`.

**Invariants:** INV-ACC-001 purpose is `query` and no private key material. INV-ACC-002 disconnect does not submit a chain revoke.

**Domain Events:** QueryCredentialIssued. QueryCredentialEnded.

**Repository Contract:** There is no repository. The cookie is the stored credential. The nonce store forgets a nonce when it is taken.

**Related SRS Requirements:** ACC-SRS-FR-001, ACC-SRS-FR-002, ACC-SRS-FR-003.

## 5.3 Entities and Value Objects

`QueryJwt` is `{ sub, purpose, exp }`. `purpose` is the literal `query`.

## 5.4 Domain Services

`verifySiws` checks the wallet signature. `queryClaims` builds the claim. `jwtCannotSpend` enforces the purpose. These services do not price a fill and do not open a session.

## 5.5 Application Services

The verify route coordinates the nonce, the domain services, and the cookie. The logout route coordinates disconnect. The challenge route only stores a nonce. None of these routes is a domain rule.

## 5.6 Domain Events

| Event | Publisher | Effect |
|---|---|---|
| QueryCredentialIssued | Verify route | Cookie set. Chain state unchanged. |
| QueryCredentialEnded | Logout route | Cookie cleared. No chain revoke. |

## 5.7 Business Invariants

INV-ACC-001 and INV-ACC-002. No commercial rule from BR-CPM-001 applies.

## 5.8 State Machines

```mermaid
stateDiagram-v2
    [*] --> Absent
    Absent --> Valid: SIWS verified
    Valid --> Absent: disconnect or expiry
```

Expiry is the JWT `exp`. The server does not run a sweeper. `/api/me` rejects a token whose purpose is not `query`.

## 5.9 Algorithms

ALG-ACC-001 is the only algorithm. Disconnect is deletion of the cookie and does not call `revoke_session`.

### Requirement realization

| Requirement | Design |
|---|---|
| ACC-SRS-FR-001 | Identity is the wallet public key in the SIWS message and the JWT subject. No user table and no password. |
| ACC-SRS-FR-002 | ALG-ACC-001. A bad signature yields no credential. |
| ACC-SRS-FR-003 | `POST /api/siws/logout` clears `cpm_jwt`. It does not submit `revoke_session`. |
| ACC-SRS-FR-004 | Catalog receives the applicant public key string. It does not receive the JWT. IX-002. |
| ACC-SRS-IF-001 | API-ACC-001 and API-ACC-002. |
| ACC-SRS-IF-002 | API-ACC-003. |
| ACC-SRS-NFR-001 | ACC-CMP-004 and the absence of this JWT from every program instruction. |

# 6. Data Design

## 6.1 Logical Data Model

The credential is the three claims. The nonce is a short-lived pair of address and nonce.

## 6.2 Physical Data Model

No table. DB-CPM-001 §3 states that this context owns no PostgreSQL relation and no chain account.

## 6.3 Database Schema

None.

## 6.4 Indexes and Constraints

The nonce is single-use in process memory. A second verify with the same nonce fails before a signature check result is trusted.

## 6.5 Data Access Strategy

Cookie read on `/api/me`. No SQL.

# 7. API and Interface Design

## 7.1 Internal APIs

SDK functions in §5.4.

## 7.2 External APIs

API-ACC-001 through API-ACC-004. The Market API routes in API-CPM-001 do not read `cpm_jwt`.

## 7.3 Events

The two domain events are local. They are not inbox events.

## 7.4 Serialization

JSON bodies. JWT compact serialization. The SIWS message is the newline text built by `buildSiwsMessage`.

# 8. Error Handling

| Condition | Result |
|---|---|
| Missing field or bad nonce | 400, no cookie |
| Bad signature | 401, no cookie |
| Production secret missing | 500, no cookie |
| Claim fails `jwtCannotSpend` | 500, no cookie |

A failure does not create a partial credential.

# 9. Security Design

SEC-001 and SEC-002. HS256 key is `SIWS_SECRET`. The development default `dev-siws-not-for-prod` is refused when `CPM_ENV` is staging or production. The token is not a transaction signer.

# 10. Concurrency and Transaction Design

One verify consumes one nonce. Two concurrent verifies of the same nonce: one `takeNonce` wins. There is no chain transaction in this context.

# 11. Logging and Observability

Routes return JSON errors. They do not log the signature or the secret. `/api/me` returns `{ ok, sub, purpose }` or `{ ok: false }`.

# 12. Configuration Management

`SIWS_SECRET`, `CPM_ENV`. Local may use the development default. Staging and production must not.

# 13. Deployment Considerations

The issuer runs in the Next.js web deployment unit. It is not a chain program. SUB-ARCH-ACC §10.

# 14. Design Traceability

| Requirement | Design element | Test |
|---|---|---|
| ACC-SRS-FR-001 | §5.9 | TC-ACC-FR-001 |
| ACC-SRS-FR-002 | ALG-ACC-001 | TC-ACC-FR-002 |
| ACC-SRS-FR-003 | §5.8, logout route | TC-ACC-FR-003 |
| ACC-SRS-FR-004 | IX-002 | TC-ACC-FR-004 |
| ACC-SRS-IF-001 | API-ACC-001, API-ACC-002 | TC-ACC-IF-001 |
| ACC-SRS-IF-002 | API-ACC-003 | TC-ACC-IF-002 |
| ACC-SRS-NFR-001 | ACC-CMP-004 | TC-ACC-NFR-001 |

# 15. Open Issues

None in this context.
