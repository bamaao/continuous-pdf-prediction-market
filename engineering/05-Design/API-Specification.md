# API Specification

**Document ID:** API-CPM-001
**Version:** 1.0.4
**Status:** Approved
**Owner:** Interface Owner
**Author:** API Designer
**Reviewers:** Design Reviewer
**Created:** 2026-12-04
**Last Updated:** 2026-12-04

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-04 | API Designer | HTTP contracts for the web issuer, the trading gateway, and the Market API. Chain instructions are ICD-CPM-001. |
| 1.0.1 | 2026-12-04 | API Designer | The checkpoint signer is the keeper, not the market creator or a committee member. |
| 1.0.2 | 2026-12-04 | API Designer | Related-document pins updated. A-G5-008. |
| 1.0.3 | 2026-12-04 | API Designer | Adds `POST /v1/tickets`, the set-index write the Market API already registers. |
| 1.0.4 | 2026-12-04 | API Designer | A body that does not yield a `set_hash` is HTTP 400. The rework direction adopts this revision. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Interface Owner | Approved | 2026-12-04 |
| Technical Reviewer | Design Reviewer | Complete | 2026-12-04 |
| Approver | Interface Owner | Approved | 2026-12-04 |

G5-CPM-001 1.8.0 approves version 1.0.2. The user directed the G6 rework on 2026-12-04. That direction adopts version 1.0.4, including API-READ-009. No personal name is invented. The table above is the approval of 1.0.4. It does not rewrite the 1.8.0 signature.

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| ICD-CPM-001 | Interface Control Document | 1.0.3 |
| SEC-CPM-001 | Security Specification | 1.0.4 |
| SUB-SDS-ACC | Participant Access SDS | 1.0.2 |
| SUB-SDS-CAT | Market Catalog SDS | 1.0.2 |
| SUB-SDS-TRD | Trading SDS | 1.0.3 |
| SUB-SDS-READ | Market Read Model SDS | 1.0.2 |
| SUB-SDS-NTF | Notification SDS | 1.0.2 |
| SUB-SDS-RES | Resolution SDS | 1.0.2 |

# 1. Introduction

This document is the HTTP contract. It does not authorize a spend. Chain instructions remain ICD-CPM-001.

# 2. API Overview

Three listeners:

| Listener | Prefix | Role |
|---|---|---|
| Web issuer | `/api/siws`, `/api/me` | Query credential |
| Trading gateway | `/v1/submit`, `/v1/receipt`, `/v1/health` | Signed buy forwarder |
| Market API | `/v1/...` | Catalog commands and read model |

# 3. API Design Principles

Commands that change catalog state are POST. Reads are GET. The gateway accepts a signed transaction and does not build one from a private key. Preview and quote routes do not submit.

# 4. Authentication and Authorization

| Caller | Mechanism | May spend |
|---|---|---|
| Browser query | Cookie `cpm_jwt`, HS256, purpose `query` | No |
| Reviewer | Public key compared with `REVIEWER_PUBKEYS` | No. Create is a later chain signature |
| Trader | Solana signature inside `tx_b64` | Only the signed instruction |
| Keeper checkpoint | Solana signature of the deployed keeper key, ACT-007 | The checkpoint only. No USDC |
| Operator screen | None on the read routes | No |

The Market API does not read `cpm_jwt`. Portfolio routes take the owner in the path. They are displays, not authorizations.

# 5. API Conventions

## 5.1 Naming

Paths are `/v1/...` or `/api/...`. Market ids and owners are public keys in the path.

## 5.2 HTTP Methods

GET reads. POST commands. DELETE removes a tag. No PUT.

## 5.3 Headers

`Content-Type: application/json` on bodies. Country for IX-018: `cf-ipcountry`, then `x-app-country`, then `x-country`. Cookie `cpm_jwt` only on the web issuer.

## 5.4 Content Types

JSON. Evidence and listing media are byte bodies on their own routes. Transaction bytes are base64 inside JSON.

## 5.5 Pagination

`GET /v1/markets` accepts `limit` and `page`. `limit` bounds the page. A page past the end is an empty page, not an error. Inbox `last_events` uses a server-side limit. Other reads are one resource.

## 5.6 Idempotency

| Call | Rule |
|---|---|
| `POST /v1/submit` | The same owner, market, and nonce with a confirmed receipt returns that receipt |
| `POST /v1/listings/applications` | The event key. A repeat is a duplicate, not a second pending row |
| `POST /v1/review` | A second approve does not create a market |
| `POST /v1/markets/{market}/comments` | A second post is a second comment |
| `POST /v1/tickets` | The same owner, market, and `set_hash` updates the set-index row. It does not insert a second row |
| Chain creates and buys | ICD-CPM-001. Not this table |

