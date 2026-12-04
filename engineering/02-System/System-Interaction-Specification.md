# System Interaction Specification

**Document ID:** SYS-INT-CPM-001
**Version:** 1.0.4
**Status:** Baselined
**Owner:** Integration Architect
**Author:** Integration Architect
**Reviewers:** Architecture Reviewer
**Created:** 2026-12-03
**Last Updated:** 2026-12-04

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-03 | Integration Architect | Cross-subsystem interactions for the eight contexts. Field-level API schemas stay in Phase 5. |
| 1.0.1 | 2026-12-03 | Integration Architect | Closed A-G2-005, A-G2-006, and A-G2-007. Added IX-020, IX-021, IX-022, and IX-023. IX-007 states the payer debit. IX-002 is an application only. |
| 1.0.2 | 2026-12-03 | Integration Architect | Closed A-G2-010 and F-001. Added IX-024 for the heartbeat read. IX-016 remains the inbox write. IX-023's sequence declares Trading. |
| 1.0.3 | 2026-12-03 | Integration Architect | Related-document pins follow the 1.0.3 correction set. No other statement changed. |
| 1.0.4 | 2026-12-03 | Integration Architect | Delta for B-G4-003. Added IX-025, the keeper checkpoint of a delegated book on Trading. IX-010 remains close. The 1.0.3 approval does not cover this delta. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | System Architect | Approved | 2026-12-04 |
| Technical Reviewer | Architecture Reviewer | Complete | 2026-12-04 |
| Approver | System Architect | Approved | 2026-12-04 |

The 1.0.3 approval covered the previous text. G4-CPM-001 1.6.0 approves IX-025. The approval does not change the interaction text and does not open a new version.

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| SYS-ARCH-CPM-001 | System Architecture Specification | 1.0.3 |
| SYS-DEC-CPM-001 | System Decomposition Specification | 1.0.3 |
| SYS-REQ-CPM-001 | System Requirements Specification | 1.0.3 |
| ADR-CPM-001 | Architecture Decision Records | 1.0.3 |

# 1. Introduction

This document specifies how subsystems collaborate. It is the interface inventory for Gate P5. A route or instruction listed here is an owned contract. The JSON schema of each HTTP body is deferred to Phase 5 so this phase does not invent a second payload beside the running routes.

# 2. Interaction Architecture

```mermaid
flowchart LR
    web["Web client"]
    acc["SUB-ACC"]
    cat["SUB-CAT"]
    read["SUB-READ"]
    gw["Gateway forwarder"]
    trd["SUB-TRD"]
    rsk["SUB-RSK"]
    cus["SUB-CUS"]
    res["SUB-RES"]
    ntf["SUB-NTF"]

    web --> acc
    web --> cat
    web --> read
    web --> gw
    gw --> trd
    cat --> trd
    cat --> rsk
    trd --> cus
    trd --> rsk
    rsk --> cus
    res --> cus
    trd --> res
    read --> cat
    trd --> read
    res --> read
    cus --> read
    rsk --> read
    cat --> read
    trd --> ntf
    res --> ntf
    ntf --> read
```

The gateway is not a subsystem. It sits on the path into SUB-TRD.

# 3. Communication Patterns

## 3.1 Synchronous Communication

HTTPS for catalog and query. Solana and fast-path transactions for ledger changes. The caller waits for the HTTP status or for the chain receipt. No product-specified automatic retry count exists. The client may submit the same signed transaction again. The chain accepts a given signature once.

## 3.2 Asynchronous Communication

The indexer consumes chain account changes and writes projections after the chain transaction. The trading caller does not wait for that write. Lag belongs to the read model.

## 3.3 Event-Driven Communication

No message broker is used. The events that cross a context boundary are chain account updates, the inbox record `{ts, kind, market}` on IX-016, and the heartbeat record on IX-024. Domain events that stay inside one aggregate are named in that subsystem architecture.

# 4. Interaction Inventory

