# Network Architecture Specification

**Document ID:** NET-ARCH-CPM-001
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
| 1.0.0 | 2026-12-03 | Infrastructure Architect | Network zones, paths, and controls for the implemented host deployment. |
| 1.0.1 | 2026-12-03 | Infrastructure Architect | Closed B-001, A-001, A-002, and A-004. The Market API does not read `ER_RPC`. The figure includes the keeper and SSH. Keeper defaults and the example's `0.0.0.0` comment are stated. |
| 1.0.2 | 2026-12-03 | Infrastructure Architect | Closed the text of B-004. An unset `KEEPER_KEYPAIR` makes `cpm` load `$HOME/.config/solana/id.json`. This baseline requires `KEEPER_KEYPAIR`. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Infrastructure Lead | Approved | 2026-12-03 |
| Technical Reviewer | Architecture Reviewer | Complete | 2026-12-03 |
| Approver | Infrastructure Lead | Approved | 2026-12-03 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| ENG-METH-STD-001 | Product-to-Engineering Development Methodology & Documentation Standard | 1.1.0 |
| ENG-DOC-STD-001 | Engineering Document Templates & Standards | 1.1.0 |
| G2-CPM-001 | Gate G2 — System Architecture Baseline Review | 1.8.0 |
| SYS-ARCH-CPM-001 | System Architecture Specification | 1.0.3 |
| SYS-CTX-CPM-001 | System Context Specification | 1.0.3 |
| TECH-ARCH-CPM-001 | Technology Architecture Specification | 1.0.3 |
| ADR-CPM-001 | Architecture Decision Records | 1.0.3 |
| DEP-ARCH-CPM-001 | Deployment Architecture Specification | 1.0.2 |
| INF-SPEC-CPM-001 | Infrastructure Specification | 1.0.2 |
| ENV-SPEC-CPM-001 | Environment Specification | 1.0.2 |
| SEC-ZONE-CPM-001 | Security Zone Specification | 1.0.2 |
| OPS-ARCH-CPM-001 | Operations Architecture Specification | 1.0.2 |

# 1. Introduction

## 1.1 Purpose

Define the network boundaries and communication paths of the deployment baseline. This document places the logical system. It does not change bounded contexts, aggregates, or commercial rules.

## 1.2 Scope

The operated network is one Linux application host, the administrator's SSH path to that host, the browser path to the names in `PUBLIC_*`, and the host's egress to the Solana L1 RPC and the MagicBlock ER RPC. PostgreSQL and the three long-running processes listen on loopback unless an operator overrides the bind.

This baseline does not select a VPC, a subnet product, a cloud load balancer, a service mesh, or a DNS zone operated by this repository.

## 1.3 Definitions

| Term | Meaning |
|---|---|
| Application host | The Linux machine at `STAGING_REMOTE_DIR` (default `/opt/cpm`) that runs the built processes. |
| Loopback | `127.0.0.1` on that host. |
| Operator front | An HTTPS termination point the operator may place in front of the loopback processes. No front is shipped in this repository. |
| L1 RPC | The Solana settlement cluster URL in `RPC_URL`. |
| ER RPC | The MagicBlock fast-path URL. The gateway reads `ER_RPC`. The keeper standby script reads `ER_URL`. The Market API does not read either variable. `staging-on-server.sh` still puts `ER_RPC` in the Market API process environment. The binary ignores it. |

## 1.4 References

SYS-ARCH-CPM-001 §8, §9, and §13.1. ADR-006. R-ARCH-001 and R-ARCH-002. `deploy/runtime.env.example`, `scripts/staging-on-server.sh`, `scripts/deploy-staging.sh`.

# 2. Network Architecture Overview

Clients that hold wallets reach the product through a browser. The web process, the Market API, and the trading gateway are processes on one host. The Market API opens PostgreSQL and the L1 RPC. The gateway opens the L1 RPC and the ER RPC. The web process opens neither PostgreSQL nor the ER RPC. The keeper, when the operator starts it, uses the L1 RPC, `ER_URL`, and the same host files for the heartbeat and the notification log.

