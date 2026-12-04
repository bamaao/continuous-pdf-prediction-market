# Deployment Architecture Specification

**Document ID:** DEP-ARCH-CPM-001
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
| 1.0.0 | 2026-12-03 | Infrastructure Architect | Maps the G2 logical components onto the processes the repository already runs. |
| 1.0.1 | 2026-12-03 | Infrastructure Architect | Closed B-003. PostgreSQL 16 is the required major. The prep metapackage does not pin it. |
| 1.0.2 | 2026-12-03 | Infrastructure Architect | Closed the text of B-004. The keeper baseline key is `KEEPER_KEYPAIR`, not `$HOME/.config/solana/id.json`. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Infrastructure Lead | Approved | 2026-12-03 |
| Technical Reviewer | Architecture Reviewer | Complete | 2026-12-03 |
| Approver | Infrastructure Lead | Approved | 2026-12-03 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| G2-CPM-001 | Gate G2 — System Architecture Baseline Review | 1.8.0 |
| SYS-ARCH-CPM-001 | System Architecture Specification | 1.0.3 |
| SYS-DEC-CPM-001 | System Decomposition Specification | 1.0.3 |
| TECH-ARCH-CPM-001 | Technology Architecture Specification | 1.0.3 |
| ADR-CPM-001 | Architecture Decision Records | 1.0.3 |
| NET-ARCH-CPM-001 | Network Architecture Specification | 1.0.2 |
| INF-SPEC-CPM-001 | Infrastructure Specification | 1.0.2 |
| ENV-SPEC-CPM-001 | Environment Specification | 1.0.2 |
| SEC-ZONE-CPM-001 | Security Zone Specification | 1.0.2 |
| OPS-ARCH-CPM-001 | Operations Architecture Specification | 1.0.2 |

# 1. Introduction

## 1.1 Purpose

Map each logical component to a deployment unit, and record how those units are started, scaled, and recovered.

## 1.2 Scope

The baseline is the staging procedure in `scripts/staging-on-server.sh` and `scripts/deploy-staging.sh`, which the same script also accepts when `CPM_ENV` is `production` or `prod`. Logical ownership stays in SYS-ARCH-CPM-001. This document decides placement. It does not merge bounded contexts that share a process.

## 1.3 References

SYS-ARCH-CPM-001 §13.1 is the feasibility note this baseline replaces with a placement decision. ADR-001, ADR-002, and ADR-006. R-ARCH-001 and R-ARCH-002.

# 2. Deployment Overview

One Linux host runs the web process, one Market API process with the indexer embedded, one trading gateway, PostgreSQL on the same host, and the local files those processes use. Four Solana programs run on the target cluster, which is not that host. The keeper is a separate process on the same host. The restart script does not start it.

Colocation is the placement decision. SYS-ARCH-CPM-001 §3.1 allows several contexts in one process and says that choice does not merge contexts. This baseline takes that option for catalog, the read model, and notification reads inside `market-api`.

```mermaid
flowchart TB
    subgraph host [DU-HOST one Linux host]
        web[DU-WEB next start]
        api[DU-API market-api plus embedded indexer]
        gw[DU-GW gateway]
        keeper[DU-KEEPER cpm keeper]
        pg[DU-PG PostgreSQL]
        files[DU-FILE local directories]
    end
    chain[DU-CHAIN four programs on the target cluster]
    web --> api
    web --> gw
    api --> pg
    api --> files
    api --> chain
    gw --> chain
    gw --> files
    keeper --> chain
    keeper --> files
```

**Diagram ID:** FIG-DEP-001
**Title:** Deployment units on one host and the external cluster
**Purpose:** Show the placement decision that SYS-ARCH-CPM-001 §13.1 left open.
**Description:** Six units share the host. The programs are the external unit. The keeper is on the host and is not a child of the restart script.
**Assumptions:** `EMBED_INDEXER=1`. Default paths in `deploy/runtime.env.example`. No Kubernetes and no application container.

# 3. Deployment Units

## 3.1 Frontend

DU-WEB is the Next.js server. `staging-on-server.sh` builds `apps/web` and starts `npx next start` bound to `WEB_HOSTNAME` and `WEB_PORT`, default `127.0.0.1:3000`. The browser bundle receives `NEXT_PUBLIC_RPC_URL`, `NEXT_PUBLIC_MARKET_API`, `NEXT_PUBLIC_GATEWAY`, and `NEXT_PUBLIC_CHAIN_ID`. `SIWS_SECRET` is read by the server routes under `apps/web/src/app/api`. It is not a `NEXT_PUBLIC_` variable.

