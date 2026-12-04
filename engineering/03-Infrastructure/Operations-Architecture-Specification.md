# Operations Architecture Specification

**Document ID:** OPS-ARCH-CPM-001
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
| 1.0.0 | 2026-12-03 | Infrastructure Architect | Health, logs, backup, and recovery for the single-host deployment. |
| 1.0.1 | 2026-12-03 | Infrastructure Architect | Closed A-003. A stale heartbeat does not clear `keeper_ok`. A zero lag is not a fresh index. |
| 1.0.2 | 2026-12-03 | Infrastructure Architect | Closed the text of B-004. An unset `KEEPER_KEYPAIR` loads `$HOME/.config/solana/id.json`. The baseline key is `KEEPER_KEYPAIR`. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Infrastructure Lead | Approved | 2026-12-03 |
| Technical Reviewer | Architecture Reviewer | Complete | 2026-12-03 |
| Approver | Infrastructure Lead | Approved | 2026-12-03 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| DEP-ARCH-CPM-001 | Deployment Architecture Specification | 1.0.2 |
| NET-ARCH-CPM-001 | Network Architecture Specification | 1.0.2 |
| INF-SPEC-CPM-001 | Infrastructure Specification | 1.0.2 |
| SYS-ARCH-CPM-001 | System Architecture Specification | 1.0.3 |
| SYS-REQ-CPM-001 | System Requirements Specification | 1.0.3 |
| ADR-CPM-001 | Architecture Decision Records | 1.0.3 |

# 1. Introduction

## 1.1 Purpose

Define how operators see the running system and how each store is recovered. Procedures that repeat the shell scripts stay in those scripts. This document records the operational model. A deployment runbook is a later operations document and is not this baseline.

## 1.2 Scope

The signals the build already exposes, the log files the restart script creates, the keeper lease, and the recovery source for each store. No monthly availability percentage and no recovery-time number are added. SYS-NFR-004. SYS-ARCH-CPM-001 §9.

## 1.3 References

`GET /v1/health` in `crates/services/readpath/src/api.rs` and `crates/services/gateway/src/lib.rs`. `GET /v1/ops/status` in the Market API. `scripts/keeper-standby.py`. `scripts/staging-on-server.sh`.

# 2. Operated set

The operated set is the one SYS-ARCH-CPM-001 §9 names: the fast path, the settlement chain, PostgreSQL, and one notification file placement. In deployment units that is DU-GW, DU-CHAIN, DU-API's embedded indexer, DU-PG, and the heartbeat file plus `NOTIFY_DIR` on DU-FILE. DU-WEB and DU-KEEPER are part of running the product. They do not add a second ledger.

# 3. Health checks

| Check | Caller | Pass | What a pass does not mean |
|---|---|---|---|
| `GET /v1/health` on DU-API | Restart script, up to 60 attempts, one second apart | HTTP success. Body includes `ok: true`, `slot`, and `pg` | The keeper is alive. The index is fresh. Catalog rows are correct |
| `GET /v1/health` on DU-GW | Same script | HTTP success. Body includes `ok: true`, `holds_keys: false`, and `receipts: durable-files` | A fill was accepted. The ER RPC is reachable |
| Web root | Same script | HTTP success | SIWS is configured. The baked API URL is reachable from a browser |
| `GET /v1/ops/status` | The read-only `/ops` screen | JSON including `keeper_ok`, heartbeat slot, time, last action, index lag, pool figures, `read_only: true`, and `withdraw_disabled: true`. The handler takes no credential | That `keeper_ok` is true. A missing heartbeat still returns HTTP success with `keeper_ok` false |

When the heartbeat file is missing, `keeper_ok` is false and the heartbeat slot, time, and last action are the empty defaults. That is the operator-visible not-healthy keeper. SYS-NFR-013. Trading does not roll back.

When the heartbeat timestamp is more than 120 seconds behind the host clock, `index_lag_slots` treats it as stale and returns 0. `keeper_ok` stays the `ok` field stored in the file. A stale heartbeat does not set `keeper_ok` to false. A lag of 0 is not evidence that the index is fresh. The comparison is not a pager rule, and this baseline does not turn it into an availability target.