| ID | Producer | Consumer | Trigger | Protocol | Context map |
|---|---|---|---|---|---|
| IX-001 | Wallet | SUB-ACC | Person signs SIWS | SIWS, then JWT | External SYS-IF-001 |
| IX-002 | SUB-ACC | SUB-CAT | An application names a public key | HTTPS | Customer-supplier, public key only |
| IX-003 | Reviewer wallet | SUB-CAT | Approve, reject, or duplicate | HTTPS `/v1/review` | Catalog command. R-ARCH-001 |
| IX-004 | Reviewer wallet | SUB-TRD | Signed create after approval | Solana transaction | Customer-supplier, translated parameters |
| IX-005 | Reviewer wallet | SUB-RSK | Open the pool with create | Solana transaction | Customer-supplier. Close time is the IX-020 read in the same transaction |
| IX-006 | Trader | SUB-TRD | Signed buy | Fast-path transaction via gateway | SUB-TRD owns the fill |
| IX-007 | SUB-TRD | SUB-CUS | Cost and fee on a fill | Cross-program call | Conformist to amounts. The payer's USDC is debited |
| IX-008 | Risk LP | SUB-RSK | Signed quote | Solana transaction | SUB-RSK owns admission |
| IX-009 | SUB-RSK | SUB-CUS | Lock collateral | Cross-program call | Conformist to the amount |
| IX-010 | Keeper or a late buy | SUB-TRD | Close time reached | Solana transaction | The time is the rule |
| IX-011 | Committee | SUB-RES | Submit, challenge, vote | Solana transaction | SUB-RES |
| IX-012 | Platform | SUB-RES | Timeout write or void | Solana transaction | Platform key |
| IX-013 | SUB-RES | SUB-CUS | Rate, refund, or surplus instruction | Cross-program call | Conformist. The rate is not recomputed |
| IX-014 | Chain | SUB-READ | Account change | Indexer read | Anti-corruption layer |
| IX-015 | SUB-CAT | SUB-READ | Listing fields for display | In-process read | Conformist to canonical fields |
| IX-016 | SUB-TRD or SUB-RES | SUB-NTF | Lifecycle kind | In-process write | Translated to the inbox record `{ts, kind, market}`. Not the heartbeat |
| IX-017 | Web client | SUB-READ | Portfolio, coverage, ops | HTTPS and WebSocket | Read model |
| IX-018 | Edge | SUB-CAT | Country header | HTTP header | EXT-005 |
| IX-019 | Committee | SUB-RES | Evidence bytes for a submission | HTTPS `/v1/markets/{market}/evidence` | The hash is part of the case. Bytes are not a listing |
| IX-020 | SUB-TRD | SUB-RSK | `open_book` or `quote` includes the trading market account | Solana account read inside that risk instruction | Customer-supplier. Close time and market id. IX-005 and IX-008 carry this read |
| IX-021 | Commenter wallet | SUB-CAT | Post a comment | HTTPS POST `/v1/markets/{market}/comments` | Catalog command. Not an application and not IX-002 |
| IX-022 | SUB-READ | SUB-CAT | Comment admission asks whether the market id is indexed | In-process read of the market projection | Customer-supplier. Anti-corruption. Liveness fact only |
| IX-023 | SUB-TRD | SUB-RES | Resolution `open` includes the trading market account | Solana account read inside that instruction | Customer-supplier. Anti-corruption. Market id, outcome domain, and report window |
| IX-024 | SUB-NTF | SUB-READ | Operations or health read asks for the current heartbeat | In-process read of the heartbeat file | Customer-supplier. Anti-corruption. Heartbeat record only. Not IX-016 |
| IX-025 | Keeper, CMP-CLI, ACT-007 | SUB-TRD | Keeper submits the checkpoint of a delegated book | Solana transaction | SUB-TRD owns the commit. Not a fill. Not IX-010. Not a session command. Not an operations-screen command |

# 5. Sequence Diagrams

## 5.1 Open a prediction market

```mermaid
sequenceDiagram
    participant A as Applicant
    participant Cat as SUB-CAT
    participant R as Reviewer
    participant Trd as SUB-TRD
    participant Rsk as SUB-RSK
    A->>Cat: IX-002 application
    Cat-->>A: pending, not a live market
    R->>Cat: IX-003 review decision
    R->>Trd: IX-004 signed create
    R->>Rsk: IX-005 open pool
    Rsk->>Trd: IX-020 read close time
    Cat-->>A: lobby shows the market only after create
```

If IX-004 fails, the application stays unopened. IX-003 alone does not make a live market. IX-020 is the same transaction as IX-005. Risk does not keep a second close time.

## 5.2 Buy

```mermaid
sequenceDiagram
    participant T as Trader
    participant Read as SUB-READ
    participant Gw as Gateway
    participant Trd as SUB-TRD
    participant Cus as SUB-CUS
    T->>Read: IX-017 preview and coverage
    Read-->>T: display only
    T->>Gw: signed buy
    Gw->>Trd: IX-006
    Trd->>Cus: IX-007 debit cost and fee
    Trd-->>T: receipt or rejection
```

Coverage does not enter the buy decision.

## 5.3 Resolve and settle

