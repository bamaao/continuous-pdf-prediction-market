# Interface Control Document

**Document ID:** ICD-CPM-001
**Version:** 1.0.3
**Status:** Baselined
**Owner:** Interface Owner
**Author:** API Designer
**Reviewers:** Design Reviewer
**Created:** 2026-12-04
**Last Updated:** 2026-12-04

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-04 | API Designer | Field contracts for IX-001 through IX-025. The inventory and the reliability rules remain SYS-INT-CPM-001 1.0.4. This document adds the schemas. |
| 1.0.1 | 2026-12-04 | API Designer | IX-025 signer is the keeper. Six definition labels match the inventory direction. |
| 1.0.2 | 2026-12-04 | API Designer | ICD-025 request schema no longer names the creator or a committee member as the signer. |
| 1.0.3 | 2026-12-04 | API Designer | ICD-010 and ICD-019 definition headers match section 2 and SYS-INT-CPM-001 1.0.4. B-G5-003. Related-document pins updated. A-G5-008. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Interface Owner | Approved | 2026-12-04 |
| Technical Reviewer | Design Reviewer | Complete | 2026-12-04 |
| Approver | Interface Owner | Approved | 2026-12-04 |

Interface owners are the providing subsystems. One approval covers this document. A later change of a single IX still needs that provider.

G5-CPM-001 1.8.0 approves this text. The approval does not change the body and does not open a new version.

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| SYS-INT-CPM-001 | System Interaction Specification | 1.0.4 |
| API-CPM-001 | API Specification | 1.0.2 |
| SUB-SDS-ACC | Participant Access SDS | 1.0.2 |
| SUB-SDS-CAT | Market Catalog SDS | 1.0.2 |
| SUB-SDS-TRD | Trading SDS | 1.0.3 |
| SUB-SDS-RSK | Risk Capital SDS | 1.0.1 |
| SUB-SDS-CUS | Custody SDS | 1.0.2 |
| SUB-SDS-RES | Resolution SDS | 1.0.2 |
| SUB-SDS-READ | Market Read Model SDS | 1.0.2 |
| SUB-SDS-NTF | Notification SDS | 1.0.2 |

# 1. Introduction

SYS-INT-CPM-001 names each interaction, its direction, and its reliability. This document is the schema authority. Where a sentence here and a sentence there disagree, SYS-INT-CPM-001 wins on who talks to whom, and this document wins on fields. Neither document may add a second product term.

# 2. Interface Inventory

| ID | Interaction | Provider | Consumer | Owner |
|---|---|---|---|---|
| ICD-001 | IX-001 | Wallet | SUB-ACC | SUB-ACC |
| ICD-002 | IX-002 | SUB-ACC | SUB-CAT | SUB-ACC |
| ICD-003 | IX-003 | Reviewer wallet | SUB-CAT | SUB-CAT |
| ICD-004 | IX-004 | Reviewer wallet | SUB-TRD | SUB-TRD |
| ICD-005 | IX-005 | Reviewer wallet | SUB-RSK | SUB-RSK |
| ICD-006 | IX-006 | Trader | SUB-TRD | SUB-TRD |
| ICD-007 | IX-007 | SUB-TRD | SUB-CUS | SUB-CUS |
| ICD-008 | IX-008 | Risk LP | SUB-RSK | SUB-RSK |
| ICD-009 | IX-009 | SUB-RSK | SUB-CUS | SUB-CUS |
| ICD-010 | IX-010 | Keeper or a late buy | SUB-TRD | SUB-TRD |
| ICD-011 | IX-011 | Committee | SUB-RES | SUB-RES |
| ICD-012 | IX-012 | Platform | SUB-RES | SUB-RES |
| ICD-013 | IX-013 | SUB-RES | SUB-CUS | SUB-CUS |
| ICD-014 | IX-014 | Chain | SUB-READ | SUB-READ |
| ICD-015 | IX-015 | SUB-CAT | SUB-READ | SUB-CAT |
| ICD-016 | IX-016 | SUB-TRD or SUB-RES | SUB-NTF | SUB-NTF |
| ICD-017 | IX-017 | Web client | SUB-READ | SUB-READ |
| ICD-018 | IX-018 | Edge | SUB-CAT | SUB-CAT |
| ICD-019 | IX-019 | Committee | SUB-RES | SUB-RES |
| ICD-020 | IX-020 | SUB-TRD | SUB-RSK | SUB-TRD |
| ICD-021 | IX-021 | Commenter wallet | SUB-CAT | SUB-CAT |
| ICD-022 | IX-022 | SUB-READ | SUB-CAT | SUB-READ |
| ICD-023 | IX-023 | SUB-TRD | SUB-RES | SUB-TRD |
| ICD-024 | IX-024 | SUB-NTF | SUB-READ | SUB-NTF |
| ICD-025 | IX-025 | Keeper | SUB-TRD | SUB-TRD |