The Android TWA under `apps/android-twa` loads this site. It is not started by the deploy script and it is not a store client. SYS-CON-002.

## 3.2 API Gateway

No API gateway product is deployed. No gateway routes by host name inside this repository. The process named gateway is the trading gateway in §3.3. An operator front, if the operator adds one, is NZ-EDGE in NET-ARCH-CPM-001 and is not a unit in this repository.

## 3.3 Backend Services

| Unit | Process | Binary or command | Listen |
|---|---|---|---|
| DU-API | Market API and embedded indexer | `target/release/market-api` from `-p readpath` | `LISTEN_API`, default `127.0.0.1:8080` |
| DU-GW | Trading gateway | `target/release/gateway` | `LISTEN_GW`, default `127.0.0.1:8081` |
| DU-WEB | Web | `npx next start` in `apps/web` | `127.0.0.1:3000` |

`EMBED_INDEXER` defaults to `1` in the binary and is set to `1` in `deploy/runtime.env.example`. The restart script does not start a second indexer process. Setting `EMBED_INDEXER=0` leaves projections without the poller. That setting is not this baseline.

The gateway forwards client-signed transactions. Its module comment states that it stores no keys. It writes `RECEIPT_DIR` and the two journal directories.

## 3.4 Workers

| Unit | Process | How it is started |
|---|---|---|
| DU-KEEPER | `cpm keeper --once` under `scripts/keeper-standby.py` | The operator starts it. `staging-on-server.sh` does not |
| DU-CLI | `target/release/cpm` | On demand. `STAGING_CHAIN_BOOTSTRAP=1` runs `vault-init`, `protocol-init`, and `committee init`. `STAGING_DEPLOY_PROGRAMS=1` runs `solana program deploy` |

The keeper writes the heartbeat file and the notification log and submits chain transactions. It is ACT-007. It is not a bounded context. SYS-DEC-CPM-001 records that.

Two keeper processes may share one lease file. Only the holder runs `cpm keeper --once`. The default lease path in the script is `tmp/keeper-lease.json` under the repository. `KEEPER_LEASE_SECS` defaults to 30. `docs/ops-keeper-ha.md` names `/var/lib/cpm/keeper-lease.json` as a production path. This baseline uses one host and requires the operator to set `KEEPER_LEASE_PATH` to one file that every keeper process on that host can see. The restart script does not create `/var/lib/cpm`.

This baseline requires `ER_URL` and `KEEPER_KEYPAIR` in the keeper process environment. The example runtime file sets `ER_RPC` and `SOLANA_KEYPAIR` and does not set those two names. If `KEEPER_KEYPAIR` is unset, the standby script omits `--keypair` and `cpm` loads `$HOME/.config/solana/id.json`. That file is not the baseline key. NET-CON-006.

## 3.5 Databases

DU-PG is PostgreSQL on the application host. TECH-ARCH-CPM-001 §3.3 requires major 16. The driver does not pin the server. Staging prep installs the distro metapackage, `postgresql` on Ubuntu or `postgresql-server` on the CentOS family, and does not pin the major. The host is inside this baseline only when that server is 16. The only pin of 16 in the repository is the local image `postgres:16`, and that image is not this unit. Prep then applies `infra/local-pg-role.sql`, `infra/local-pg-database.sql`, and `infra/local-pg-grant.sql`. The role in that SQL is `cpm` with password `cpm`. The example URL is `postgres://cpm:cpm@127.0.0.1:5432/cpm`.

`infra/docker-compose.readpath.yml` is the local development database. It is not the staging or production unit. The compose file publishes host port 5432. Staging uses the distro service instead.

`ALLOW_MEMORY_ONLY=1` skips PostgreSQL. `staging-on-server.sh` exits if that variable is `1` while `CPM_ENV` is staging or production. The Market API also refuses it when the environment forbids it.

Catalog and projections are this database. The chain is the ledger. A fill is the receipt and the journal, not a PostgreSQL row. SYS-CON-007.

## 3.6 Messaging Infrastructure

No message broker is deployed. ADR-006. Notification state is the file log in `crates/notify`. Market push is the WebSocket on the Market API. The inbox record is `{ts, kind, market}`. The heartbeat record is slot, time, last action, market, and ok.