The repository binds those processes to loopback and publishes no port map for PostgreSQL. A browser that is not on the host reaches the product only through names the operator configures and, when those names are HTTPS hostnames, through an operator front this repository does not contain.

```mermaid
flowchart LR
    subgraph internet [NZ-INT Internet]
        browser[Browser and wallet]
    end
    subgraph edge [NZ-EDGE Operator front]
        front[HTTPS names in PUBLIC_*]
    end
    subgraph host [Application host]
        web[Web 127.0.0.1:3000]
        api[Market API 127.0.0.1:8080]
        gw[Gateway 127.0.0.1:8081]
        keeper[Keeper]
        pg[PostgreSQL 127.0.0.1:5432]
        files[Local files]
    end
    subgraph admin [NZ-ADMIN]
        ssh[Admin host SSH]
    end
    subgraph chain [NZ-CHAIN External chain]
        l1[L1 RPC]
        er[ER RPC]
    end
    ssh --> host
    browser --> front
    front --> web
    front --> api
    front --> gw
    browser --> l1
    web --> api
    web --> gw
    api --> pg
    api --> l1
    api --> files
    gw --> l1
    gw --> er
    gw --> files
    keeper --> l1
    keeper --> er
    keeper --> files
```

**Diagram ID:** FIG-NET-001
**Title:** Network zones and trust boundaries
**Purpose:** Show which paths cross the host boundary and which stay on loopback.
**Description:** The browser is outside the host. The admin host reaches the application host by SSH (NET-001). The operator front is optional and is not a repository component. The web process, the Market API, the gateway, the keeper, PostgreSQL, and the local files are on the host. The Market API uses the L1 RPC only. The gateway uses the L1 RPC and `ER_RPC`. The keeper uses the L1 RPC and `ER_URL`.
**Assumptions:** Default binds from `deploy/runtime.env.example` and `scripts/staging-on-server.sh`. No second application host is in this baseline. The SSH arrow ends on the host subgraph, not on a process port.

# 3. Network Zones

Logical zones are trust boundaries. They are not cloud subnets. One host contains NZ-APP, NZ-DATA, and NZ-FILE.

| Zone ID | Name | What it contains | Address |
|---|---|---|---|
| NZ-INT | Internet clients | Browsers, wallet extensions, and the Android TWA shell, which loads the same site | The client's network |
| NZ-EDGE | Operator front | The HTTPS names in `PUBLIC_WEB_ORIGIN`, `PUBLIC_MARKET_API`, and `PUBLIC_GATEWAY` | Operator-assigned. Not in this repository |
| NZ-APP | Application loopback | `market-api`, `gateway`, and `next start` | `127.0.0.1:8080`, `127.0.0.1:8081`, `127.0.0.1:3000` |
| NZ-DATA | Database loopback | PostgreSQL. Major 16 is required. The prep package does not pin it | `127.0.0.1:5432` |
| NZ-FILE | Local files | Keys, notification log, heartbeat, journals, receipts, evidence, keeper lease | Paths under the host. No routable address |
| NZ-ADMIN | Administration | SSH from the Linux admin host | TCP 22 to the application host |
| NZ-CHAIN | External chain | Solana L1 RPC, MagicBlock ER RPC, and the Circle USDC mint on that cluster | The URLs in the environment |

Access rules for these zones are SEC-ZONE-CPM-001. Placement of processes is DEP-ARCH-CPM-001.

# 4. Network Topology

There is one application host. Staging prep accepts Ubuntu or Debian, or a CentOS-family host, and refuses the other family and refuses Windows. The admin host is a second Linux machine only for SSH and file sync. It does not run the market processes.

