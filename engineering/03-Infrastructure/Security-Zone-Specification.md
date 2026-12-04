# Security Zone Specification

**Document ID:** SEC-ZONE-CPM-001
**Version:** 1.0.2
**Status:** Baselined
**Owner:** Infrastructure Lead
**Author:** Infrastructure Architect
**Reviewers:** Architecture Reviewer
**Created:** 2026-12-03
**Last Updated:** 2026-12-03

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-03 | Infrastructure Architect | Access policy for the zones in NET-ARCH-CPM-001. |
| 1.0.1 | 2026-12-03 | Infrastructure Architect | Closed A-005. `ER_RPC` is the gateway variable. The keeper uses `ER_URL`. The Market API reads neither. |
| 1.0.2 | 2026-12-03 | Infrastructure Architect | Closed the text of B-004. A keeper tick without `KEEPER_KEYPAIR` signs with `$HOME/.config/solana/id.json` when that file exists. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Infrastructure Lead | Approved | 2026-12-03 |
| Technical Reviewer | Architecture Reviewer | Complete | 2026-12-03 |
| Approver | Infrastructure Lead | Approved | 2026-12-03 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| NET-ARCH-CPM-001 | Network Architecture Specification | 1.0.2 |
| DEP-ARCH-CPM-001 | Deployment Architecture Specification | 1.0.2 |
| ENV-SPEC-CPM-001 | Environment Specification | 1.0.2 |
| SYS-ARCH-CPM-001 | System Architecture Specification | 1.0.3 |
| ADR-CPM-001 | Architecture Decision Records | 1.0.3 |

# 1. Introduction

## 1.1 Purpose

State which zone may reach which zone, and which data may sit in each zone. Zone definitions stay in NET-ARCH-CPM-001 §3. This document does not add a zone.

## 1.2 Scope

The conditional security-zone document is included because the host has more than one trust boundary: loopback processes, local key files, a database port, an admin SSH path, and external chain RPCs. R-ARCH-001 is a placement rule for one HTTP route.

## 1.3 References

SYS-ARCH-CPM-001 §8. NET-ARCH-CPM-001 FW-001 through FW-006. TECH-ARCH-CPM-001 §3.7.

# 2. Zone access policy

| From | To | Allowed | Condition |
|---|---|---|---|
| NZ-INT | NZ-EDGE | Yes | The operator front exists and the name is one of the published site, API, or gateway names |
| NZ-INT | NZ-APP | No | FW-002. Listeners stay on loopback |
| NZ-INT | NZ-DATA | No | FW-001 |
| NZ-INT | NZ-FILE | No | Files are not a public document root |
| NZ-INT | `POST /v1/review` | No | FW-005. R-ARCH-001 |
| NZ-INT | NZ-CHAIN | Yes | The browser uses `NEXT_PUBLIC_RPC_URL` for transactions the wallet signs |
| NZ-ADMIN | Application host SSH | Yes | FW-003. The deploy user |
| NZ-EDGE | NZ-APP | Yes | HTTP to loopback for the paths FW-004 names |
| NZ-EDGE | NZ-DATA | No | The front does not proxy PostgreSQL |
| NZ-EDGE | NZ-FILE | No | The front does not serve key, journal, or evidence directories |
| NZ-APP web | NZ-DATA | No | The Next.js process does not open PostgreSQL |
| NZ-APP Market API | NZ-DATA | Yes | `DATABASE_URL` |
| NZ-APP gateway | NZ-DATA | No | The gateway has no database URL |
| NZ-APP | NZ-CHAIN | Yes | The Market API uses `RPC_URL` only. The gateway uses `RPC_URL` and `ER_RPC`. The keeper uses `RPC_URL` and `ER_URL`. The Market API does not read `ER_RPC` |
| NZ-APP | NZ-FILE | Yes | The paths in DEP-ARCH-CPM-001 §4 |
| DU-KEEPER | NZ-FILE notification and heartbeat | Yes | Same paths the Market API reads |
| DU-KEEPER | Browser | No | The operations screen cannot send keeper writes. SYS-OP-001 |

# 3. Route publication

The operator front may forward these classes. Anything else stays on loopback.