## 3.7 External Services

DU-CHAIN is the four programs on the target cluster.

| Program | Default id in `staging-on-server.sh` |
|---|---|
| vault | `VaULt11111111111111111111111111111111111111` |
| market | `Market1111111111111111111111111111111111111` |
| resolution | `Rso1111111111111111111111111111111111111111` |
| risk | `Rsk1111111111111111111111111111111111111111` |

Deploy uses `solana program deploy` against `RPC_URL` when `STAGING_DEPLOY_PROGRAMS=1`. A key in `keys/<name>-keypair.json` deploys with `--program-id` that key and `--max-len 2000000`. Without that file the script upgrades the default id. The market program build refuses `genesis-open` on this path. TC-001.

The L1 RPC, the ER RPC, and the Circle mint are external services the host calls. They are not installed by prep.

# 4. Infrastructure Mapping

SYS-ARCH-CPM-001 §13.1 named the feasible units. This table is the placement.

| Deployment ID | Logical component | Runtime | Infrastructure | Network zone | Dependencies | Scaling | Availability | Security |
|---|---|---|---|---|---|---|---|---|
| DU-WEB | BC-ACC credential issuance and presentation of the other contexts | `next start` on Node.js 20 or newer | Application host | NZ-APP | DU-API, DU-GW, and the L1 RPC URL baked into the client | One process | Restart replaces the process. Sessions are JWTs in the client | `SIWS_SECRET` stays in the server process. No key file |
| DU-API | BC-CAT, BC-READ query and write, BC-NTF read, evidence bytes for BC-RES | `market-api`, indexer embedded | Application host | NZ-APP | DU-PG, DU-FILE, DU-CHAIN, `RPC_URL` | One process. A second process is not the baseline | Process restart. Projections rebuild. Catalog does not rebuild from the chain | Loopback. `POST /v1/review` is not public ingress. Allowlists fail closed outside local |
| DU-GW | Forwarder for BC-TRD | `gateway` | Application host | NZ-APP | DU-CHAIN, DU-FILE | One process | A crash does not drop a receipt already written | Stores no keys. CORS is permissive. Body limit 16 KiB |
| DU-KEEPER | ACT-007. Invokes BC-TRD and BC-RES. Writes BC-NTF | `keeper-standby.py` and `cpm keeper` | Application host | NZ-APP and NZ-FILE | DU-CHAIN, DU-FILE, `ER_URL`, `KEEPER_KEYPAIR` | One active holder. A second process waits on the same lease file | Lease expiry default 30 seconds, then the waiter runs | `KEEPER_KEYPAIR` is required. `$HOME/.config/solana/id.json` is not the baseline key. Not started by the web or the operations screen |
| DU-PG | State of BC-CAT and BC-READ | PostgreSQL. Major 16 is required. The distro metapackage does not pin it | Application host | NZ-DATA | Host disk | One instance | Host database. No replica is configured | Loopback. Role password is the SQL file's `cpm` |
| DU-FILE | BC-NTF state, fill journal, receipts, evidence bytes | Directories on the host disk | Application host | NZ-FILE | None | Not scaled | Loss of the directory loses that copy | Paths are not served by the web root |
| DU-CHAIN | BC-TRD, BC-RSK, BC-CUS, BC-RES programs | Solana programs on the target cluster | External cluster | NZ-CHAIN | The cluster and the upgrade key | The cluster's validators | Chain accounts survive host loss | Program upgrade key is the deployer or the program keypair. User keys stay in wallets |
| DU-CLI | Operator commands that are not the long-running keeper | `cpm` | Application host | NZ-ADMIN | DU-CHAIN and `SOLANA_KEYPAIR` | On demand | Not a resident service | Key file under `/opt/cpm/keys` |

DU-FILE paths when `runtime.env` matches the example and the repository root is `/opt/cpm`:

| Variable | Example path | Who writes | Who reads |
|---|---|---|---|
| `NOTIFY_DIR` | `/opt/cpm/var/notify` | Keeper and in-process inbox writers | Market API |
| `KEEPER_HEARTBEAT_PATH` | `/opt/cpm/var/keeper-heartbeat.json` | Keeper | Market API, `GET /v1/ops/status` |
| `JOURNAL_REPLICA_DIR` | `/opt/cpm/var/journal-replica` | Gateway | Market API |
| `JOURNAL_OBJECT_DIR` | `/opt/cpm/var/journal-object` | Gateway | Market API and keeper, when the keeper environment has the variable |
| `RECEIPT_DIR` | `/opt/cpm/var/receipts` | Gateway | Gateway |
| `EVIDENCE_DIR` | Unset. Process default `tmp/evidence` under the working directory | Market API | Market API |
| `KEEPER_LEASE_PATH` | Unset. Script default `tmp/keeper-lease.json` | Keeper standby | Keeper standby |