## 5.7 Versioning

The path prefix is `v1`. A breaking field change increments the prefix. The query JWT has no path version.

# 6. Endpoint Definitions

### API-ACC-001: SIWS challenge

**Method:** POST

**Path:** `/api/siws/challenge`

**Authentication:** None

**Authorization:** None

**Description:** Store a nonce for an address.

**Request:**

```json
{ "address": "base58-public-key" }
```

**Response:**

```json
{ "nonce": "single-use", "message": "SIWS text" }
```

**Error Responses:**

| Code | Description |
|---|---|
| 400 | Address missing |

**Idempotency:** A new challenge replaces the unused nonce for that address.

**Related Requirements:** ACC-SRS-IF-001

### API-ACC-002: SIWS verify

**Method:** POST

**Path:** `/api/siws/verify`

**Authentication:** Wallet signature over the SIWS message

**Authorization:** Issues only purpose `query`

**Description:** ALG-ACC-001.

**Request:**

```json
{ "address": "base58", "message": "SIWS text", "signature": "base64" }
```

**Response:** `{ "ok": true, "purpose": "query" }` and cookie `cpm_jwt`.

**Error Responses:**

| Code | Description |
|---|---|
| 400 | Missing field or bad nonce |
| 401 | Bad signature |
| 500 | Secret missing in production, or claims not query-only |

**Idempotency:** The nonce is single-use. A second call does not issue a second cookie.

**Related Requirements:** ACC-SRS-FR-002, ACC-SRS-NFR-001

### API-ACC-003: Disconnect

**Method:** POST

**Path:** `/api/siws/logout`

**Authentication:** Cookie if present

**Authorization:** None

**Description:** Clear `cpm_jwt`. No chain call.

**Request:** Empty.

**Response:** `{ "ok": true }` and an expired cookie.

**Error Responses:** None. A missing cookie still returns 200.

**Idempotency:** Repeating the call leaves the cookie absent.

**Related Requirements:** ACC-SRS-FR-003, ACC-SRS-IF-002

### API-ACC-004: Who

**Method:** GET

**Path:** `/api/me`

**Authentication:** Cookie `cpm_jwt`

**Authorization:** Purpose must be `query`

**Description:** Return the subject or `{ "ok": false }`.

**Request:** None.

**Response:** `{ "ok": true, "sub": "address", "purpose": "query" }`

**Error Responses:** A bad token is `{ "ok": false }` with HTTP 200. It is not a spend error.

**Idempotency:** Read.

**Related Requirements:** ACC-SRS-FR-001

### API-TRD-001: Submit a signed buy

**Method:** POST

**Path:** `/v1/submit`

**Authentication:** The transaction's signature. The gateway does not add one.

**Authorization:** Whatever the program enforces. The gateway holds no key.

**Description:** Forward `tx_b64` and store a receipt.

**Request:**

```json
{
  "owner": "pubkey",
  "market": "pubkey",
  "nonce": 1,
  "tx_b64": "base64",
  "set_hash": "hex",
  "mask": "optional",
  "kind": "optional",
  "skellam_kind": 0,
  "a": 0,
  "b": 0
}
```

**Response:**

```json
{
  "status": "pending",
  "sig": "",
  "owner": "pubkey",
  "market": "pubkey",
  "nonce": 1,
  "error": null
}
```

`status` becomes `confirmed` when the fast path accepts the transaction. `sig` is then the chain signature.

**Error Responses:**

| Code | Description |
|---|---|
| 400 | Secret field, missing owner or market or nonce, unsigned or oversized transaction |
| 429 | More than 20 submits for that owner in 10 seconds |

**Idempotency:** A confirmed receipt for the same owner, market, and nonce is returned as stored.

**Related Requirements:** TRD-SRS-IF-003, TRD-SRS-FR-010

### API-TRD-002: Read a receipt

**Method:** GET

**Path:** `/v1/receipt`

**Authentication:** None

**Authorization:** The receipt is public

**Description:** Return the stored receipt. It is not a checkpoint.

**Request:** Query `owner`, `market`, `nonce`.

**Response:** The receipt object.

**Error Responses:**

| Code | Description |
|---|---|
| 404 | No receipt |

**Idempotency:** Read.

**Related Requirements:** TRD-SRS-IF-005, TRD-SRS-FR-011

### API-CAT-001: Submit an application

**Method:** POST

