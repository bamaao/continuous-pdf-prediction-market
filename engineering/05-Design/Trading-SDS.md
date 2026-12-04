# Trading Software Design Specification

**Document ID:** SUB-SDS-TRD
**Version:** 1.0.3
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
| 1.0.0 | 2026-12-04 | Software Designer | Market book, session, receipt, and keeper checkpoint from SUB-SRS-TRD. |
| 1.0.1 | 2026-12-04 | Software Designer | ALG-TRD-003 accepts the keeper signature. The creator-or-member check is OI-SDS-003, not the rule. |
| 1.0.2 | 2026-12-04 | Software Designer | Closed OI-SDS-002 and OI-SDS-003 in the builder and in `commit_book`. Added TRD-CMP-002 and TRD-CMP-003. |
| 1.0.3 | 2026-12-04 | Software Designer | Related-document pins updated. A-G5-008. |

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
| SUB-ARCH-TRD | Trading Architecture | 1.0.4 |
| SUB-SRS-TRD | Trading SRS | 1.0.2 |
| API-CPM-001 | API Specification | 1.0.2 |
| ICD-CPM-001 | Interface Control Document | 1.0.3 |
| DB-CPM-001 | Database Design Specification | 1.0.2 |
| SEC-CPM-001 | Security Specification | 1.0.4 |
| SUB-SDS-CUS | Custody Software Design Specification | 1.0.2 |

# 1. Introduction

## 1.1 Purpose

Define how Trading creates a book, prices a buy, rejects a sell, receipts a fill, and records a keeper checkpoint.

## 1.2 Scope

`programs/market`, the trading gateway, and the session accounts. The query credential, the recovery rate, and listing prose are out of scope.

## 1.3 References

SUB-ARCH-TRD §5.1. IX-004, IX-006, IX-007, IX-010, IX-025. BR-002, BR-003, BR-004, BR-005, BR-006, BR-023 are cited and not copied.

# 2. Design Overview

## 2.1 Design Objectives

One family for the life of the market. The receipt defines the fill. A sell changes nothing. A keeper checkpoint records a delegated book and does not define a fill.

## 2.2 Design Principles

The program owns the rules. The gateway forwards signed bytes and holds no key. Domain pricing is `crates/math`. Application instructions orchestrate accounts and CPI.

## 2.3 Architecture Constraints

Custody accounts stay on the settlement chain. The debit crosses by CPI. The checkpoint is `commit_book`, not close, and not a session command.

# 3. Software Structure

## 3.1 Package Structure

| Path | Role |
|---|---|
| `programs/market/src/lib.rs` | Instructions |
| `programs/market/src/state.rs` | Market, session, protocol accounts |
| `programs/market/src/session.rs` | Nonce and session checks |
| `programs/market/src/mask.rs` | Outcome-set mask |
| `crates/math` | Density pricing |
| `crates/services/gateway` | Forwarder and receipt files |
| `crates/cli` | Keeper submission of `commit_book` |

## 3.2 Module Structure

`require_buy`, `require_next`, and the math crate are domain services. `fill` and `commit_book` are application services. The gateway is a delivery adapter.

## 3.3 Component Structure

TRD-CMP-001 market program. TRD-CMP-002 fast-path delegation. TRD-CMP-003 nonce guard. TRD-CMP-004 gateway.

## 3.4 Dependency Structure

Create consumes catalog parameters only as IX-004 fields. Buy consumes vault CPI IX-007. Checkpoint consumes the keeper signature and the journal root. It does not consume a session.

# 4. Detailed Component Design

## 4.1 Component Inventory

TRD-CMP-001 through TRD-CMP-004.

## 4.2 Component Responsibilities

### TRD-CMP-001: Market program

**Purpose:** The book, the session, and the checkpoint instruction.

**Responsibilities:** Lock the family. Price buys. Reject sells. Stop at `close_ts`. Accept `commit_book` only for a delegated book.

**Inputs:** Signed instructions and account bytes.

**Outputs:** Account updates or a `MarketError`.

**Dependencies:** Math crate, vault CPI, session token when a session signs.

