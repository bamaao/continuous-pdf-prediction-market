# Infrastructure Specification

**Document ID:** INF-SPEC-CPM-001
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
| 1.0.0 | 2026-12-03 | Infrastructure Architect | Host, storage, database, and toolchain requirements for the deployment baseline. |
| 1.0.1 | 2026-12-03 | Infrastructure Architect | Closed B-003. Prep does not pin PostgreSQL 16. The major remains the G2 operating requirement. |
| 1.0.2 | 2026-12-03 | Infrastructure Architect | Closed the text of B-004. The keeper baseline key is `KEEPER_KEYPAIR`, not the CLI default `$HOME/.config/solana/id.json`. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Infrastructure Lead | Approved | 2026-12-03 |
| Technical Reviewer | Architecture Reviewer | Complete | 2026-12-03 |
| Approver | Infrastructure Lead | Approved | 2026-12-03 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| TECH-ARCH-CPM-001 | Technology Architecture Specification | 1.0.3 |
| DEP-ARCH-CPM-001 | Deployment Architecture Specification | 1.0.2 |
| NET-ARCH-CPM-001 | Network Architecture Specification | 1.0.2 |
| ENV-SPEC-CPM-001 | Environment Specification | 1.0.2 |
| OPS-ARCH-CPM-001 | Operations Architecture Specification | 1.0.2 |

# 1. Introduction

## 1.1 Purpose

State the infrastructure the deployment units need. This document names what the host must provide. It does not select a cloud account or a node size that the repository does not name.

## 1.2 Scope

The application host, its toolchain, PostgreSQL, local directories, and the external chain endpoints. Monitoring products that are not dependencies are listed so they are not assumed.

## 1.3 References

`scripts/staging-prep-ubuntu.sh`, `scripts/staging-prep-centos.sh`, `infra/docker-compose.readpath.yml`, TECH-ARCH-CPM-001 §3.

# 2. Compute

| Item | Requirement |
|---|---|
| Operating system | Linux. Ubuntu or Debian through `staging-prep-ubuntu.sh`. CentOS, RHEL, Rocky, or Alma 8 or 9 through `staging-prep-centos.sh`. Each script refuses the other family |
| Windows | Not an application host |
| Count | One application host for staging and for production. One Linux admin host may sync and SSH. The admin host does not run the market processes |
| Service manager | The distro PostgreSQL service. Application processes are pid files, not shipped systemd units |
| Privilege | The deploy user owns `/opt/cpm` and can sudo package installation during prep |

The repository does not state a CPU count, a memory size, or a disk size. No such number is invented here. The host must be able to run `cargo build --release` for `cli`, `gateway`, and `readpath`, `cargo-build-sbf` for four programs, and `npm run build` in `apps/web`.

# 3. Toolchain

Prep installs or expects:

| Tool | Use |
|---|---|
| build tools, pkg-config, OpenSSL headers, clang, cmake, git, curl, ca-certificates, rsync, OpenSSH client | Build and sync |
| Node.js 20 or newer and npm | The web app. Ubuntu prep installs NodeSource 20 when the installed Node major is below 20 |
| rustup and cargo | The Rust workspace |
| Solana CLI and `cargo-build-sbf` | Program build. Ubuntu prep installs from `https://release.anza.xyz/stable/install` when `cargo-build-sbf` is missing |
| PostgreSQL server, client, and `libpq` development headers | DU-PG and the sqlx build |
| Python 3 | `scripts/keeper-standby.py`. Prep does not install a separate Python. The host's Python 3 is the runtime |

Versions of Anchor, Axum, sqlx, Next.js, and the Solana crates stay in TECH-ARCH-CPM-001. This document does not restate them as a second baseline.

# 4. Container infrastructure

Application processes are not container images. No Kubernetes cluster, no app Dockerfile, and no orchestrator are selected. DEC-DEP-003.

`infra/docker-compose.readpath.yml` runs `postgres:16` for local development, with database `cpm`, user `postgres`, password `cpm`, and a named volume `cpm-pg`. That file is not invoked by `staging-on-server.sh`.

# 5. Storage

Host directories created by the restart script:

| Path | Content |
|---|---|
| `$ROOT/var/log` | `market-api.log`, `gateway.log`, `web.log` |
| `$ROOT/var/run` | Pid files |
| `NOTIFY_DIR` or `$ROOT/var/notify` | Inbox log |
| `JOURNAL_REPLICA_DIR` or `$ROOT/var/journal-replica` | Journal copy |
| `JOURNAL_OBJECT_DIR` or `$ROOT/var/journal-object` | Journal copy |
| `RECEIPT_DIR` or `$ROOT/var/receipts` | Fill receipts |
| `/opt/cpm/keys` | Created by prep. The deployer key is placed by the operator |

Not created by the restart script unless the variable is set and the script's `mkdir` list includes it:

| Path | Fact |
|---|---|
| Evidence | Default `tmp/evidence` under the working directory. `EVIDENCE_DIR` is absent from the example runtime file |
| Keeper lease | Default `tmp/keeper-lease.json`. The script does not create `/var/lib/cpm` |
| Heartbeat file | The example path is `/opt/cpm/var/keeper-heartbeat.json`. The parent `var` directory is created. The file appears when the keeper writes it |

No object-storage product is selected. TECH-ARCH-CPM-001 §3.5. Evidence bytes are files.

# 6. Database infrastructure

| Item | Baseline |
|---|---|
| Product | PostgreSQL. TECH-ARCH-CPM-001 §3.3 requires major 16. The driver does not pin the server |
| Staging install | Distro metapackage `postgresql` or `postgresql-server`, enabled with the service manager. The package name does not select major 16. The host meets this baseline only when the installed server is 16 |
| Local install | Compose file above, or a server the developer already runs |
| Name | Database `cpm` |
| Network | `127.0.0.1:5432` for the staging URL |
| Replica | None |
| Pooler | None |

A developer machine may already have another PostgreSQL major bound to 5432. `.env.example` warns not to start the compose database in that case. That machine is not DU-PG for staging or production.

# 7. Messaging infrastructure

None. DEP-ARCH-CPM-001 §3.6.

# 8. Monitoring, logging, and backup infrastructure

| Need | What is installed |
|---|---|
| Process liveness | HTTP handlers already in the binaries. No agent |
| Operator signals | `GET /v1/ops/status` and the `/ops` screen |
| Logs | Plain files under `$ROOT/var/log` |
| Metrics, traces, log shipping | Not installed. OpenTelemetry, Prometheus, Grafana, and Loki are not workspace dependencies |
| Backup job | Not installed. Recovery sources are DEP-ARCH-CPM-001 §11 |

# 9. External infrastructure dependencies

| Dependency | Baseline |
|---|---|
| Solana L1 RPC | Required. Staging example is `https://api.devnet.solana.com`. Production uses the cluster the operator sets. The repository does not pin a production provider |
| MagicBlock ER RPC | Required for the gateway and for session fills. Staging example is `https://devnet.magicblock.app` |
| Circle USDC mint | The mint of that cluster |
| DNS and TLS front | Optional. Not a dependency of the host processes |

# 10. Capacity and cost

No cloud SKU, instance type, or price is selected. A cost estimate is not required for this baseline, because there is no purchased node count to price. Chain RPC cost is the operator's contract with that RPC and is not calculated here.

# 11. Infrastructure constraints

| ID | Constraint |
|---|---|
| INF-CON-001 | One Linux application host. No cluster scheduler. |
| INF-CON-002 | Staging and production use PostgreSQL 16. Prep does not pin the major. The operator confirms the server is 16 before the host is treated as this baseline. |
| INF-CON-003 | Fill durability is local directories plus the chain, not a broker or an object store. |
| INF-CON-004 | The password in `infra/local-pg-role.sql` is `cpm` and is in the repository. Protection of the database is FW-001, not secrecy of that password. |
| INF-CON-005 | Key files are operator-placed under `/opt/cpm/keys` or the path in `SOLANA_KEYPAIR`. Prep does not generate them. The keeper baseline key is `KEEPER_KEYPAIR`. If that variable is unset, `cpm` loads `$HOME/.config/solana/id.json`. That file is not this baseline. NET-CON-006. |