**Path:** `/v1/listings/applications`

**Authentication:** None beyond the applicant public key in the body

**Authorization:** Any well-formed public key may apply

**Description:** Create a pending application. Not a live market.

**Request:** Applicant, family, title, tags, event, description, topic, tag, blocked regions, compose object, optional locale and image id.

**Response:** The application including `dup_key` and `status` 0.

**Error Responses:**

| Code | Description |
|---|---|
| 400 | Empty title or event, or compose is not an object |
| 409 | Event key already pending or approved |

**Idempotency:** The event key.

**Related Requirements:** CAT-SRS-IF-001, CAT-SRS-FR-001, CAT-SRS-FR-003

### API-CAT-002: List and read applications

**Method:** GET

**Path:** `/v1/listings/applications` and `/v1/listings/applications/{id}`

**Authentication:** None

**Authorization:** Reviewer screens use the same read

**Description:** Show status. Pending is not live.

**Request:** Optional id.

**Response:** Application JSON including status, reviewer, and reason.

**Error Responses:**

| Code | Description |
|---|---|
| 404 | Unknown id |

**Idempotency:** Read.

**Related Requirements:** CAT-SRS-FR-001

### API-CAT-003: Review

**Method:** POST

**Path:** `/v1/review`

**Authentication:** Reviewer public key in the body, checked against the allowlist

**Authorization:** SEC-004

**Description:** ALG-CAT-002. Does not submit a chain transaction.

**Request:**

```json
{ "id": 1, "reviewer": "pubkey", "action": "approve", "reason": "text" }
```

`action` is `approve`, `reject`, or `duplicate`.

**Response:** The updated application and the log id.

**Error Responses:**

| Code | Description |
|---|---|
| 403 | Reviewer not allowlisted |
| 409 | Application is not pending |

**Idempotency:** A second approve does not open a market.

**Related Requirements:** CAT-SRS-IF-002, CAT-SRS-NFR-001

### API-CAT-004: Listing

**Method:** POST `/v1/listings`. GET `/v1/listings/{market}`

**Authentication:** None

**Authorization:** English columns freeze after open

**Description:** Store or read canonical English, block list, locale, and cover.

**Request:** Market id, title, event, description, tags, blocked regions, `i18n`, `image_id`.

**Response:** The listing. GET applies ALG-CAT-003 and may omit a hidden listing.

**Error Responses:**

| Code | Description |
|---|---|
| 404 | Missing or hidden |

**Idempotency:** One row per market id.

**Related Requirements:** CAT-SRS-FR-007, CAT-SRS-FR-010, CAT-SRS-IF-003

### API-CAT-005: Comments

**Method:** GET and POST `/v1/markets/{market}/comments`

**Authentication:** Author public key in the body

**Authorization:** IX-022 must find the market id

**Description:** One comment row. A second POST is a second comment.

**Request:** `{ "author": "pubkey", "body": "text" }`

**Response:** The comment. No balance field.

**Error Responses:**

| Code | Description |
|---|---|
| 404 | Market id is not indexed |

**Idempotency:** None. A repeat is a new row.

**Related Requirements:** CAT-SRS-IF-004, CAT-SRS-FR-006

### API-CAT-006: Tags

**Method:** GET and POST `/v1/tags`. DELETE `/v1/tags/{name}`

**Authentication:** None

**Authorization:** Tag names are display labels

**Description:** Catalog tags. They are not market ids.

**Request:** `{ "name": "football" }` on POST.

**Response:** The tag list.

**Error Responses:**

| Code | Description |
|---|---|
| 404 | Delete of an unknown tag |

**Idempotency:** POST of an existing name does not create a second tag.

**Related Requirements:** CAT-SRS-FR-007

### API-CAT-007: Listing media

**Method:** POST `/v1/listings/media`. GET `/v1/media/{id}`

**Authentication:** None

**Authorization:** The bytes are a cover, not capital

**Description:** Store an image id that listings may reference.

**Request:** The byte body on POST.

**Response:** `{ "id": "media-id" }` or the bytes.

**Error Responses:**

| Code | Description |
|---|---|
| 404 | Unknown media id |

**Idempotency:** A new POST allocates a new id.

**Related Requirements:** CAT-SRS-FR-010

### API-READ-001: Market list and display

**Method:** GET

**Path:** `/v1/markets`, `/v1/markets/{market}/info`, `/v1/markets/{market}/book`, `/v1/markets/{market}/pdf`, `/v1/markets/{market}/layers`, `/v1/markets/{market}/quote`

**Authentication:** None

**Authorization:** Public projection