The restart script exports `runtime.env` and also passes the journal, notify, heartbeat, and receipt variables it knows. It does not pass `EVIDENCE_DIR`. With the repository as the working directory, evidence files land in `<root>/tmp/evidence`, not under `/opt/cpm/var`, unless the operator sets `EVIDENCE_DIR`.

`LISTINGS_PATH` and `TICKETS_PATH` default to `tmp/cpm-listings.json` and `tmp/cpm-tickets.json`. Staging does not set them. They are not the catalog when PostgreSQL is in use and those files are absent.

# 5. Runtime Architecture

| Piece | Runtime |
|---|---|
| Services | Native Linux processes. Pid files in `$ROOT/var/run`. Logs in `$ROOT/var/log`. `nohup` from `staging-on-server.sh`. No systemd unit is shipped |
| Web | Node.js, Next.js 15.5 |
| Database | Distro PostgreSQL service enabled by prep. Major 16 is required and is not selected by the package name |
| Programs | Solana BPF built with `cargo-build-sbf` on the host |
| Keeper | Python 3 script spawning the `cpm` binary |
| Containers | Not used for application processes. Docker Compose is the local PostgreSQL option only |

Build outputs the restart expects:

| Binary | Cargo package |
|---|---|
| `target/release/cpm` | `cli` |
| `target/release/market-api` | `readpath` |
| `target/release/gateway` | `gateway` |
| `target/deploy/*.so` | `programs/vault`, `programs/market`, `programs/resolution`, `programs/risk` |

The vault build adds `--features devnet` when `VAULT_FEATURES_DEVNET` is `1`, which is the example default. Set it to `0` when the cluster uses the fixture or mainnet mint address. The comment in the example file states that choice.

# 6. Deployment Topology

| Environment | Topology | Where specified |
|---|---|---|
| Development | Developer machine. PostgreSQL may be the compose file or a local server. `CPM_ENV=local` | ENV-SPEC-CPM-001 |
| Test | The machine that runs the workspace tests. Not a second deployed host | ENV-SPEC-CPM-001 |
| Staging | One Linux host, test L1, MagicBlock test ER | This document |
| Production | The same unit map. `CPM_ENV=production` or `prod`. No separate production inventory is in the repository | ENV-SPEC-CPM-001 |

The admin host syncs source by rsync or git and may trigger the remote build. It is not a runtime unit.

# 7. Scaling Strategy

| Unit | Baseline |
|---|---|
| DU-API | One process. Catalog reads do not own the ledger, which is why SYS-ARCH-CPM-001 §9 allows query scale in principle. This baseline does not run a second Market API, because the heartbeat file, the embedded indexer, and PostgreSQL are local |
| DU-GW | One process |
| DU-WEB | One process |
| DU-KEEPER | One lease holder. A waiter on the same lease file is the standby. A waiter on another host is outside this baseline unless the files in R-ARCH-002 are shared, and no file share is selected |
| DU-PG | One instance. No read replica |
| DU-CHAIN | The external cluster |

Horizontal scale is not a delivered mechanism. Adding a process without a placement change would split the notification file or the journal directories.

# 8. Availability and Fault Tolerance

No monthly availability percentage is defined. SYS-NFR-004.

| Failure | What remains true |
|---|---|
| Market API, gateway, or web process exits | The restart script can start that process again. In-flight HTTP is lost. A receipt file already written still defines the fill |
| PostgreSQL stops | The Market API cannot serve catalog or projections. Chain fills are unchanged. The restart script does not start PostgreSQL |
| Heartbeat file absent or unreadable | `keeper_ok` is false. Trading is unchanged. SYS-INT-CPM-001 |
| `GET /v1/health` returns `ok: true` | The process answered. This is not a healthy keeper |
| Host disk loses `JOURNAL_*` or `RECEIPT_DIR` | Those copies of fill durability are gone. Chain accounts are not that journal |
| Host disk loses PostgreSQL | Catalog rows and projections are gone. Projections can be rebuilt. Catalog rows are not reconstructed from the chain by any procedure in this repository |
| Deployer host is destroyed | Programs and accounts on DU-CHAIN remain. Local files and PostgreSQL do not |
| Lease holder dies | After `KEEPER_LEASE_SECS` the waiter may run, if a waiter is running and both see the same lease file |