# 3. Interface Definitions

Each definition uses the same fields. Timeout, retry, and idempotency that SYS-INT-CPM-001 already fixed are repeated here so this document can be read alone. They are not new numbers.

## ICD-001: IX-001 Sign-in

**Provider:** Wallet. **Consumer:** SUB-ACC. **Owner:** SUB-ACC. **Version:** 1.0.0.

**Purpose:** Bind a public key to a query credential.

**Protocol:** SIWS text then HS256 JWT. **Transport:** HTTPS. **Pattern:** Request and response.

**Request Schema:** The SIWS message from `buildSiwsMessage`, plus a detached signature. Purpose sentence states the signature cannot `buy_set`, withdraw, or move USDC.

**Response Schema:** Cookie `cpm_jwt` with `sub` and `purpose=query`. Or no cookie.

**Event Schema:** None.

**Authentication:** Wallet signature. **Authorization:** None.

**Error Handling:** 400 or 401 issues nothing.

**Timeout:** No product numeric timeout. **Retry:** A new nonce is required. **Idempotency:** One nonce, one issue.

**Versioning:** JWT claim names `sub` and `purpose`. **Compatibility:** Adding a spend claim is incompatible.

## ICD-002: IX-002 Applicant public key

**Provider:** SUB-ACC. **Consumer:** SUB-CAT. **Owner:** SUB-ACC. **Version:** 1.0.0.

**Purpose:** Name the applicant. Not the JWT.

**Protocol:** JSON field. **Transport:** HTTPS. **Pattern:** The public key is a string attribute of the application.

**Request Schema:** `applicant` base58 public key, plus the application fields in API-CAT-001.

**Response Schema:** Pending application. The JWT is not stored.

**Event Schema:** None.

**Authentication:** None on this edge. **Authorization:** None.

**Error Handling:** A bad key is 400. A duplicate key is 409.

**Timeout:** No product numeric HTTP timeout. **Retry:** Judged by the event key. **Idempotency:** One application per event key.

**Versioning:** Field `applicant`. **Compatibility:** Storing the JWT as the identity is incompatible.

## ICD-003: IX-003 Review

**Provider:** Reviewer wallet as a public key. **Consumer:** SUB-CAT. **Owner:** SUB-CAT. **Version:** 1.0.0.

**Purpose:** Approve, reject, or duplicate.

**Protocol:** JSON. **Transport:** HTTPS `POST /v1/review`. **Pattern:** Command.

**Request Schema:** `id`, `reviewer`, `action` (`approve`, `reject`, `duplicate`), `reason`.

**Response Schema:** Status 1, 2, or 3, and a review log row.

**Event Schema:** None on the chain.

**Authentication:** Allowlist. **Authorization:** SEC-004. Not a chain signature. R-ARCH-001.

**Error Handling:** 403 or 409. No market account.

**Timeout:** No product numeric timeout. **Retry:** A second approve does not create a market. **Idempotency:** Create is IX-004, not this call.

**Versioning:** `action` strings. **Compatibility:** A new action needs a revision.

## ICD-004: IX-004 Signed create

**Provider:** Reviewer wallet. **Consumer:** SUB-TRD. **Owner:** SUB-TRD. **Version:** 1.0.0.

**Purpose:** Open the trading account from translated parameters.

**Protocol:** Solana transaction. **Transport:** Settlement chain. **Pattern:** Command.

**Request Schema:** Family, prior parameters, domain, grid, close time, report open. Application status names are not fields.

**Response Schema:** Market account or a program error.

**Event Schema:** MarketCreated as an account.

**Authentication:** Reviewer chain signature. **Authorization:** Official protocol fields. `NotOfficial` otherwise.

**Error Handling:** `BadGrid`, `BadPrior`, `NotOfficial`. No half-created family.