**Description:** Display the projection. Lag is part of the payload when the slot is behind. This is not a receipt.

**Request:** List accepts `limit`, `page`, `sort`, `q`, `tag`, `locale`, `status`. Quote accepts `mask` and `shares` as a display computation and does not submit.

**Response:** Projection JSON. `beta` and similar wide integers are strings when the store already uses text.

**Error Responses:**

| Code | Description |
|---|---|
| 503 | The projection row is not written yet |
| 404 | Unknown market on a single-market read |

**Idempotency:** Read.

**Related Requirements:** READ-SRS-IF-001, READ-SRS-FR-008, READ-SRS-NFR-001

### API-READ-002: Book WebSocket

**Method:** GET

**Path:** `/v1/markets/{market}/ws`

**Authentication:** None

**Authorization:** Public

**Description:** Push projection updates. Not receipts.

**Request:** None.

**Response:** JSON frames of the same projection shape.

**Error Responses:** The socket closes if the market id is unknown.

**Idempotency:** Read.

**Related Requirements:** READ-SRS-IF-001

### API-READ-003: Preview

**Method:** GET

**Path:** `/v1/markets/{market}/preview`

**Authentication:** None

**Authorization:** None

**Description:** In-memory price. The program recomputes on the buy.

**Request:** Query `mask` or the ticket fields, and `shares`.

**Response:** A preview object. It has no signature and no receipt status.

**Error Responses:**

| Code | Description |
|---|---|
| 503 | Projection missing |
| 400 | Mask does not fit the grid |

**Idempotency:** Read.

**Related Requirements:** READ-SRS-FR-007

### API-READ-004: Portfolio

**Method:** GET

**Path:** `/v1/owners/{owner}/positions`, `/v1/owners/{owner}/vault`, `/v1/owners/{owner}/risk`

**Authentication:** None. The path is not a session.

**Authorization:** Read of that owner's projection

**Description:** Positions, vault view, and risk view. A stale row carries lag.

**Request:** Owner public key.

**Response:** Arrays of projection rows. The vault view is not a withdraw.

**Error Responses:** An unknown owner is an empty list, not a forged balance.

**Idempotency:** Read.

**Related Requirements:** READ-SRS-IF-002, READ-SRS-FR-002

### API-READ-005: Operations and health

**Method:** GET

**Path:** `/v1/ops/status`, `/v1/health`, `/v1/protocol`, `/v1/roles`, `/v1/pool`

**Authentication:** None

**Authorization:** No write

**Description:** Lag, pool figures, protocol identity, and the heartbeat from IX-024. Absence of the heartbeat is not healthy. No field submits close, checkpoint, or withdraw.

**Request:** None.

**Response:** `ops` includes `lag` and `heartbeat` (`slot`, `ts`, `last`, `market`, `ok`) or `heartbeat: null`.

**Error Responses:** HTTP 200 with a not-healthy heartbeat is a successful read of a failed liveness record.

**Idempotency:** Read.

**Related Requirements:** READ-SRS-IF-003, READ-SRS-FR-003, READ-SRS-FR-010, NTF-SRS-NFR-001

### API-READ-006: Auctions and committee display

**Method:** GET

**Path:** `/v1/auctions`, `/v1/committee`, `/v1/prior`

**Authentication:** None

**Authorization:** Display

**Description:** Auction and committee projections, and a prior curve for display. `prior` does not write a market.

**Request:** `prior` accepts `family`, `milli`, `n`, and distribution parameters.

**Response:** Display JSON.

**Error Responses:**

| Code | Description |
|---|---|
| 400 | Prior parameters are illegal |

**Idempotency:** Read.

**Related Requirements:** READ-SRS-FR-008

### API-READ-007: Compose a transaction

**Method:** POST

**Path:** `/v1/compose`

**Authentication:** None at HTTP. The returned bytes must be signed by the wallet.

**Authorization:** Create ops require an approved application unless the local-only switch is on. Platform ops require the platform key.

**Description:** Build an unsigned or partial instruction payload. This route is not the authority for the instruction. Grid omission follows ALG-TRD-004, not a default of 8.

**Request:** `{ "op": "create_gaussian", "owner": "pubkey", "n": 256, ... }`

**Response:** The transaction bytes the wallet must sign.

**Error Responses:**

| Code | Description |
|---|---|
| 400 | Unknown op, or grid below 32 |
| 403 | Create without approval, or platform mismatch |
| 503 | `PLATFORM_PUBKEY` missing outside tests |

**Idempotency:** Compose does not write chain state. Signing and sending remain IX-004 or the named instruction.