| Link | From | To | Protocol |
|---|---|---|---|
| NET-001 | Admin host | Application host | SSH, `STAGING_SSH` and `STAGING_SSH_PORT` (default 22), then rsync or git |
| NET-002 | Browser | Operator front, or the host only if the operator published a process | HTTPS when `PUBLIC_*` uses `https` |
| NET-003 | Operator front | NZ-APP | HTTP to loopback |
| NET-004 | Web server routes | Nowhere on the chain | The query JWT is minted in the Next.js process |
| NET-005 | Browser | L1 RPC | The URL in `NEXT_PUBLIC_RPC_URL` |
| NET-006 | Market API | PostgreSQL | TCP to `DATABASE_URL`, default loopback 5432 |
| NET-007 | Gateway | L1 RPC and ER RPC | `RPC_URL` and `ER_RPC`. The Market API is not on this row |
| NET-008 | Gateway | Receipt and journal directories | Local filesystem |
| NET-009 | Market API | Notification, heartbeat, journal, and evidence files | Local filesystem |
| NET-010 | Keeper | L1 RPC and ER RPC | `RPC_URL` and `ER_URL` |
| NET-011 | Keeper | Heartbeat, notification log, and lease file | Local filesystem |

No network appliance is configured by this repository. Topology is host routes plus the operator's public names.

# 5. Connectivity Architecture

## 5.1 Internet Connectivity

The application host needs outbound access to the L1 RPC, the ER RPC, and, during build, to the Rust, Node, and Solana installers used by the prep scripts. Inbound internet access is not required for the three processes, because they bind to loopback. Inbound SSH is required for `scripts/deploy-staging.sh`. Inbound HTTPS is required only when browsers off the host use the `PUBLIC_*` names.

## 5.2 Ingress

| Ingress | Default | Who may receive it |
|---|---|---|
| SSH 22 | Used by the deploy script | The deploy user on the application host |
| TCP 3000, 8080, 8081 | Bound to `127.0.0.1` | Processes on the same host, and an operator front on that host |
| TCP 5432 | Distro PostgreSQL on the host. The compose file publishes `5432:5432` only for the local development database | Clients on that machine |
| HTTPS 443 | Not installed by this repository | Browsers, if the operator adds a front |

`LISTEN_API` and `LISTEN_GW` default to `127.0.0.1:8080` and `127.0.0.1:8081`. `WEB_HOSTNAME` defaults to `127.0.0.1` and `WEB_PORT` defaults to `3000`. `deploy/runtime.env.example` comments that the bind may be `0.0.0.0` when a reverse proxy sits in front. That comment is not this baseline. FW-002 keeps the listeners on `127.0.0.1`. An operator who follows the comment and publishes those ports has left the baseline.

The staging restart checks `http://<LISTEN_API>/v1/health`, `http://<LISTEN_GW>/v1/health`, and the web root. Those checks are on the bind address. They do not cross NZ-INT.

## 5.3 Egress

| Egress | Used by | Required |
|---|---|---|
| L1 RPC (`RPC_URL`) | Market API, gateway, keeper, Solana CLI, and the browser through `PUBLIC_RPC_URL` | Yes |
| ER RPC (`ER_RPC`) | Gateway only. The restart script also exports it into the Market API environment. `crates/services/readpath` does not read it | Yes for session fills forwarded by the gateway |
| ER RPC (`ER_URL`) | `scripts/keeper-standby.py` | Yes when the keeper runs. The example runtime file does not set `ER_URL`. If it is unset, the script uses `http://127.0.0.1:7799` and does not exit |
| Package and toolchain URLs | Prep scripts | Only while installing |
| PostgreSQL | Market API | Stays on the host under the default URL |

The gateway does not store keys. Egress of a signed transaction is the client's signature forwarded by the gateway. The browser also submits transactions to the L1 RPC named by `NEXT_PUBLIC_RPC_URL`.

## 5.4 Internal Communication

On the host, the web process calls the Market API and the gateway only as the browser is told to, through the public or loopback URLs baked into the client. Server-side, the Next.js process holds `SIWS_SECRET` and does not open PostgreSQL. TECH-ARCH-CPM-001 states that split. The Market API opens PostgreSQL. The embedded indexer, started when `EMBED_INDEXER` is not `0`, uses the Market API process and the same `RPC_URL`. The gateway writes receipts and journal files. The Market API reads the journal directories and the heartbeat file. No packet between those processes carries a database password except the Market API's own `DATABASE_URL`.

## 5.5 External Integrations