**Public Interfaces:** Create-by-family, `buy_set`, `buy_skellam_set`, `sell_set`, `sell_skellam_set`, wide-fill instructions, session instructions, `commit_book`.

**Internal Processing:** ALG-TRD-001, ALG-TRD-002, ALG-TRD-003.

**Data Access:** `Market`, grid shards, session, nonce, position. DB-CPM-001.

**State Management:** §5.8.

**Error Handling:** §8. A sell returns `SellsClosed` before later fill steps.

**Security Considerations:** SEC-005. Session buys are the only session commands.

**Related SRS Requirements:** TRD-SRS-FR-001 through TRD-SRS-FR-015 except the receipt file, which is TRD-CMP-004.

**Related Test Cases:** The TC-TRD set in §14.

### TRD-CMP-004: Gateway

**Purpose:** Forward a signed buy and store the receipt.

**Responsibilities:** Reject secret fields. Rate-limit. Submit the bytes. Store a durable receipt keyed by owner, market, and nonce. Hold no key.

**Inputs:** API-TRD-001 body.

**Outputs:** API-TRD-002 receipt.

**Dependencies:** Fast-path RPC. Optional append into the read-model journal. That append does not make the gateway the journal owner.

**Public Interfaces:** `POST /v1/submit`, `GET /v1/receipt`.

**Internal Processing:** If a confirmed receipt exists for the key, return it. Otherwise submit once.

**Data Access:** Receipt directory.

**State Management:** Pending, then confirmed or error.

**Error Handling:** 400 for secrets, empty identity, or unsigned bytes. 429 when the owner exceeds 20 requests in 10 seconds.

**Security Considerations:** `holds_keys` is false. SEC-005.

**Related SRS Requirements:** TRD-SRS-FR-010, TRD-SRS-FR-011, TRD-SRS-IF-003, TRD-SRS-IF-005.

**Related Test Cases:** TC-TRD-FR-010, TC-TRD-FR-011, TC-TRD-IF-003, TC-TRD-IF-005.

### TRD-CMP-002: Fast-path delegation

**Purpose:** Move a trading book to the fast path and back.

**Responsibilities:** `delegate_book` sets `delegated` after the creator or a live committee member signs. `undelegate_book` clears it after halt or `close_ts`. Neither instruction is the keeper checkpoint.

**Inputs:** Signed delegate or undelegate, and the market account.

**Outputs:** `delegated` true or false. No receipt and no USDC movement.

**Dependencies:** MagicBlock when that program is executable. The keeper key is not an input.

**Public Interfaces:** Delegate and undelegate instructions.

**Internal Processing:** `require_book_keys`, then the delegation flag.

**Data Access:** The market account.

**State Management:** Trading stays open across delegation. Close remains the clock.

**Error Handling:** `NotTrading`, `AlreadyDelegated`, `NotDelegated`, `StillOpen`.

**Security Considerations:** A trading session is not a delegate signer. SEC-005.

**Related SRS Requirements:** TRD-SRS-FR-008, TRD-SRS-FR-015.

**Related Test Cases:** TC-TRD-FR-008, TC-TRD-FR-015.

### TRD-CMP-003: Nonce guard

**Purpose:** One fill per nonce.

**Responsibilities:** `require_next` accepts only the next nonce and advances it on a receipted buy. A rejected sell does not advance it.

**Inputs:** The fill nonce account and the nonce on the buy.

**Outputs:** The next nonce, or an error and an unchanged nonce.

**Dependencies:** ALG-TRD-001 step 4 and the failure condition for an old nonce.

**Public Interfaces:** The buy instructions.

**Internal Processing:** Compare, then advance only after the buy is accepted.

**Data Access:** The nonce account on the market.

**State Management:** The nonce is part of MarketBook. It is not a second book.

**Error Handling:** An old nonce does not apply twice.

**Security Considerations:** The gateway cannot choose a nonce the signer did not include.

**Related SRS Requirements:** TRD-SRS-FR-005, TRD-SRS-FR-010.

**Related Test Cases:** TC-TRD-FR-005, TC-TRD-FR-010.