**Related Requirements:** TRD-SRS-IF-002, TRD-SRS-NFR-002, CAT-SRS-FR-008

### API-RES-001: Evidence blob

**Method:** POST `/v1/markets/{market}/evidence`. GET `/v1/markets/{market}/evidence/{hash}`

**Authentication:** None at HTTP

**Authorization:** The blob is not the outcome

**Description:** Store bytes and return the hash a case may cite.

**Request:** The raw bytes.

**Response:** `{ "hash": "hex" }` or the bytes.

**Error Responses:**

| Code | Description |
|---|---|
| 404 | Unknown hash |

**Idempotency:** The same bytes return the same hash. They do not open a second case.

**Related Requirements:** RES-SRS-FR-008

### API-NTF-001: Inbox feed

**Method:** GET

**Path:** `/v1/notify`

**Authentication:** None

**Authorization:** Read

**Description:** Return trailing inbox lines. Each line is `ts`, `kind`, and `market` only.

**Request:** None.

**Response:**

```json
{ "events": [ { "ts": 1, "kind": "commit", "market": "pubkey" } ] }
```

**Error Responses:** A missing file is an empty list.

**Idempotency:** Read. It does not append.

**Related Requirements:** NTF-SRS-IF-002, NTF-SRS-FR-002

### API-CAT-008: Resolution display

**Method:** GET

**Path:** `/v1/markets/{market}/resolution`

**Authentication:** None

**Authorization:** Read of `resolution_proj`

**Description:** The projection of the case. Not the case account and not a rate the client may override.

**Request:** Market id.

**Response:** Phase and outcome fields from the projection.

**Error Responses:**

| Code | Description |
|---|---|
| 503 | Projection missing |

**Idempotency:** Read.

**Related Requirements:** READ-SRS-FR-002

The route is a read-model port. It is numbered with the catalog display family only because it sits on the Market API. The case remains SUB-RES.

### API-READ-009: Fill set index

**Method:** POST

**Path:** `/v1/tickets`

**Authentication:** None at HTTP

**Authorization:** This route does not submit a transaction and does not spend. It writes the set index a portfolio read displays.

**Description:** Store the frozen outcome set for one owner and market. The PostgreSQL row is `fill_journal`, whose key is owner, market, and `set_hash`. That table is the set index. It is not the replay log. When the durable journal directories open, the same call also appends a ticket side. A missing journal directory skips that append and still writes the set index.

**Request:**

```json
{ "owner": "pubkey", "market": "pubkey", "kind": "mask", "mask": "01", "set_hash": "hex" }
```

`owner` and `market` are required. A mask fill sends `mask`. A Skellam fill sends `skellam_kind` and may send `a` and `b`. An empty `set_hash` is derived from the mask or from the Skellam ticket.

**Response:** `{ "ok": true, "set_hash": "hex" }`

**Error Responses:**

| Code | Description |
|---|---|
| 400 | Owner or market is empty, both the mask and `skellam_kind` are absent, or the body does not yield a `set_hash` |
| 500 | The set index could not be saved |

**Idempotency:** The same owner, market, and `set_hash` updates that set-index row.

**Related Requirements:** READ-SRS-FR-002, READ-SRS-FR-009. The replay obligation stays READ-SRS-FR-004 and is not satisfied by this row alone.

# 7. Error Code Catalog

| HTTP | Meaning |
|---|---|
| 400 | The body or query is not the contract |
| 401 | SIWS signature failed |
| 403 | Allowlist or platform refusal |
| 404 | The named row or receipt does not exist, or the listing is hidden |
| 409 | Event key or review state conflict |
| 429 | Gateway rate limit |
| 500 | Issuer cannot sign a query token safely |
| 503 | Projection or platform configuration is not ready |

Chain errors are the program enums named in the subsystem SDS. They are not HTTP codes. `SellsClosed` is a successful transport of a rejected sell. It is not HTTP 200 from the gateway meaning a fill.

# 8. Rate Limiting

The gateway allows 20 submits per owner per 10 seconds. The Market API has no separate product rate limit in this baseline. A missing limit is not permission to spend.

# 9. Security Considerations

SEC-001, SEC-004, SEC-005, SEC-006, and SEC-007. Query cookies are not accepted on `/v1/submit`. Operations routes accept no transaction body.

# 10. Compatibility and Versioning

`/v1` is the contract. Adding a response field is compatible. Removing or renaming a field, or accepting a query JWT as a spend, is not, and requires a new prefix plus an ICD revision when a subsystem boundary changes.
