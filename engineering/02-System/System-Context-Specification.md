# System Context Specification

**Document ID:** SYS-CTX-CPM-001
**Version:** 1.0.3
**Status:** Baselined
**Owner:** System Engineering Lead
**Author:** System Analyst
**Reviewers:** Architecture Reviewer
**Created:** 2026-12-03
**Last Updated:** 2026-12-03

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-03 | System Analyst | Initial system context, reverse-authored from baseline G1 and the implemented workspace. |
| 1.0.1 | 2026-12-03 | System Analyst | Related-document pins follow the 1.0.1 correction set. The boundary is unchanged. |
| 1.0.2 | 2026-12-03 | System Analyst | Related-document pins follow the 1.0.2 correction set. The boundary is unchanged. |
| 1.0.3 | 2026-12-03 | System Analyst | Closed A-G2-011. The notification log names the heartbeat record and the inbox record separately. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | System Engineering Lead | Approved | 2026-12-03 |
| Technical Reviewer | Architecture Reviewer | Complete | 2026-12-03 |
| Approver | System Engineering Lead | Approved | 2026-12-03 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| PRD-CPM-001 | Product Requirements Document | 1.0.2 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |
| SYS-REQ-CPM-001 | System Requirements Specification | 1.0.3 |
| SYS-ARCH-CPM-001 | System Architecture Specification | 1.0.3 |
| ENG-METH-STD-001 | Product-to-Engineering Development Methodology & Documentation Standard | 1.1.0 |
| ENG-DOC-STD-001 | Engineering Document Templates & Standards | 1.1.0 |

# 1. Introduction

## 1.1 Purpose

This document defines the boundary of the Continuous PDF Prediction Market system, the actors outside that boundary, and the external systems the system depends on.

## 1.2 Scope

The system is the implemented product: the Next.js client, the Rust query and gateway services, the keeper and CLI, and the four on-chain programs. Network zones and machine sizing are Phase 3. They are not specified here.

## 1.3 Definitions and Abbreviations

Product nouns keep the meanings in PRD-CPM-001 §4.6. Additional terms used for the boundary:

| Term | Meaning |
|---|---|
| Settlement chain | Solana L1. Custody, resolution, and final value movement run here. |
| Fast trading path | MagicBlock Ephemeral Rollup execution of a signed buy, excluding the person's network outside that path. |
| Query credential | A SIWS-backed JWT whose purpose is `query`. It cannot spend. |
| Receipt | Evidence that a buy was accepted on the fast trading path. A settlement-chain checkpoint is not that evidence. |

## 1.4 References

PRD-CPM-001 §2, §3.4, §4.5, and §7. C-001 through C-007 are product constraints and remain in force.

# 2. Background and Context

People use wallets they already control. The system never issues a username and password. USDC is the only value unit. SOL pays network fees only. The realized outcome is written by the committee or, after the report deadline, by the platform. No oracle writes it.

# 3. System Boundary

## 3.1 Inside the boundary

| Element | Role in the system |
|---|---|
| Web client (`apps/web`) | Lobby, trading, auctions, portfolio, create, review, committee entry, and the read-only operations screen. Browser, PWA, in-wallet browser, and the official Android TWA are the same client. |
| CLI (`crates/cli`) | Operator and keeper commands, including close and checkpoint. The operations screen does not send those writes. |
| Market API and indexer (`crates/services/readpath`) | Catalog, projections, quotes for display, comments, evidence bytes, and the operations read. |
| Trading gateway (`crates/services/gateway`) | Forwards a client-signed transaction. It does not hold a trading key and does not write the ledger. |
| Quote library (`crates/services/quote`, `crates/math`) | Read-only price preview using the same math as the chain. |
| Notification log (`crates/notify`) | Heartbeat record of slot, time, last action, market, and ok. Inbox records of `{ts, kind, market}`. |
| On-chain programs `market`, `risk`, `vault`, `resolution` | Trading book, one risk pool per market, USDC custody, and resolution. |

## 3.2 Outside the boundary

Wallets, the Solana cluster, the MagicBlock ephemeral rollup, the Circle USDC mint, the person's network, and any country header injected by an edge in front of the system are outside the system. The system consumes them. It does not operate them.

## 3.3 Trust boundaries

| Boundary | What crosses it | What must not cross it |
|---|---|---|
| TB-001 Person to web client | Wallet signatures and SIWS | A private key. The client asks the wallet to sign. |
| TB-002 Web client to Market API | Catalog, query, and comment payloads | A key that can move USDC. |
| TB-003 Web client to trading gateway | A signed buy transaction | An unsigned instruction that the gateway would sign itself. |
| TB-004 System to settlement chain | Signed instructions for custody, create, risk, and resolution | A private rewrite of a receipted density. |
| TB-005 System to fast trading path | Signed buys and the trading session | Vault withdrawal authority. Funds programs are not delegated there. |
| TB-006 Operations screen to custody | Read models only | A vault withdraw. |

# 4. External Actors