| External system | Zone | Path |
|---|---|---|
| Solana settlement cluster | NZ-CHAIN | `RPC_URL` and `PUBLIC_RPC_URL` |
| MagicBlock fast path | NZ-CHAIN | `ER_RPC` for the gateway. `ER_URL` for the keeper standby script. Not read by the Market API |
| Circle USDC mint | NZ-CHAIN | The mint configured for that cluster. Mainnet uses the official mint. Staging may set `VAULT_FEATURES_DEVNET=1` |
| Wallet | NZ-INT | Signature on the client. The gateway stores none |
| Country header | Request header on the Market API | Display only. SYS-ARCH-CPM-001 §8.5 |

No oracle host is connected. SYS-CON-003.

# 6. Network Security

## 6.1 Firewall Rules

The repository ships no firewall unit. The implemented control is the loopback bind. The posture below is the baseline. An operator who publishes a forbidden port has left the baseline.

| Rule | Direction | Source | Destination | Action |
|---|---|---|---|---|
| FW-001 | Ingress | NZ-INT | TCP 5432 on the application host | Do not publish |
| FW-002 | Ingress | NZ-INT | TCP 3000, 8080, and 8081 | Do not publish. Listeners stay on `127.0.0.1` |
| FW-003 | Ingress | Admin host | TCP 22 | Allow for the deploy user |
| FW-004 | Ingress | NZ-INT | The operator front | Allow only for the site, the Market API paths the browser calls, and the gateway submit and receipt paths |
| FW-005 | Ingress | NZ-INT | `POST /v1/review` | Do not publish. R-ARCH-001 |
| FW-006 | Egress | Application host | The configured L1 RPC and ER RPC | Allow |

SEC-ZONE-CPM-001 is the access policy for these rules.

## 6.2 Access Control

SSH uses the key or agent the admin host already has. `STAGING_SSH_IDENTITY` is optional. The deploy user needs passwordless sudo for the prep scripts' package install. Service processes run as that user: `staging-on-server.sh` writes pid files under `$ROOT/var/run` and does not create a separate service account.

`REVIEWER_PUBKEYS` and `OPERATOR_PUBKEYS` are application allowlists, not network ACLs. Empty reviewer and operator lists fail closed when `CPM_ENV` is `staging`, `production`, or `prod`. `CPM_ENV=local` is the development exception and is specified in ENV-SPEC-CPM-001.

## 6.3 Network Segmentation

Segmentation is by bind address and by file path, not by a second NIC.

| Segment | Isolated from |
|---|---|
| NZ-DATA | NZ-INT. The Market API is the only process that uses `DATABASE_URL` |
| NZ-FILE keys | The browser. Key files are not under the web root that `next start` serves |
| NZ-APP | NZ-INT, while FW-002 holds |
| NZ-CHAIN | The PostgreSQL port. Chain RPCs are not given `DATABASE_URL` |

R-ARCH-002 is a file-placement rule: the keeper and the Market API must share `KEEPER_HEARTBEAT_PATH` and `NOTIFY_DIR`. Two hosts that do not share those files are two notification views. This baseline does not add a network share. DEP-ARCH-CPM-001 places both on one host.

## 6.4 Encryption in Transit

| Path | What the baseline uses |
|---|---|
| Browser to `PUBLIC_*` | HTTPS when the operator's names are `https`. This repository does not terminate TLS |
| Admin SSH | SSH |
| Market API to PostgreSQL | The default URL is `postgres://cpm:cpm@127.0.0.1:5432/cpm` with no `sslmode`. The path is loopback. sqlx is built with `tls-rustls-ring`, which can speak TLS if a URL asks for it. The staging example does not ask |
| Host to public RPCs | The example uses `https://api.devnet.solana.com` and `https://devnet.magicblock.app`. A local URL such as `http://127.0.0.1:8899` is the development default in `.env.example` |
| Chain transactions | Signed by the wallet or by the operator key. Signing is not a substitute for the transport row above |
| Gateway CORS | `CorsLayer::permissive()` in `crates/services/gateway`. CORS is not a network zone |

# 7. DNS and Load Balancing