```mermaid
sequenceDiagram
    participant C as Committee
    participant Res as SUB-RES
    participant Trd as SUB-TRD
    participant P as Platform
    participant Cus as SUB-CUS
    Res->>Trd: IX-023 read domain and window
    C->>Res: IX-011 submit
    C->>Res: IX-011 challenge and vote
    alt neither threshold
        P->>Res: IX-012 write or void
    end
    Res->>Cus: IX-013 rate or refund
```

A missed threshold does not itself become a failed resolution.

## 5.4 Crash after a receipt

```mermaid
sequenceDiagram
    participant Trd as SUB-TRD
    participant Read as SUB-READ
    Trd-->>Trd: receipt exists on the fast path
    Note over Trd: one trading node stops
    Read->>Read: replay fill journal
    Read-->>Read: density matches receipted fills
```

A settlement-chain checkpoint is not in this sequence. IX-025 is not this sequence. A receipt does not wait for it. An unreceipted buy is not replayed into a position.

## 5.5 Comment on an indexed market

```mermaid
sequenceDiagram
    participant W as Commenter
    participant Cat as SUB-CAT
    participant Read as SUB-READ
    W->>Cat: IX-021 comment text and public key
    Cat->>Read: IX-022 is this market id indexed
    alt projection has the market
        Cat-->>W: comment stored
    else projection has no such market
        Cat-->>W: not found
    end
```

IX-022 returns only presence. The comment row does not receive density or balances. IX-021 does not create an application.

## 5.6 Operations heartbeat

```mermaid
sequenceDiagram
    participant K as Keeper
    participant Ntf as SUB-NTF
    participant Read as SUB-READ
    participant Op as Operator
    K->>Ntf: write the heartbeat file
    Op->>Read: IX-017 ops status
    Read->>Ntf: IX-024 read slot, time, last action, market, ok
    Read-->>Op: healthy, or not healthy
```

The keeper is ACT-007. That write is not IX-016. IX-016 appends an inbox event of time, kind, and market. IX-024 does not return that inbox event.

## 5.7 Keeper checkpoint

```mermaid
sequenceDiagram
    participant K as Keeper
    participant Trd as SUB-TRD
    participant Screen as Operations screen
    K->>Trd: IX-025 delegated book and keeper signature
    Trd-->>K: book recorded, or refused
    Screen->>Trd: checkpoint request
    Trd-->>Screen: refused
```

IX-025 records a delegated book on the settlement chain. A book that is not delegated records nothing. A trading session is refused. The commit does not create a position, does not move USDC, and does not close the book. IX-010 remains close. A later heartbeat write is not part of IX-025.

# 6. Message Contracts

| ID | Input the consumer accepts | Output | Model translation |
|---|---|---|---|
| IX-001 | SIWS statement, purpose `query` | Query JWT or refusal | Not sent to chain programs |
| IX-002 | Wallet public key and application fields | Pending application | The JWT is not stored as the identity |
| IX-003 | Reviewer public key, action, reason | Review log row | Not a chain signature. R-ARCH-001 |
| IX-004 | Family, prior, domain, grid, close, report open | Market account or rejection | Application status names are dropped |
| IX-005 | Market id, plus the close-time read in IX-020 | Pool open or rejection | Listing text is dropped. Density is not read |
| IX-006 | Outcome set, size, nonce, signature | Receipt or rejection | The program prices with its own math |
| IX-007 | Cost, fee, and the payer | The payer's USDC is debited for the cost and the fee, or the buy is rejected and no balance moves | Custody does not reprice. The debit is not a credit to the payer |
| IX-008 | Premium, size, market id, plus the close-time read in IX-020 | Quote joined or rejection | Rank is not an admission flag. A quote at or after close time is rejected |
| IX-009 | Amount and market id | Locked USDC | No cross-market credit |
| IX-010 | Close, or a buy after the time | Frozen book, or a rejected buy | Keeper success is not the rule |
| IX-011 | Outcome, evidence reference, vote | Case update | Density is not an input |
| IX-012 | Platform signature, write or void | Final case | Bond handling cites BR-015 |
| IX-013 | Published rate, refund of cost paid, or surplus instruction | USDC movement | BR-008 and BR-011 remain the authorities |
| IX-014 | Account bytes | Projection row | Chain types become query types |
| IX-015 | Canonical English, optional locale, and optional cover | Display card | Locale and the cover do not enter capital |
| IX-016 | Kind and market | One inbox record | Balances and density are dropped. The heartbeat file is not written |
| IX-017 | Public key or market id | Positions, vault view, ops figures | A stale row carries lag and is not a receipt. Ops figures include the IX-024 heartbeat |
| IX-024 | Heartbeat file: slot, time, last action, market, and ok | The current record, or absent | The read model keeps those fields for display. It does not import the inbox record, density, or balances. Absence is not healthy |
| IX-018 | Optional country header | Hide or show | Unclassified is allow, except the operator switch on a non-empty block list |
| IX-019 | Evidence bytes and a market id | Stored attachment and a hash the case can cite | The bytes are not listing text and not a recovery rate |
| IX-020 | Trading market account: market id, `close_ts`, `risk_lock_ts` | Open proceeds, or the quote is accepted or rejected | Risk uses the timestamps on that account. It does not copy density, positions, or listing text, and it does not store a second close time |
| IX-021 | Market id, author public key, comment text | Stored comment or refusal | The text is not an application, not listing text, and not a recovery rate |
| IX-022 | Market id | Present in the projection, or absent | Presence is the liveness fact. Density, balances, coverage, and listing prose are not copied into the comment |
| IX-023 | Trading market account: market id, outcome domain, report window | Case opened or rejected | Density, positions, and fees are not copied onto the case |
| IX-025 | Delegated market and the keeper signature | The book recorded on the settlement chain, or a refusal and no record | Positions, close time, density, and USDC are unchanged. A trading session and the operations screen are not accepted signers |