| Actor ID | Actor | Interface | Product role |
|---|---|---|---|
| ACT-001 | Trader | Web client, wallet | Buys an outcome set, claims, comments. |
| ACT-002 | Applicant | Web client, wallet | Submits a market application. |
| ACT-003 | Reviewer | Web client, wallet | Approves, rejects, or marks duplicate, then signs creation. |
| ACT-004 | Risk LP | Web client or CLI, wallet | Locks collateral on one market. |
| ACT-005 | Committee member | Web client or CLI, wallet | Submits, challenges, and votes. |
| ACT-006 | Platform operator | CLI and read-only operations screen | Protocol identity, fee claim, platform timeout, keeper. |
| ACT-007 | Keeper | CLI worker | Closes trading, checkpoints, and writes the heartbeat. It is an automated actor operated by the platform, not a second product. |

Disconnecting a wallet ends the local query session. It does not revoke an on-chain trading session. Revocation is a trading-session action.

# 5. External Systems

| System ID | System | Protocol | Use |
|---|---|---|---|
| EXT-001 | Wallet (Phantom, Solflare, Backpack, and other Wallet Standard wallets) | Wallet Standard / wallet-adapter | Sign SIWS, deposits, session open, and chain instructions. |
| EXT-002 | Solana settlement cluster | Solana RPC and transaction format | Create, custody, risk lock, resolution, and settlement. |
| EXT-003 | MagicBlock Ephemeral Rollup | Ephemeral rollup RPC, delegated accounts | Fast-path buys. |
| EXT-004 | Circle SPL USDC mint | SPL token | The only bookkeeping, collateral, fee, payout, and surplus asset. |
| EXT-005 | Edge country header | HTTP headers `cf-ipcountry`, `x-app-country`, or `x-country` | Region classification when a header is present. The system does not embed a GeoIP database. |

EXT-005 is an optional input. When no country can be classified, the default is allow. Fail-closed is an operator switch and applies only when the listing's block list is non-empty. Settlement does not read the header.

# 6. Context Diagram

```mermaid
flowchart LR
    trader["Trader / Applicant / Risk LP"]
    reviewer["Reviewer / Committee"]
    operator["Operator / Keeper"]
    wallet["Wallet"]
    sys["Continuous PDF Prediction Market"]
    sol["Solana settlement chain"]
    er["MagicBlock fast trading path"]
    usdc["Circle USDC mint"]
    edge["Country header at the edge"]

    trader --> wallet
    reviewer --> wallet
    operator --> sys
    wallet --> sys
    trader --> sys
    reviewer --> sys
    edge --> sys
    sys --> sol
    sys --> er
    sol --> usdc
    er --> sol
```

The person's browser network is outside the fast-path latency budget. The 10 millisecond fill target in PRD-NFR-001 excludes that network. Settlement on Solana is outside that budget by PRD-NFR-002.

# 7. Constraints and Assumptions

| ID | Statement |
|---|---|
| C-001 | Value movement uses Circle SPL USDC only. |
| C-002 | Custody and settlement run on Solana. Fast trading runs on MagicBlock. The user client is Next.js. Programs are Anchor. The client is not a store application. |
| C-003 | No oracle writes the realized outcome. |
| C-004 | Protocol identity, fee rate, fee timing, report window, challenge window, committee bond, and the risk-surplus share are copied from the protocol at creation. |
| C-005 | The product noun is prediction market. |
| C-006 | Trading close is an absolute time. The risk auction does not remain open after it. |
| C-007 | A receipted fill survives one trading-node crash. A settlement-chain checkpoint does not define the fill. |
| A-001 | One risk pool per prediction market. |
| A-002 | Sells at the live price are closed. |
| A-003 | A vote that reaches neither threshold waits for the platform. It does not automatically become a failed resolution. |

# 8. Verification

Context coverage is verified by tracing each external actor and system to a system requirement in SYS-REQ-CPM-001 §4 and §9. This document does not execute those tests.

# 9. Traceability

| Context element | Product source | System requirement |
|---|---|---|
| ACT-001 through ACT-006 | PRD §2.1 | SYS-FR-001 |
| ACT-007 | PRD-FR-029 | SYS-FR-029 |
| EXT-001 | PRD-FR-001 | SYS-FR-001, SYS-IF-001 |
| EXT-002 | C-002, PRD-NFR-002 | SYS-NFR-002, SYS-IF-002 |
| EXT-003 | C-002, PRD-NFR-001 | SYS-NFR-001, SYS-IF-003 |
| EXT-004 | C-001, PRD-FR-024 | SYS-FR-024, SYS-IF-004 |
| EXT-005 | PRD-FR-025, BR-018 | SYS-FR-025, SYS-IF-005 |
| TB-006 | PRD-FR-029, PRD-NFR-005 | SYS-FR-029, SYS-NFR-005 |

# 10. Open Issues

No context element is unresolved. Baseline G1 closed OI-001 through OI-005. This document does not reopen them.