## 4.3 Component Interfaces

IX-006 is the signed buy through the gateway. IX-007 is the vault debit of cost and fee. IX-010 is the close-time check inside the buy, and the close path. IX-025 is `commit_book`. IX-004 is create-by-family after catalog approval.

## 4.4 Processing Logic

### ALG-TRD-001: Buy fill

**Purpose:** TRD-SRS-FR-005, TRD-SRS-FR-006, TRD-SRS-FR-009, TRD-SRS-FR-010.

**Inputs:** Set mask or Skellam ticket, quantity, nonce, trader, owner, session if any.

**Outputs:** A receipted fill, or an error and no density change.

**Preconditions:** Status is trading. `now < close_ts`. No wide fill is active. The nonce is the next nonce.

**Algorithm:**

1. `require_buy(true)`. A false flag never reaches pricing.
2. Require a whole share. Face of an ordinary hitting share is 1 under BR-005. This step does not restate a second face rule.
3. Require trading status and `now < close_ts`. Otherwise `NotTrading` or `Closed`.
4. Check the trader: the owner, or a live session whose authority matches and whose remaining budget covers the debit. Session commands are buys only.
5. Price from the current density with `crates/math`. The next buy of a set is at least as dear as the previous one because the density already includes the earlier fill. BR-004 is the rule. The math crate is the implementation.
6. Do not reject a payable buy because theoretical maximum liability is large. That comparison is not a require on this path.
7. CPI IX-007 for the cost and the fee. Custody does not reprice.
8. Update density, position cost paid, and nonce. The gateway receipt, not `commit_ts`, defines the fill.

**Complexity:** One transaction across the book, the nonce, the position, and the debit.

**Failure Conditions:** Any require or CPI error aborts. An old nonce does not apply twice.

**Security Considerations:** The gateway cannot invent a signature.

**Test Requirements:** TC-TRD-FR-005, TC-TRD-FR-006, TC-TRD-FR-009, TC-TRD-NFR-001.

Wide fills (`wide_begin`, `wide_accum`, `wide_apply`, `wide_finish`) are the same buy when the mask spans too many shards for one transaction. Each entry calls `require_buy` before mutation.

### ALG-TRD-002: Reject a sell

**Purpose:** TRD-SRS-FR-007.

**Inputs:** `sell_set` or `sell_skellam_set`, or a wide entry with `is_buy` false.

**Outputs:** `MarketError::SellsClosed`. No account change.

**Preconditions:** None. The reject happens before status and nonce updates.

**Algorithm:**

1. Call `require_buy(false)`.
2. Return `SellsClosed`.
3. Do not debit, do not write density, do not advance the nonce.

**Complexity:** One compare.

**Failure Conditions:** The error is the specified result.

**Security Considerations:** A session cannot sell either.

**Test Requirements:** TC-TRD-FR-007.

### ALG-TRD-003: Keeper checkpoint

**Purpose:** TRD-SRS-FR-015 and TRD-SRS-IF-006.

**Inputs:** Delegated market account, trades root, signer.

**Outputs:** `trades_root` and `commit_ts` updated, and a settlement-chain commit of that account. Or `NotDelegated` / `NotResolver` and no write.

**Preconditions:** `market.delegated` is true.

**Algorithm:**

1. Accept the signer only when it is the deployed keeper key of ACT-007, submitted by CMP-CLI. Refuse a trading session. Refuse an operations-screen request. Do not accept a signer merely because that key is the market creator or a committee member. The keeper is not part of the aggregate.
2. Require `delegated`. Otherwise `NotDelegated`.
3. Set `trades_root` and `commit_ts`. Do not change positions, `close_ts`, density, or status.
4. Commit the market account through the fast-path commit. Do not CPI the vault. The instruction writes no USDC movement.
5. A repeated checkpoint still creates no position and moves no USDC.
6. This commit is not a receipt. ALG-TRD-001 remains the definition of a fill.
7. The operations screen has no route that submits this instruction.

**Complexity:** One settlement-chain transaction. It is not on the 10 ms fill budget.