# 7. Error Handling

| Failure | Propagation |
|---|---|
| Wallet rejects the prompt | The caller stops. No subsystem writes. |
| Sell instruction | SUB-TRD rejects. Density, inventory, and USDC stay as they were. |
| Buy after close | SUB-TRD rejects. SUB-RSK rejects a new quote by IX-020. No new lock. |
| Create after the close time | SUB-TRD rejects. SUB-CAT does not show a live market. |
| Claim before the rate | SUB-CUS rejects the payout. |
| 65th quote | SUB-RSK rejects. |
| Indexer stopped | Queries show lag or fail the read. Receipted fills still exist. |
| Inbox file unwritable | The alert is not stored. Trading is unchanged. |
| Heartbeat file missing or unreadable | IX-024 is absent. The operations view shows not healthy. Trading is unchanged. |
| HTTP review stored and chain create failed | The application stays unopened. |
| Comment on a market the projection does not contain | IX-022 is absent. IX-021 stores nothing. |
| Resolution open without a report window | IX-023 rejects. No case is written. |
| Keeper checkpoint of a book that is not delegated | IX-025 records nothing. |
| Trading session or operations screen submits the keeper checkpoint | IX-025 refuses. |

A failed chain transaction writes nothing. A failed HTTP catalog call does not open a market.

# 8. Retry and Timeout Policies

| Interaction | Timeout | Retry |
|---|---|---|
| IX-006 | The fill budget is SYS-NFR-001. No other numeric timeout is specified. | The same signed transaction may be resubmitted. No automatic retry count is specified. |
| IX-004, IX-005, IX-008, IX-011, IX-012, IX-013, IX-020, IX-023, IX-025 | Settlement-chain confirmation. Not the 10 ms budget. IX-020 has no timeout of its own. It uses the timeout of the risk instruction that reads it. IX-025 does not use the fill budget. | The same signed transaction may be resubmitted and is accepted once. A repeated IX-025 still creates no position and moves no USDC. |
| IX-002, IX-003, IX-017, IX-021 | No product numeric HTTP timeout. An error returns to the caller and does not open a market. | A repeat apply is judged by the event key. A repeat comment is a second comment, not a second application. |
| IX-022 | The read is inside the IX-021 request. No separate timeout. | The caller may post again after the projection contains the market. The read itself writes nothing. |
| IX-014 | No product timeout. Lag is visible. | The indexer may read the account again. Rebuild is SYS-OP-002. |
| IX-016 | Local write of the inbox record. A failed append is not a retried trade. | The next lifecycle signal may append another alert. IX-016 does not write the heartbeat. |
| IX-024 | The read is inside the operations or health request. No separate product timeout. | The next read tries the file again. The read writes nothing. |

# 9. Idempotency