| Class | Examples | Zone of the listener |
|---|---|---|
| Site | The Next.js origin | DU-WEB |
| Catalog and read | Market API routes the browser already calls for markets, positions, quotes, and the read-only operations view | DU-API |
| Trading forward | Gateway `POST /v1/submit` and `GET /v1/receipt` | DU-GW |
| Process health | `GET /v1/health` on either process | NZ-APP. The handler takes no credential. Publishing it does not publish keeper health |

`GET /v1/ops/status` is one of those Market API reads. Its handler takes no credential. Publishing the read API publishes that JSON, including pool figures and `keeper_ok`. The screen that shows it still has no withdraw control.

`POST /v1/review` is not in the table. A reviewer who must send that call reaches the Market API on the host loopback, or through an administered path that is not NZ-INT. The signed create that opens a market remains a chain transaction. SYS-FR-005. This baseline adds no new product requirement.

Staging and production with an empty `REVIEWER_PUBKEYS` deny every reviewer. That is fail-closed application behavior. It does not replace FW-005. A non-empty allowlist still accepts a caller who can reach the route and who submits an allowlisted public key. The Market API does not check a wallet signature on that HTTP call. SYS-ARCH-CPM-001 §8.2.

# 4. Data placement

| Data | Zone | Rule |
|---|---|---|
| User wallet keys | NZ-INT, inside the wallet | Never on DU-GW, DU-WEB, or DU-PG |
| Query JWT | Client and Next.js server | Purpose `query`. It cannot spend. The Market API does not verify it in the current build |
| `SIWS_SECRET` | DU-WEB process environment | Not `NEXT_PUBLIC_` |
| Deployer and keeper keys | NZ-FILE | Outside the web root. SYS-ARCH-CPM-001 §8.4 |
| PostgreSQL rows | NZ-DATA | No withdrawal key. SYS-ARCH-CPM-001 §8.5 |
| Heartbeat and inbox | NZ-FILE | Heartbeat is slot, time, last action, market, and ok. Inbox is `{ts, kind, market}`. Neither record carries a balance |
| Receipts and journals | NZ-FILE | Fill durability. Not a second ledger of custody |
| Evidence bytes | NZ-FILE | Owned by resolution. Default directory is `tmp/evidence` when `EVIDENCE_DIR` is unset |
| Chain accounts | NZ-CHAIN | Public by the cluster's rules |

# 5. Identity and administration

| Action | Credential | Zone |
|---|---|---|
| Package install during prep | Deploy user's sudo | NZ-ADMIN |
| Process start | The deploy user, through the pid-file script | NZ-APP |
| Program deploy and `vault-init` / `protocol-init` | `SOLANA_KEYPAIR` | NZ-FILE to NZ-CHAIN |
| Keeper tick | `KEEPER_KEYPAIR`, required. If unset, `cpm` signs with `$HOME/.config/solana/id.json` when that file exists. That path is not this baseline. NET-CON-006 | NZ-FILE to NZ-CHAIN |
| HTTP review | Allowlisted public key in the body | Not NZ-INT |
| Spend, create, risk lock, resolution, session | Wallet or session-key signature checked by the program | NZ-INT to NZ-CHAIN |

No separate service account is created by the scripts. The deploy user can read the key files and the database role password. That is the administered identity of this baseline.

# 6. Controls that are properties of the build

| Property | Where | Deployment consequence |
|---|---|---|
| Gateway stores no keys | `crates/services/gateway` | NZ-APP for the gateway holds receipts, not secrets |
| Gateway CORS is permissive | `CorsLayer::permissive()` | A published gateway is callable from any browser origin. Publication still follows FW-004 |
| Gateway body limit | 16 KiB | Not a zone boundary |
| sqlx rustls feature | TECH-ARCH-CPM-001 | Available. The staging URL does not enable TLS to PostgreSQL |
| `genesis-open` refused on the staging market build | `staging-on-server.sh` | A production or staging build does not open that feature through `MARKET_BUILD_FEATURES` |

# 7. Zone constraints

| ID | Constraint |
|---|---|
| SEC-CON-001 | Zone IDs are only those in NET-ARCH-CPM-001 §3. |
| SEC-CON-002 | FW-005 is mandatory for any operator front. |
| SEC-CON-003 | No HSM, KMS, or WAF product is selected. |
| SEC-CON-004 | The local database password is not a zone control. INF-CON-004. |
| SEC-CON-005 | Putting the operator key in the browser, or a withdraw control on `/ops`, is outside this baseline. |