**Failure Conditions:** Not delegated. The signer is not the keeper. A trading session or an operations-screen request. No partial book write.

**Security Considerations:** SEC-005. The operations screen stays read-only in SUB-SDS-READ.

**Test Requirements:** TC-TRD-FR-015, TC-TRD-IF-006.

### ALG-TRD-004: Grid size

**Purpose:** TRD-SRS-NFR-002.

**Inputs:** Requested grid `n` and family.

**Outputs:** A create that uses 256 when the caller omits `n` for an interval family, or a rejection when `n` is below 32. 512 and 1024 remain accepted. 8 is not a default.

**Preconditions:** The family is gaussian or lognormal. Skellam uses `FOOTBALL_N` 121. Bernoulli uses 2. Those families are not the interval grid rule.

**Algorithm:**

1. If `n` is omitted, use 256.
2. If `n` is below 32, reject the create. Do not warn by silently building an 8-wide grid.
3. Accept 256, 512, and 1024. `MAX_N` is 1024.

**Complexity:** One check in the create builder before the transaction is signed.

**Failure Conditions:** A rejected size builds no transaction.

**Security Considerations:** None.

**Test Requirements:** TC-TRD-NFR-002.

# 5. Domain and Business Logic Design

## 5.1 Domain Model

MarketBook and TradingSession. A position is an entity updated in the buy transaction. SUB-ARCH-TRD §5.2.

## 5.2 Aggregates

### AGG-TRD-001: MarketBook

**Consistency Boundary:** One market's family, density, and the effect of one fill. The checkpoint write is a separate commit that does not include a fill.

**Ubiquitous Language Terms:** Market book. Receipt. Keeper checkpoint. Outcome set. Rejected sell. Trading close. Soft solvency.

**Entities:** Position: set and cost paid.

**Value Objects:** Family, grid size, close time, nonce, outcome set.

**Invariants:** Family immutable. Sell changes nothing. At and after close, buys fail and density is frozen. A payable buy is not rejected for theoretical maximum liability. A keeper checkpoint records a delegated book and does not create a fill, freeze the density, close trading, or move USDC.

**Domain Events:** MarketCreated, FillReceipted, SellRejected, TradingClosed, KeeperCheckpointRecorded.

**Repository Contract:** Market PDA, grid shards, position PDA, nonce account. Receipt files are the gateway store of FillReceipted. They are not `trades_root`.

**Related SRS Requirements:** TRD-SRS-FR-002 through TRD-SRS-FR-015.

### AGG-TRD-002: TradingSession

**Consistency Boundary:** One session account.

**Ubiquitous Language Terms:** Trading session. Not the query credential.

**Entities:** The session account.

**Value Objects:** Remaining budget, expiry, allowed instruction set.

**Invariants:** Buys only, within budget and term. Revoke stops further session buys. Disconnect of a query credential is invisible. The session cannot submit a keeper checkpoint.

**Domain Events:** SessionRevoked.

**Repository Contract:** Session PDA. `open_session`, `renew_session`, `revoke_session`.

**Related SRS Requirements:** TRD-SRS-FR-001, TRD-SRS-IF-001.

## 5.3 Entities and Value Objects

`Market.family` is immutable after create. `Market.delegated` gates L1 fills. `trades_root` and `commit_ts` are checkpoint fields. The comment on `trades_root` in the account states that it is not whether a fill exists.

## 5.4 Domain Services

`require_buy`. `require_next` on the nonce. Density pricing in `crates/math`. Mask checks in `mask.rs`. These do not choose a recovery rate.

## 5.5 Application Services

`fill`, the create-by-family instructions, `commit_book`, and the session instructions. The gateway submit handler. The keeper loop that calls `commit_book` is an application service of CMP-CLI. It holds no aggregate.

## 5.6 Domain Events

FillReceipted is the gateway receipt plus the density update. KeeperCheckpointRecorded is `commit_book`. SellRejected is the error and an unchanged account. TradingClosed is `now >= close_ts`, not a successful keeper call.

## 5.7 Business Invariants

BR-002, BR-003, BR-004, BR-005, BR-006, BR-023. The grid rule is ALG-TRD-004 and TRD-SRS-NFR-002.