| Interaction | Rule |
|---|---|
| IX-004 and IX-006 | A chain signature is accepted once. A buy nonce must be the next nonce. An old nonce does not apply twice. |
| IX-002 | One application per event key. A repeat is a duplicate under SYS-FR-006. |
| IX-003 | A second approve does not create a second market. Create is IX-004. |
| IX-008 | One signature does not add two quotes. |
| IX-013 | A position claim pays once. |
| IX-014 | The same account slot replaces the projection row. It does not append a second ledger. |
| IX-016 | An inbox append is not a balance. A repeated signal appends another alert. It does not replace the heartbeat. |
| IX-024 | A repeated read returns the current file. It does not append a heartbeat and does not move USDC. |
| IX-020 | The read does not write a close time. One signature does not open two pools. A rejected quote adds no lock. |
| IX-021 | No product idempotency key. A second post is a second comment. It does not create an application. |
| IX-022 | The read does not write a projection and does not create a market. |
| IX-023 | One market has one case. A second open does not create a second rate. |
| IX-025 | A repeated checkpoint still creates no position and moves no USDC. It does not close the book and it is not a second fill. |

# 10. Transaction Boundaries

| Boundary | Atomic | Not atomic with it |
|---|---|---|
| Buy | Density, position, nonce, and the custody debit | The projection row and the inbox record |
| Quote lock | Quote membership and the custody lock | Listing text |
| Settlement instruction | The case transition and the custody movement in that instruction | A later surplus claim, which is its own instruction |
| Catalog review | The review row | The chain create |
| Query credential | The credential in the web app | Any chain account |
| IX-020 with IX-005 or IX-008 | The risk instruction and the trading-account read | The catalog row |
| IX-021 with IX-022 | The liveness read happens before the comment insert. The insert is one catalog write | Any chain transaction |
| IX-023 | The case open and the trading-account read | Catalog review, and any USDC movement |
| IX-024 | The heartbeat read | A fill, a close, and the IX-016 inbox append |
| IX-025 | The book record on the settlement chain | A fill, a custody movement, a close, and the heartbeat file |

There is no two-phase commit between PostgreSQL and Solana.

# 11. Consistency Guarantees

| Pair | Guarantee |
|---|---|
| Trading and custody on a buy | One chain transaction. |
| Resolution and custody on a payout instruction | One chain transaction. |
| Catalog and trading | A live market implies a successful create. A review row does not. |
| Read model and chain | Eventual, with lag exposed. The receipt wins over a stale row. |
| Notification and trading | Best effort on the shared file. IX-024 reads the file the keeper wrote. A missing heartbeat does not unwind a fill. |
| One risk pool and another market | No consistency link. Isolation is the guarantee. |
| Trading close time and a new quote | IX-020 reads the trading account inside the quote transaction. Risk does not keep a later close time. |
| A comment and the index | IX-021 stores a comment only when IX-022 finds the market id. Absence means not indexed. It does not erase a chain market. |

# 12. Security Requirements

IX-004, IX-006, IX-008, IX-011, IX-013, IX-020, and IX-023 require a chain signature. IX-020 uses the signature of the risk instruction that contains the read. IX-023 is signed by the market creator or a committee member. A trading session cannot open the case. IX-001 requires a SIWS signature and produces a credential that chain instructions ignore. IX-003 uses the allowlist and is R-ARCH-001. IX-017 on the operations screen cannot call a withdraw. The gateway on IX-006 forwards bytes and does not sign. IX-021 attributes the comment to a wallet public key and cannot move USDC. IX-022 is an internal read and grants no spend authority. IX-024 is an internal file read and grants no spend authority. IX-025 requires the keeper signature. A trading session cannot submit it. The operations screen cannot submit it.

# 13. Interface Traceability

| Interaction | Requirements |
|---|---|
| IX-001 | SYS-FR-001, SYS-IF-001 |
| IX-002, IX-003, IX-004, IX-005 | SYS-FR-004, SYS-FR-005, SYS-FR-006 |
| IX-006, IX-007 | SYS-FR-009, SYS-FR-010, SYS-FR-011, SYS-FR-013, SYS-NFR-001, SYS-FR-028 |
| IX-008, IX-009 | SYS-FR-015, SYS-NFR-006 |
| IX-010, IX-020 | SYS-FR-012 |
| IX-011, IX-012 | SYS-FR-016, SYS-FR-017 |
| IX-021, IX-022 | SYS-FR-026 |
| IX-023 | SYS-FR-016, SYS-FR-017 |
| IX-013 | SYS-FR-018, SYS-FR-019, SYS-FR-020, SYS-FR-021, SYS-FR-022 |
| IX-014, IX-017 | SYS-FR-014, SYS-FR-027, SYS-FR-029, SYS-NFR-010 |
| IX-015 | SYS-FR-030, SYS-NFR-007 |
| IX-016 | SYS-FR-029 |
| IX-024 | SYS-FR-029, SYS-NFR-013 |
| IX-018 | SYS-FR-025, SYS-IF-005 |
| IX-019 | SYS-FR-016 |
| IX-025 | SYS-IF-007, SYS-OP-001 |