**Timeout:** Settlement-chain confirmation. Not the 10 ms budget. **Retry:** The same signature is accepted once. **Idempotency:** One market account per id hash.

**Versioning:** Create instruction per family. **Compatibility:** A new family is a new instruction and a revision.

## ICD-005: IX-005 Open the pool

**Provider:** Reviewer wallet. **Consumer:** SUB-RSK. **Owner:** SUB-RSK. **Version:** 1.0.0.

**Purpose:** Open the single pool with the trading market.

**Protocol:** Solana `open_book`. **Transport:** Settlement chain. **Pattern:** Command. IX-020 is read in the same transaction.

**Request Schema:** Market account. Listing text is not a field. Density is not read.

**Response Schema:** Risk book or an error.

**Event Schema:** PoolOpened.

**Authentication:** The create signer. **Authorization:** The market must already exist.

**Error Handling:** `BadSize`, `BadClock`.

**Timeout:** Settlement-chain confirmation. **Retry:** One signature does not open two pools. **Idempotency:** One book per market.

**Versioning:** Instruction name `open_book`. **Compatibility:** A second pool layer is incompatible.

## ICD-006: IX-006 Signed buy

**Provider:** Trader. **Consumer:** SUB-TRD. **Owner:** SUB-TRD. **Version:** 1.0.0.

**Purpose:** Fill a named outcome set.

**Protocol:** Signed transaction, base64 at the gateway. **Transport:** Fast path via the gateway. **Pattern:** Command.

**Request Schema:** Outcome set, size, nonce, signature. The program prices with its own math. The preview is not an input.

**Response Schema:** Receipt or a program error.

**Event Schema:** FillReceipted.

**Authentication:** Owner or trading session. **Authorization:** Buys only for a session.

**Error Handling:** `Closed`, `NonceReplay`, `SellsClosed` if the instruction is a sell. No density write on error.

**Timeout:** The fill budget is SYS-NFR-001. No other numeric timeout. **Retry:** The same signed transaction may be resubmitted. **Idempotency:** The next nonce. An old nonce does not apply twice. A confirmed gateway receipt for that nonce is returned as stored.

**Versioning:** `buy_set` and `buy_skellam_set`. **Compatibility:** Accepting a sell as a fill is incompatible.

## ICD-007: IX-007 Fill debit

**Provider:** SUB-TRD. **Consumer:** SUB-CUS. **Owner:** SUB-CUS. **Version:** 1.0.1.

**Purpose:** Debit cost and fee for a fill.

**Protocol:** Cross-program call `credit_trade` or `credit_er_trade`. **Transport:** Inside the buy transaction. **Pattern:** Command.

**Request Schema:** `cost` u64, `fee` u64, payer vault.

**Response Schema:** The payer's USDC decreases by cost and fee, or the whole buy aborts and no balance moves.

**Event Schema:** None separate from the buy.

**Authentication:** Vault authority PDA. **Authorization:** The payer named by the buy.

**Error Handling:** `InsufficientVault` aborts the buy. Custody does not reprice.

**Timeout:** The buy's timeout. **Retry:** The buy's nonce. **Idempotency:** The debit is not a credit to the payer.

**Versioning:** Argument order cost, fee. **Compatibility:** A client-supplied price is incompatible.

## ICD-008: IX-008 Quote

**Provider:** Risk LP. **Consumer:** SUB-RSK. **Owner:** SUB-RSK. **Version:** 1.0.0.

**Purpose:** Join the pool.

**Protocol:** Solana `quote`. **Transport:** Settlement chain. **Pattern:** Command. IX-020 is read in the same transaction.

**Request Schema:** Premium, size, market id. Rank is not an input.

**Response Schema:** Quote account or `BookFull` or `Locked`.

**Event Schema:** QuoteJoined or QuoteRejected.

**Authentication:** LP signature. **Authorization:** Not a trading session.

**Error Handling:** No reserve on rejection.

**Timeout:** Settlement-chain confirmation. **Retry:** One signature does not add two quotes. **Idempotency:** One quote account per signature.

**Versioning:** Layer id must be 0. **Compatibility:** An attachment tower is incompatible.

## ICD-009: IX-009 Lock collateral

**Provider:** SUB-RSK. **Consumer:** SUB-CUS. **Owner:** SUB-CUS. **Version:** 1.0.1.

**Purpose:** Lock the quote capacity.

**Protocol:** CPI `reserve`. **Transport:** Inside `quote`. **Pattern:** Command.