## 5.8 State Machines

```mermaid
stateDiagram-v2
    [*] --> NotLive
    NotLive --> TradingOpen: signed create
    TradingOpen --> TradingClosed: close time
    TradingClosed --> TradingClosed: late buy rejected
```

```mermaid
stateDiagram-v2
    [*] --> NoSession
    NoSession --> Live: wallet opens session
    Live --> Revoked: wallet revokes
```

Checkpoint does not appear as a transition. It does not leave TradingOpen.

## 5.9 Algorithms

ALG-TRD-001 through ALG-TRD-004.

| Requirement | Design |
|---|---|
| TRD-SRS-FR-001 | AGG-TRD-002. Open, renew, revoke. Buys only. |
| TRD-SRS-FR-002 | Create-by-family instructions. IX-004. |
| TRD-SRS-FR-003 | `family` is not an argument of buy or of `commit_book`. |
| TRD-SRS-FR-004 | Density update inside ALG-TRD-001. The rule is BR-003 and BR-004. |
| TRD-SRS-FR-005 | Whole share and BR-005. No commercial rule is added for the debit amounts beyond IX-007. |
| TRD-SRS-FR-006 | Step 5 of ALG-TRD-001. |
| TRD-SRS-FR-007 | ALG-TRD-002. |
| TRD-SRS-FR-008 | `now < close_ts` on the buy. Close is the clock, not the keeper's success. |
| TRD-SRS-FR-009 | Step 6. Soft solvency does not reject a payable buy. |
| TRD-SRS-FR-010 | Gateway receipt. `commit_ts` is not the receipt. |
| TRD-SRS-FR-011 | The receipt fields are public. Fills are not hidden behind the query credential. |
| TRD-SRS-FR-012 | One market account, one density. |
| TRD-SRS-FR-013 | The position stores the mask or the Skellam ticket the buyer named. |
| TRD-SRS-FR-014 | No coverage input on `fill`. |
| TRD-SRS-FR-015 | ALG-TRD-003. |
| TRD-SRS-IF-001 | Session instructions. |
| TRD-SRS-IF-002 | Create-by-family. |
| TRD-SRS-IF-003 | `buy_set` and `buy_skellam_set` via IX-006. |
| TRD-SRS-IF-004 | `sell_set` and `sell_skellam_set`. |
| TRD-SRS-IF-005 | Receipt file and `GET /v1/receipt`. |
| TRD-SRS-IF-006 | `commit_book`. IX-025. |
| TRD-SRS-NFR-001 | The fill budget is the fast-path class in SYS-NFR-001. The measurement excludes the person's network outside the path. Checkpoint and settlement-chain create are outside that budget. |
| TRD-SRS-NFR-002 | ALG-TRD-004. |

# 6. Data Design

## 6.1 Logical Data Model

AGG-TRD-001 and AGG-TRD-002.

## 6.2 Physical Data Model

Chain accounts in DB-CPM-001. Receipt files on the gateway. `trades_root` is a checkpoint of the journal chain and is not a second book.

## 6.3 Database Schema

No PostgreSQL table is owned here.

## 6.4 Indexes and Constraints

Nonce is a single next value. Position PDA is one set per owner per market. Family is fixed in the account body.

## 6.5 Data Access Strategy

A buy loads the book, the nonce, the position, the session if present, and the user vault. The checkpoint loads the market and the committee and does not load the user vault.

# 7. API and Interface Design

## 7.1 Internal APIs

`require_buy`, `require_next`, math pricing, `commit_book` client helper.

## 7.2 External APIs

API-TRD-001 and API-TRD-002. Chain instructions are the other external surface. Create may be built by `POST /v1/compose` and is still signed by the reviewer. Compose is a builder, not an authority.

## 7.3 Events

Domain events become account changes. IX-016 may carry kind `commit` or `close` and the market id. That record is not the checkpoint and not the density.

## 7.4 Serialization

Anchor for accounts. Gateway JSON uses base64 transaction bytes. Receipt JSON is status, signature, owner, market, nonce, and an optional error.