No DNS zone is stored in this repository. The names that matter are the four public settings:

| Setting | Who consumes it | When it is fixed |
|---|---|---|
| `PUBLIC_WEB_ORIGIN` | Operators and the runtime file | Runtime file. Not a Next public variable by itself |
| `PUBLIC_RPC_URL` | Baked as `NEXT_PUBLIC_RPC_URL` | `npm run build` in `staging-on-server.sh` |
| `PUBLIC_MARKET_API` | Baked as `NEXT_PUBLIC_MARKET_API` | Same build |
| `PUBLIC_GATEWAY` | Baked as `NEXT_PUBLIC_GATEWAY` | Same build |
| `PUBLIC_CHAIN_ID` | Baked as `NEXT_PUBLIC_CHAIN_ID` | Same build |

A change to those baked values requires a web rebuild. The running Node process does not reread them from `runtime.env` after `next build`.

There is no load balancer. Each of web, Market API, and gateway is one process. DEP-ARCH-CPM-001 §7 records why a second Market API is not the baseline.

# 8. Network Availability

SYS-NFR-004 and SYS-CON-008 forbid a monthly availability percentage. This architecture does not add one.

A dead process is restarted by the pid-file procedure in `staging-on-server.sh`. That procedure stops `market-api`, `gateway`, and `web`. It does not stop PostgreSQL and it does not start the keeper. Loss of the host is loss of the loopback processes and of the local files. Chain accounts remain on NZ-CHAIN. Catalog rows remain only in NZ-DATA. OPS-ARCH-CPM-001 states the recovery sources.

The keeper lease file can name a second process. A second process on another host is in the baseline only when the lease file, the heartbeat file, and `NOTIFY_DIR` are the same files. No network filesystem is selected, so the baseline placement is one host.

# 9. Network Monitoring

No packet monitor, flow log, or network metrics product is selected. ADR-006 and TECH-ARCH-CPM-001 §3.6 reject the unused observability stack.

The network signals that exist are:

| Signal | Where |
|---|---|
| Process accepted HTTP | `GET /v1/health` on the Market API and on the gateway. The staging script curls both |
| Web process accepted HTTP | The web root, curled by the same script |
| Operator view of keeper and index | `GET /v1/ops/status` on the Market API. This is an application read of a file and of PostgreSQL, not a network probe |
| Deploy logs | `$ROOT/var/log/market-api.log`, `gateway.log`, and `web.log` |

`GET /v1/health` returns `ok: true` when the process answers. It does not read the heartbeat file. Keeper liveness is `keeper_ok` on `GET /v1/ops/status`.

# 10. Security and Operational Constraints

| ID | Constraint |
|---|---|
| NET-CON-001 | No VPC, subnet map, cloud security group, or service mesh is part of this baseline. |
| NET-CON-002 | Default listeners are loopback. FW-001 and FW-002 are the ingress posture. |
| NET-CON-003 | `POST /v1/review` is not a public ingress path. |
| NET-CON-004 | The keeper and the Market API share heartbeat and notification files on this host. |
| NET-CON-005 | Public names are operator settings. TLS termination is not a unit in this repository. |
| NET-CON-006 | The keeper standby script reads `ER_URL` and `KEEPER_KEYPAIR`. The example runtime file sets `ER_RPC` and `SOLANA_KEYPAIR` and does not set those two names. An unset `ER_URL` becomes `http://127.0.0.1:7799`. An unset `KEEPER_KEYPAIR` omits `--keypair`. `cpm` then loads `$HOME/.config/solana/id.json` (`load_kp` / `default_keypair` in `crates/cli/src/main.rs`). If that file exists, the keeper signs with it. If it does not, `cpm` fails after the script has spawned it. Neither default makes `scripts/keeper-standby.py` exit before spawn. This baseline requires `KEEPER_KEYPAIR`. `$HOME/.config/solana/id.json` is not `SOLANA_KEYPAIR`. |
| NET-CON-007 | Windows is not an application host. `staging-prep-ubuntu.sh`, `staging-prep-centos.sh`, and `deploy/README.md` refuse it. |