**Request Schema:** Amount u64 and the LP user vault. The market id is the quote's market.

**Response Schema:** `reserved` increased, or the quote aborts.

**Event Schema:** Locked.

**Authentication:** Vault authority PDA. **Authorization:** That LP.

**Error Handling:** Insufficient available aborts the quote. No cross-market credit.

**Timeout:** The quote's timeout. **Retry:** A rejected quote adds no lock. **Idempotency:** One reserve per quote account.

**Versioning:** Amount is capacity. **Compatibility:** Locking a second market's vault is incompatible.

## ICD-010: IX-010 Close

**Provider:** Keeper or a late buy. **Consumer:** SUB-TRD. **Owner:** SUB-TRD. **Version:** 1.0.0.

**Purpose:** The close time is the rule. The keeper is a submitter only.

**Protocol:** Clock compare inside the buy, or a close instruction that does not outrank the clock. **Transport:** Solana. **Pattern:** Command.

**Request Schema:** The market's `close_ts`. Keeper success is not a field.

**Response Schema:** Frozen book, or `Closed` on a late buy.

**Event Schema:** TradingClosed.

**Authentication:** None beyond the buy's signer for a late buy. **Authorization:** The clock.

**Error Handling:** A buy at or after close does not change density.

**Timeout:** Settlement-chain confirmation when the transaction is on that chain. Not the fill budget once the book has left the fast path. **Retry:** The same signed transaction may be resubmitted and is accepted once. **Idempotency:** Close does not depend on a unique keeper success bit.

**Versioning:** `close_ts`. **Compatibility:** Treating keeper success as the close rule is incompatible.

## ICD-011: IX-011 Committee case

**Provider:** Committee member. **Consumer:** SUB-RES. **Owner:** SUB-RES. **Version:** 1.0.0.

**Purpose:** Submit, challenge, or vote.

**Protocol:** Solana. **Transport:** Settlement chain. **Pattern:** Command.

**Request Schema:** Outcome, evidence hash, or a vote boolean. Density is not an input.

**Response Schema:** Case update or `BadPhase`.

**Event Schema:** OutcomeSubmitted, Challenged, Voted.

**Authentication:** Committee member. **Authorization:** Window and bond.

**Error Handling:** Machine errors abort.

**Timeout:** Settlement-chain confirmation. **Retry:** The same signature once. **Idempotency:** One vote account per member.

**Versioning:** Outcome encoding. **Compatibility:** An oracle signature is incompatible.

## ICD-012: IX-012 Platform finish

**Provider:** Platform key. **Consumer:** SUB-RES. **Owner:** SUB-RES. **Version:** 1.0.0.

**Purpose:** Write or void after the deadline.

**Protocol:** `admin_submit_result` or `admin_void_resolution`. **Transport:** Settlement chain. **Pattern:** Command.

**Request Schema:** Platform signature. Outcome on the write path. Bond handling cites BR-015 and is not a copied schedule.

**Response Schema:** Finalized or Voided.

**Event Schema:** RatePublished is not this instruction. Voided or the waiting handoff is.

**Authentication:** `signer == market.platform`. **Authorization:** The grace window.

**Error Handling:** `NotAdmin`, `AwaitingAdmin`.

**Timeout:** Settlement-chain confirmation. **Retry:** A second open is not created. **Idempotency:** Terminal phases reject further events.

**Versioning:** Instruction names. **Compatibility:** A committee key on this edge is incompatible.

## ICD-013: IX-013 Settlement movement

**Provider:** SUB-RES. **Consumer:** SUB-CUS. **Owner:** SUB-CUS. **Version:** 1.0.1.

**Purpose:** Apply the published rate, refund cost paid, or move surplus.

**Protocol:** Vault instructions. **Transport:** Settlement chain. **Pattern:** Command.

**Request Schema:** The case phase and the position. The client does not send a rate. BR-008 and BR-011 remain the authorities.

**Response Schema:** USDC movement, or no movement.

**Event Schema:** WinnerPaid, CostRefunded, SurplusMoved.

**Authentication:** As the vault instruction requires. **Authorization:** The case gate.

**Error Handling:** `NotFinalized`, `AlreadyClaimed`. ALG-CUS-006 forbids a recovery rate on the refund.

**Timeout:** Not the fill budget. **Retry:** A position claim pays once. **Idempotency:** The claim account.