# 8. Error Handling

`SellsClosed`, `Closed`, `NotTrading`, `NonceReplay`, `NotDelegated`, `NotResolver`, `SessionUnauthorized`, `InsufficientVault`. Each failed buy or sell leaves density unchanged. A failed checkpoint leaves `trades_root` unchanged.

# 9. Security Design

SEC-005. Create, session changes, buys, and the checkpoint are chain signatures. The checkpoint signer is the deployed keeper key. The session cannot withdraw, create, lock risk, report, or checkpoint. The gateway holds no key.

# 10. Concurrency and Transaction Design

One buy is one transaction. The nonce serializes fills for that book. The checkpoint is a different transaction and does not share the nonce. Idempotency of a buy is the next-nonce rule plus the gateway returning an existing confirmed receipt for the same owner, market, and nonce.

# 11. Logging and Observability

The receipt file is the fill log. The heartbeat after a checkpoint is notification, not this aggregate. Gateway health reports `holds_keys: false`.

# 12. Configuration Management

Gateway RPC urls, receipt directory, rate limit 20 per 10 seconds, body limit 16 KiB. Keeper keypair path. None of these configs is a query JWT.

# 13. Deployment Considerations

`programs/market` on the settlement chain, delegated to the fast path for buys. Gateway and keeper are deployment units. SUB-ARCH-TRD §10.

# 14. Design Traceability

| Requirement | Design element | Test |
|---|---|---|
| TRD-SRS-FR-001 | AGG-TRD-002 | TC-TRD-FR-001 |
| TRD-SRS-FR-002 | IX-004 | TC-TRD-FR-002 |
| TRD-SRS-FR-003 | §5.3 | TC-TRD-FR-003 |
| TRD-SRS-FR-004 | ALG-TRD-001 step 5 | TC-TRD-FR-004 |
| TRD-SRS-FR-005 | ALG-TRD-001 | TC-TRD-FR-005 |
| TRD-SRS-FR-006 | ALG-TRD-001 step 5 | TC-TRD-FR-006 |
| TRD-SRS-FR-007 | ALG-TRD-002 | TC-TRD-FR-007 |
| TRD-SRS-FR-008 | ALG-TRD-001 step 3 | TC-TRD-FR-008 |
| TRD-SRS-FR-009 | ALG-TRD-001 step 6 | TC-TRD-FR-009 |
| TRD-SRS-FR-010 | TRD-CMP-004 | TC-TRD-FR-010 |
| TRD-SRS-FR-011 | §5.9 | TC-TRD-FR-011 |
| TRD-SRS-FR-012 | AGG-TRD-001 | TC-TRD-FR-012 |
| TRD-SRS-FR-013 | §5.9 | TC-TRD-FR-013 |
| TRD-SRS-FR-014 | §5.9 | TC-TRD-FR-014 |
| TRD-SRS-FR-015 | ALG-TRD-003 | TC-TRD-FR-015 |
| TRD-SRS-IF-001 | session instructions | TC-TRD-IF-001 |
| TRD-SRS-IF-002 | create instructions | TC-TRD-IF-002 |
| TRD-SRS-IF-003 | IX-006 | TC-TRD-IF-003 |
| TRD-SRS-IF-004 | ALG-TRD-002 | TC-TRD-IF-004 |
| TRD-SRS-IF-005 | API-TRD-002 | TC-TRD-IF-005 |
| TRD-SRS-IF-006 | IX-025 | TC-TRD-IF-006 |
| TRD-SRS-NFR-001 | §5.9 | TC-TRD-NFR-001 |
| TRD-SRS-NFR-002 | ALG-TRD-004 | TC-TRD-NFR-002 |

# 15. Open Issues

None. OI-SDS-002 is closed: `interval_n` defaults an omitted interval grid to 256 and rejects a grid below 32, including `interval_bounds`. The interval create instruction rejects `n` below 32. OI-SDS-003 is closed: `commit_book` calls `require_keeper` and accepts only `Protocol.keeper`. `require_book_keys` remains the check for halt, wide cancel before close, and delegate. It is not the checkpoint signer.