There is no second site and no automatic failover product.

# 9. Configuration Management

Configuration is environment variables.

| File | Used by | In git |
|---|---|---|
| `deploy/runtime.env` | Application host. Copied from `deploy/runtime.env.example` | The example is in git. The filled file is gitignored |
| `deploy/staging.env` | Admin host, for `deploy-staging.sh` | The example is in git. The filled file is gitignored |
| `.env.example` | Local development names | Yes. Filled `.env` is a local file |

`CPM_ENV` must be `staging`, `production`, or `prod` for the restart script. The script requires `RPC_URL`, `ER_RPC`, `DATABASE_URL`, `PLATFORM_PUBKEY`, `SIWS_SECRET`, and `SOLANA_KEYPAIR`, and requires the key file to exist.

Public web URLs are fixed at `npm run build`. Service variables are read when the process starts. A restart without a rebuild does not change the baked `NEXT_PUBLIC_*` values.

# 10. Deployment Strategy

The procedure is build on the host and replace processes. It is not a container rollout and not a blue-green pair.

1. The admin host runs `scripts/deploy-staging.sh`, or an operator on the host runs `scripts/staging-on-server.sh`.
2. Sync is rsync or git into `STAGING_REMOTE_DIR`.
3. Prep, when requested, installs the toolchain and PostgreSQL. Ubuntu and CentOS-family prep are different scripts.
4. The host builds the three release binaries, the four programs, and the web app.
5. Program deploy and chain bootstrap run only when the matching flag is set. Both default off.
6. The script stops pid files for `market-api`, `gateway`, and `web`, then starts those three.
7. It waits up to 60 seconds for each health URL. Failure prints the log tail and exits non-zero.

Rollback of a process is a previous source tree rebuilt the same way. The script does not keep a release directory. A program upgrade is a `solana program deploy` and is not rolled back by restarting a process. Database schema changes, where a build includes them, are not wrapped in a migration runner by this script.

The market build on this path rejects `genesis-open`.

# 11. Disaster Recovery

| Store | Recovery source | What this repository automates |
|---|---|---|
| Funds and program state | DU-CHAIN | Nothing on the host restores chain accounts |
| Fill | `RECEIPT_DIR` and both journal directories | The gateway writes them. No copy to another host is configured |
| Projections | Rebuild by the embedded indexer from the chain | The poller runs inside DU-API |
| Catalog | DU-PG data directory | No `pg_dump` timer is installed |
| Notification | The heartbeat file and `NOTIFY_DIR` | Recreated empty if deleted. History in the deleted files is not restored |
| Evidence bytes | `EVIDENCE_DIR` or the default `tmp/evidence` | No second copy |
| Operator key | The key file the operator placed | Not generated by prep |

OPS-ARCH-CPM-001 is the operational view of the same sources. This baseline does not define a numeric recovery-time objective. SYS-ARCH-CPM-001 §9 refused a service-wide recovery-time number, and this phase does not add one.

# 12. Monitoring and Operations

Process health, the operations read, logs, and the heartbeat file are specified in OPS-ARCH-CPM-001. This deployment adds no metrics scraper, no pager, and no tracing collector.

The restart script's health check is process liveness. An operator judges the keeper on `/ops`, which reads `GET /v1/ops/status`. That screen is read-only. SYS-OP-001.

# 13. Placement decisions

| ID | Decision |
|---|---|
| DEC-DEP-001 | One Linux host runs DU-WEB, DU-API, DU-GW, DU-PG, DU-FILE, and DU-KEEPER. DU-CHAIN stays on the target cluster. |
| DEC-DEP-002 | The indexer is embedded in DU-API. No second indexer process is started. |
| DEC-DEP-003 | No Kubernetes, no application container, no broker, no HSM, and no load balancer is selected. |
| DEC-DEP-004 | The keeper is required for keeper liveness and is not a child of the three-process restart. |
| DEC-DEP-005 | Public HTTPS is an operator front outside the repository. Loopback without that front is a complete host. Browsers off the host need the front and a web rebuild that bakes the public URLs. |