**Versioning:** `rho_raw` on the board for the winner path only. **Compatibility:** A per-ticket rate is incompatible.

## ICD-014: IX-014 Account change

**Provider:** Chain. **Consumer:** SUB-READ. **Owner:** SUB-READ. **Version:** 1.0.0.

**Purpose:** Translate accounts into projection rows.

**Protocol:** Account bytes. **Transport:** RPC read. **Pattern:** Anti-corruption.

**Request Schema:** Account data and slot.

**Response Schema:** A projection row. Chain types become query types.

**Event Schema:** ProjectionUpdated.

**Authentication:** None. **Authorization:** Read.

**Error Handling:** An undecodable account does not delete a receipt.

**Timeout:** No product timeout. Lag is visible. **Retry:** The indexer may read again. Rebuild is SYS-OP-002. **Idempotency:** The same account slot replaces the row. It does not append a second ledger.

**Versioning:** The projection columns in DB-CPM-001. **Compatibility:** Writing USDC from the indexer is incompatible.

## ICD-015: IX-015 Listing display

**Provider:** SUB-CAT. **Consumer:** SUB-READ. **Owner:** SUB-CAT. **Version:** 1.0.0.

**Purpose:** Canonical fields for a card.

**Protocol:** In-process read. **Transport:** Function call. **Pattern:** Conformist to canonical fields.

**Request Schema:** Market id.

**Response Schema:** Canonical English, optional locale, optional cover.

**Event Schema:** None.

**Authentication:** None. **Authorization:** Hide is IX-018, applied before display.

**Error Handling:** A missing listing omits the card text. It does not invent English.

**Timeout:** Inside the HTTP read. **Retry:** The next read. **Idempotency:** Read.

**Versioning:** Listing columns. **Compatibility:** Locale entering a chain account is incompatible.

## ICD-016: IX-016 Inbox

**Provider:** SUB-TRD or SUB-RES. **Consumer:** SUB-NTF. **Owner:** SUB-NTF. **Version:** 1.0.1.

**Purpose:** One alert.

**Protocol:** `Event` JSON. **Transport:** In-process file append. **Pattern:** Translated record.

**Request Schema:** `ts` i64, `kind` string, `market` string.

**Response Schema:** One JSON line.

**Event Schema:** The line is the event. Balances and density are dropped. The heartbeat file is not written.

**Authentication:** Local process. **Authorization:** None inside the crate.

**Error Handling:** A failed append is not a retried trade.

**Timeout:** Local write. **Retry:** The next lifecycle signal may append another alert. **Idempotency:** A repeated signal appends another alert. It does not replace the heartbeat.

**Versioning:** The three field names. **Compatibility:** An amount field is incompatible.

## ICD-017: IX-017 Read model query

**Provider:** Web client. **Consumer:** SUB-READ. **Owner:** SUB-READ. **Version:** 1.0.1.

**Purpose:** Portfolio, coverage, operations.

**Protocol:** HTTPS and WebSocket. **Transport:** Market API. **Pattern:** Read.

**Request Schema:** Public key or market id.

**Response Schema:** Positions, vault view, ops figures, lag. A stale row carries lag and is not a receipt. Ops figures include the IX-024 heartbeat.

**Event Schema:** WebSocket projection frames.

**Authentication:** None. **Authorization:** No withdraw.

**Error Handling:** 503 until a projection exists.

**Timeout:** No product numeric HTTP timeout. **Retry:** The client may read again. **Idempotency:** Read.

**Versioning:** API-CPM-001 `/v1`. **Compatibility:** A write action on `/v1/ops/status` is incompatible.

## ICD-018: IX-018 Country header

**Provider:** Edge. **Consumer:** SUB-CAT. **Owner:** SUB-CAT. **Version:** 1.0.0.

**Purpose:** Region classification.

**Protocol:** HTTP header. **Transport:** The listing read. **Pattern:** Input.

**Request Schema:** `cf-ipcountry`, `x-app-country`, or `x-country`. Empty and `xx` are ignored.

**Response Schema:** Hide or show. Unclassified is allow, except `GEOIP_FAIL_CLOSED=1` on a non-empty block list, which classifies the request as `__UNKNOWN__` and hides it.

**Event Schema:** None.

**Authentication:** None. **Authorization:** None.

**Error Handling:** Hide does not delete the row.