# 4. Keeper operation

| Item | Rule |
|---|---|
| Start | The operator runs `scripts/keeper-standby.py`. The three-process restart does not |
| Active work | The process that holds the lease runs `cpm keeper --once` |
| Lease | `KEEPER_LEASE_PATH`. Default `tmp/keeper-lease.json`. TTL `KEEPER_LEASE_SECS`, default 30 |
| Standby | A second process that sees the same lease file waits |
| Chain URL | `ER_URL`, not `ER_RPC` |
| Key | `KEEPER_KEYPAIR` is required. If unset, the spawned `cpm` command has no `--keypair` and loads `$HOME/.config/solana/id.json`. This baseline does not use that file. NET-CON-006 |
| Heartbeat | `KEEPER_HEARTBEAT_PATH` must be the path DU-API reads |
| Screen | `/ops` does not halt, commit, undelegate, close, or checkpoint |

`docs/ops-keeper-ha.md` is the operator note for two processes. The placement constraint is DEC-DEP-001 and NET-ARCH-CPM-001 §8.

# 5. Logging

| File | Writer |
|---|---|
| `$ROOT/var/log/market-api.log` | DU-API stdout and stderr |
| `$ROOT/var/log/gateway.log` | DU-GW |
| `$ROOT/var/log/web.log` | DU-WEB |

The restart script appends. It does not rotate. A failed health wait prints the last 80 lines of that log and exits. Keeper stdout is the terminal or the supervisor the operator used. The script does not create `keeper.log`.

No log collector is deployed.

# 6. Alerting and tracing

Alerting is the operator reading `/ops` and the three log files. No alert destination, on-call product, or threshold product is selected.

Distributed tracing is not selected. ADR-006. A request is not given a trace id by this baseline.

# 7. Backup and restoration

| Store | Backup the repository installs | Restoration |
|---|---|---|
| Chain accounts | None | Remains on the cluster. Host restore does not recreate accounts |
| PostgreSQL | None. The data directory is the only copy | Start PostgreSQL with that directory, or restore a dump the operator took outside this repository. Projections may be rebuilt by the indexer. Catalog rows have no chain rebuild procedure |
| Receipts and both journal directories | None. Two journal directories are two copies on the same disk | A missing directory is a missing copy. The restart script creates empty directories |
| Heartbeat and inbox | None | A new file starts when the keeper or an inbox writer next runs. Old events in a deleted file are not recovered |
| Evidence files | None | Default directory `tmp/evidence` unless `EVIDENCE_DIR` is set |
| Keys | None | The operator replaces the file. Prep does not generate a key |

Taking a database dump or copying a directory to another disk is an operator action. It is not a unit in this baseline. INF-SPEC-CPM-001 §8.

# 8. Restart and rollback

Restart of DU-API, DU-GW, and DU-WEB is `staging-on-server.sh` with build or restart flags. The script kills the pid, then starts the new process. It does not drain connections.

Rollback of those three is a rebuild from the source tree the operator checks out. There is no stored previous release.

Rollback of a program is a further `solana program deploy`. Process restart does not change the program on the cluster.

PostgreSQL is not restarted by that script. A database restore is a PostgreSQL operation on DU-PG, then a Market API start so the embedded indexer can run.

# 9. Scaling and maintenance

Scaling actions are DEP-ARCH-CPM-001 §7. Maintenance that changes `NEXT_PUBLIC_*` includes a web rebuild. Maintenance that changes `RPC_URL` or `DATABASE_URL` includes a process restart. Maintenance that changes keeper destinations includes exporting `ER_URL` and `KEEPER_KEYPAIR` in the keeper's environment.

# 10. Operational constraints

| ID | Constraint |
|---|---|
| OPS-CON-001 | Process health and keeper health are different signals. |
| OPS-CON-002 | No metrics, tracing, paging, or backup timer is part of this baseline. |
| OPS-CON-003 | The keeper is operated as its own process. |
| OPS-CON-004 | `/ops` stays read-only. Withdraw, close, checkpoint, and alert stay off that screen. |
| OPS-CON-005 | Recovery does not invent a second site or a numeric recovery objective. |
