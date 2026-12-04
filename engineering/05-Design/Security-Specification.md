# Security Specification

**Document ID:** SEC-CPM-001
**Version:** 1.0.4
**Status:** Baselined
**Owner:** Security Lead
**Author:** Security Engineer
**Reviewers:** Design Reviewer
**Created:** 2026-12-04
**Last Updated:** 2026-12-04

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-04 | Security Engineer | Controls for the query credential, allowlists, chain signatures, and the read-only operations surface. |
| 1.0.1 | 2026-12-04 | Security Engineer | SEC-005 names the keeper key as the checkpoint signer. |
| 1.0.2 | 2026-12-04 | Security Engineer | SEC-005 objective and the leaked-key response name only the keeper key. |
| 1.0.3 | 2026-12-04 | Security Engineer | SEC-005's control is `require_keeper` against `Protocol.keeper`. OI-SDS-003 is closed. |
| 1.0.4 | 2026-12-04 | Security Engineer | Related-document pins updated. A-G5-008. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Security Lead | Approved | 2026-12-04 |
| Technical Reviewer | Design Reviewer | Complete | 2026-12-04 |
| Approver | Security Lead | Approved | 2026-12-04 |

G5-CPM-001 1.8.0 approves this text. The approval does not change the body and does not open a new version.

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| SYS-REQ-CPM-001 | System Requirements Specification | 1.0.3 |
| API-CPM-001 | API Specification | 1.0.2 |
| ICD-CPM-001 | Interface Control Document | 1.0.3 |
| SUB-SDS-ACC | Participant Access SDS | 1.0.2 |
| SUB-SDS-CAT | Market Catalog SDS | 1.0.2 |
| SUB-SDS-TRD | Trading SDS | 1.0.3 |
| SUB-SDS-CUS | Custody SDS | 1.0.2 |
| SUB-SDS-READ | Market Read Model SDS | 1.0.2 |

# 1. Introduction

This document states the security controls the design implements. It does not add a product capability.

# 2. Security Objectives

A browser session cannot spend. A reviewer HTTP action cannot open a market by itself. A trading session cannot withdraw, create, lock risk, report, or checkpoint. The operations screen cannot submit those instructions. Only the configured USDC mint moves. Fills stay public.

# 3. Assets and Security Classification

| Asset | Classification | Owner |
|---|---|---|
| Query JWT | Session, not a key | SUB-ACC |
| `SIWS_SECRET` | Secret | Web issuer |
| Keeper and platform keypairs | Secret | The operator host, not a document |
| User vault balances | Value | SUB-CUS |
| Market book and receipt | Integrity | SUB-TRD |
| Review allowlist | Integrity | SUB-CAT |
| Heartbeat and inbox | Operational | SUB-NTF |

# 4. Threat Model

## 4.1 Assets

The table in §3.

## 4.2 Threat Actors

A person with a wallet. A person who steals a browser cookie. A person who can call the Market API. A compromised gateway host. A keeper host.

## 4.3 Attack Surfaces

SIWS routes. Catalog POST routes. Gateway submit. Chain instructions. The operations GET routes. The notification directory.

## 4.4 Trust Boundaries

The browser is outside. The web issuer trusts a verified signature and then trusts its own HMAC. The gateway trusts the transaction bytes only as bytes to forward. Chain programs trust signatures and account owners. PostgreSQL is inside the Market API trust zone. The notification files are inside the hosts that share the directory.

## 4.5 Threat Scenarios

Cookie replay as a spend. Review without an allowlist in production. Gateway injection of a key. Session used as a keeper. Operations route used as a withdraw. A non-USDC mint. A forged projection treated as a receipt.

# 5. Authentication

SIWS plus HS256 for the query credential. Solana signatures for chain instructions. Reviewer public keys are authenticated by string equality with the allowlist, not by a signature on IX-003. That limit is R-ARCH-001 and is not upgraded here.

# 6. Authorization

### SEC-001: Query credential cannot spend

**Asset:** Query JWT

**Threat:** The cookie is presented to a program or to the gateway as authority.

**Security Objective:** A browser session is not a vault key.

**Requirement:** The system MUST issue a credential whose purpose is `query` and MUST NOT accept that credential as a signer of a buy, a withdraw, a create, a risk lock, a resolution instruction, or a checkpoint.

**Security Control:** `jwtCannotSpend`. Chain instructions do not read `cpm_jwt`. The gateway rejects JSON fields that look like secrets and does not attach a key.

**Verification Method:** TC-ACC-NFR-001. Present the cookie to a program instruction and to `/v1/submit` without a transaction signature. No state changes.

**Related Requirements:** ACC-SRS-NFR-001, SYS-NFR-005

### SEC-002: Production SIWS secret

**Asset:** `SIWS_SECRET`

**Threat:** The development default signs production cookies.

**Security Objective:** Staging and production do not use `dev-siws-not-for-prod`.

**Requirement:** The issuer MUST refuse to sign when `CPM_ENV` is staging or production and the secret is missing or equal to the development default.

**Security Control:** `secretBytes` returns null and the route returns 500.

**Verification Method:** TC-ACC-FR-002 with the production environment and the default secret. No cookie.

**Related Requirements:** ACC-SRS-FR-002

### SEC-003: Vault authority

**Asset:** User vault

**Threat:** Another signer withdraws, or a non-USDC mint is accepted, or the operations screen submits a withdraw.

**Security Objective:** Only the owner moves available funds. Only USDC. The screen is not a signer.

**Requirement:** Withdraw MUST require the owner signature and MUST ignore locked buckets. The mint MUST match `USDC_MINT`. No Market API route MUST submit `withdraw`.