**Timeout:** The HTTP read. **Retry:** The next request. **Idempotency:** Read.

**Versioning:** Header names. **Compatibility:** An empty block list that hides is incompatible.

## ICD-019: IX-019 Evidence bytes

**Provider:** Committee. **Consumer:** SUB-RES. **Owner:** SUB-RES. The hash is part of the case. The bytes are not a listing. **Version:** 1.0.0.

**Purpose:** Attach evidence.

**Protocol:** HTTPS. **Transport:** `POST /v1/markets/{market}/evidence`. **Pattern:** Command then hash.

**Request Schema:** Raw bytes and a market id.

**Response Schema:** Hash. The case may store the hash. The bytes are not a recovery rate.

**Event Schema:** None.

**Authentication:** None at HTTP. **Authorization:** The hash does not by itself submit an outcome.

**Error Handling:** A missing market id does not create a case.

**Timeout:** No product numeric timeout. **Retry:** The same bytes yield the same hash. **Idempotency:** The hash.

**Versioning:** Hash algorithm as implemented by the route. **Compatibility:** Treating the blob as the outcome is incompatible.

## ICD-020: IX-020 Close time read

**Provider:** SUB-TRD. **Consumer:** SUB-RSK. **Owner:** SUB-TRD. **Version:** 1.0.0.

**Purpose:** The trading account's clock.

**Protocol:** Solana account read. **Transport:** Inside `open_book` or `quote`. **Pattern:** Customer-supplier.

**Request Schema:** Market account fields `market` id, `close_ts`, `risk_lock_ts`.

**Response Schema:** The instruction proceeds, or the quote is rejected. Risk does not copy density, positions, or listing text, and it does not store a second close time.

**Event Schema:** None.

**Authentication:** The outer instruction's signer. **Authorization:** The account key must be the market.

**Error Handling:** `Locked` when `now` is at or after either timestamp.

**Timeout:** The risk instruction's timeout. IX-020 has none of its own. **Retry:** The read writes nothing. **Idempotency:** The read does not write a close time.

**Versioning:** Those three fields. **Compatibility:** A stored copy of `close_ts` on the risk book is incompatible.

## ICD-021: IX-021 Comment

**Provider:** Commenter wallet. **Consumer:** SUB-CAT. **Owner:** SUB-CAT. **Version:** 1.0.1.

**Purpose:** Post display text.

**Protocol:** JSON. **Transport:** `POST /v1/markets/{market}/comments`. **Pattern:** Command. IX-022 runs first.

**Request Schema:** Market id, author public key, body.

**Response Schema:** The stored comment, or a refusal.

**Event Schema:** CommentAdded. Not an application.

**Authentication:** Author string. **Authorization:** The market id must be indexed.

**Error Handling:** 404. No insert.

**Timeout:** No product numeric timeout. **Retry:** A second post is a second comment. **Idempotency:** No product idempotency key.

**Versioning:** `author` and `body`. **Compatibility:** A balance field is incompatible.

## ICD-022: IX-022 Liveness

**Provider:** SUB-READ. **Consumer:** SUB-CAT. **Owner:** SUB-READ. **Version:** 1.0.0.

**Purpose:** Whether the market id is indexed.

**Protocol:** In-process read. **Transport:** Inside IX-021. **Pattern:** Anti-corruption.

**Request Schema:** Market id.

**Response Schema:** Present or absent. Density, balances, coverage, and listing prose are not copied.

**Event Schema:** None.

**Authentication:** None. **Authorization:** None.

**Error Handling:** Absent refuses the comment.

**Timeout:** The comment request. **Retry:** The caller may post again after the projection contains the market. The read writes nothing. **Idempotency:** The read does not create a market.

**Versioning:** Presence of the projection key. **Compatibility:** Copying `beta` into the comment is incompatible.

## ICD-023: IX-023 Case open read

**Provider:** SUB-TRD. **Consumer:** SUB-RES. **Owner:** SUB-TRD. **Version:** 1.0.0.

**Purpose:** Market id, outcome domain, and report window.

**Protocol:** Solana account read. **Transport:** Inside resolution `open`. **Pattern:** Anti-corruption.

**Request Schema:** Market id, outcome domain, report window from the trading account.

**Response Schema:** Case opened or rejected. Density, positions, and fees are not copied.

**Event Schema:** None beyond the case account.

**Authentication:** The opener. **Authorization:** One case per market.

**Error Handling:** A mismatch rejects `open`.

**Timeout:** Settlement-chain confirmation. **Retry:** A second open does not create a second rate. **Idempotency:** One case.

**Versioning:** Those trading fields. **Compatibility:** Copying density onto the case is incompatible.

## ICD-024: IX-024 Heartbeat read

**Provider:** SUB-NTF. **Consumer:** SUB-READ. **Owner:** SUB-NTF. **Version:** 1.0.0.

**Purpose:** The current heartbeat.

**Protocol:** JSON file. **Transport:** In-process read. **Pattern:** Anti-corruption.

**Request Schema:** None. The path is configuration.

**Response Schema:** `slot`, `ts`, `last`, `market`, `ok`, or absent. The inbox record is not imported. Absence is not healthy.

**Event Schema:** None. The read does not append.

**Authentication:** None. **Authorization:** Read.

**Error Handling:** A missing file is absence, not a zero balance.

**Timeout:** The operations request. **Retry:** The next read. The read writes nothing. **Idempotency:** A repeated read returns the current file.

**Versioning:** The five field names. **Compatibility:** Adding a balance is incompatible.

## ICD-025: IX-025 Keeper checkpoint

**Provider:** Keeper, CMP-CLI, ACT-007. **Consumer:** SUB-TRD. **Owner:** SUB-TRD. **Version:** 1.0.1.

**Purpose:** Record a delegated book. Not a fill. Not a close. Not a session command.

**Protocol:** Solana `commit_book`. **Transport:** Settlement chain, submitted by the keeper. **Pattern:** Command.

**Request Schema:** Delegated market, the trades root, and the signature of the deployed keeper key. A market creator or a committee member is not the signer unless that same key is the deployed keeper key.

**Response Schema:** `trades_root` and `commit_ts` updated, or a refusal and no record. Positions, close time, density, and USDC are unchanged.

**Event Schema:** KeeperCheckpointRecorded. An inbox kind `commit` may follow and is not this record.

**Authentication:** The deployed keeper key of ACT-007. **Authorization:** A trading session and the operations screen are not accepted signers. A creator or a committee member is not accepted merely for that role.

**Error Handling:** `NotDelegated`, `NotResolver`.

**Timeout:** Settlement-chain confirmation. Not the fill budget. **Retry:** The same signed transaction may be resubmitted and is accepted once. **Idempotency:** A repeated checkpoint still creates no position and moves no USDC. It does not close the book and it is not a second fill.

**Versioning:** Instruction `commit_book`. **Compatibility:** Using this instruction as a receipt is incompatible.

# 4. Sequence Diagrams

```mermaid
sequenceDiagram
    participant Trader
    participant Gateway
    participant Book as MarketBook
    participant Vault as UserVault
    Trader->>Gateway: IX-006 signed buy
    Gateway->>Book: forward bytes
    Book->>Vault: IX-007 cost and fee
    Book-->>Gateway: receipt or error
```

```mermaid
sequenceDiagram
    participant Keeper
    participant Book as MarketBook
    participant Ntf as Heartbeat
    Keeper->>Book: IX-025 commit_book
    Book-->>Keeper: trades_root updated, no USDC
    Keeper->>Ntf: IX-016 kind commit
```

The second sequence does not define a fill. The receipt in the first sequence does not wait for the second.

# 5. Failure Scenarios

| Scenario | Result |
|---|---|
| Sell submitted on IX-006's transport | `SellsClosed`. No IX-007. |
| Quote at or after the IX-020 clock | `Locked`. No IX-009. |
| Checkpoint of a book that is not delegated | `NotDelegated`. No inbox is required for the refusal. |
| Comment when IX-022 is absent | No IX-021 insert. |
| Heartbeat file missing | IX-024 returns absent. IX-017 shows not healthy. |

# 6. Security Requirements

Chain edges require the signature named in each definition. HTTP edges that change catalog state use SEC-004 where a reviewer is required. IX-001's JWT is not a legal signer of IX-004, IX-006, IX-008, IX-011, IX-012, or IX-025. IX-017 cannot carry a withdraw.

# 7. Interface Change Management

A change to a request field, a response field, an error that callers match, or an idempotency rule is a revision of this document and of the provider SDS. The IX identifier stays. A new interaction needs a new IX in SYS-INT-CPM-001 before it is added here. Deleted identifiers are not reused.