**Security Control:** `NotOwner`, `WrongMint`, ALG-CUS-001. Fee claim and cover require the platform key.

**Verification Method:** TC-CUS-FR-001, TC-CUS-FR-010, TC-CUS-FR-013.

**Related Requirements:** CUS-SRS-FR-001, CUS-SRS-FR-010, CUS-SRS-FR-013, CUS-SRS-NFR-001

### SEC-004: Reviewer allowlist

**Asset:** Review decision

**Threat:** Any caller approves an application in production.

**Security Objective:** Production review is closed unless keys are configured.

**Requirement:** When `CPM_ENV` is staging or production, an empty `REVIEWER_PUBKEYS` MUST allow nobody. A key not on the list MUST be refused. Local MAY allow any key when the list is empty.

**Security Control:** `open_review_when_empty` and `is_reviewer`.

**Verification Method:** TC-CAT-NFR-001.

**Related Requirements:** CAT-SRS-NFR-001

### SEC-005: Session and checkpoint signers

**Asset:** Market book and user vault

**Threat:** A trading session checkpoints, withdraws, or creates. A stranger checkpoints.

**Security Objective:** Session buys stay inside the session. The checkpoint signer is the deployed keeper key of ACT-007.

**Requirement:** A session signature MUST be rejected for withdraw, create, risk lock, resolution, and `commit_book`. `commit_book` MUST accept the deployed keeper key of ACT-007, MUST reject every other signer, and MUST reject a book that is not delegated. A market creator or a committee member is not accepted merely for that role.

**Security Control:** Session instruction allowlist in the market program. `commit_book` has no session account. It calls `require_keeper` and accepts only `Protocol.keeper`. ALG-TRD-003. `require_book_keys` remains the check for halt, wide cancel before close, and delegate.

**Verification Method:** TC-TRD-FR-001, TC-TRD-FR-015.

**Related Requirements:** TRD-SRS-FR-001, TRD-SRS-FR-015, TRD-SRS-NFR-001

### SEC-006: Operations surface is read-only

**Asset:** Vault and book

**Threat:** The operations screen submits close, checkpoint, or withdraw.

**Security Objective:** Those commands stay off the screen.

**Requirement:** `/v1/ops/status` and the health routes MUST NOT accept a transaction and MUST NOT return a control that the server will execute as one of those commands.

**Security Control:** GET handlers assemble figures. Close remains IX-010. Checkpoint remains IX-025 through the CLI. Withdraw remains the vault instruction.

**Verification Method:** TC-READ-FR-003.

**Related Requirements:** READ-SRS-FR-003, NTF-SRS-FR-004

### SEC-007: Gateway holds no key

**Asset:** Trader keys

**Threat:** The gateway signs or stores a secret.

**Security Objective:** The forwarder cannot create a signature.

**Requirement:** The gateway MUST reject request JSON that contains secret material, MUST report `holds_keys` false, and MUST forward only the supplied transaction bytes.

**Security Control:** `reject_secrets`. Health JSON. No key file in the gateway configuration.

**Verification Method:** TC-TRD-FR-010 with a body that contains a secret field. HTTP 400 and no receipt.

**Related Requirements:** TRD-SRS-FR-010, SYS-NFR-005

# 7. Identity and Credential Protection

The query credential is an HttpOnly, SameSite=Lax cookie, max age 3600 seconds. Disconnect clears it. Expiry is the JWT `exp`. The credential is not written to PostgreSQL.

# 8. Cryptographic Architecture

Ed25519 for wallet and chain signatures. HS256 for the query JWT. SHA-256 for evidence hashes and for the journal root. The programs do not implement a second hash for identity.

# 9. Key Management

`SIWS_SECRET` is an environment variable. Chain keypairs stay on the operator host that runs the keeper or the platform signer. They are not in the repository's design documents and not in the gateway. The development SIWS default is forbidden outside local. Rotation of `SIWS_SECRET` invalidates issued cookies. Rotation of a chain key is an operational change of the creator, the roster, or the platform account, not a document-only change.

# 10. Data Protection

USDC stays in the vault token account. Ledger accounts are integers. Projections are not a second balance. Country headers are not stored. Private keys have no column.

# 11. Network Security

HTTPS for the browser. The gateway and the Market API are the HTTP listeners. Chain RPC is the program path. The notification directory is not a network service. Hosts that need IX-024 share the directory. They do not fetch the heartbeat from an unsigned remote.

# 12. Audit and Logging

`review_log` records reviewer, action, reason, and time. Receipts record the fill. The checkpoint records `commit_ts` and `trades_root`. The heartbeat records keeper liveness. Logs must not include `SIWS_SECRET` or a keypair.

# 13. Secure Development Requirements

Domain modules do not import delivery frameworks where the SDS says they are separate. A new instruction that spends must name its signer in the ICD before it is added. The query JWT claim set stays `sub` and `purpose`.

# 14. Security Testing

The SEC controls map to the test cases named on each control. TEST-CPM-001 is the catalog. This gate does not execute them.

# 15. Incident Response

A leaked `SIWS_SECRET` is rotated. Issued cookies then fail verification. A leaked keeper key is an operational compromise of ACT-007. Replacing it is a replacement of that deployed keeper key. It is not a roster change and it is not a change of market creator. The new key is the only checkpoint signer. A false projection is rebuilt from chain accounts and is not repaired by editing `market_proj` into a receipt.

# 16. Residual Risks

IX-003 is not a chain signature. R-ARCH-001 stays. Two hosts that do not share the notification directory will disagree about liveness. R-ARCH-002 stays. The gateway rate limit is not a substitute for the nonce. Public position reads expose the owner's public key and the sets they hold. That exposure is the public-fill rule, not an accident.
