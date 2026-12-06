# Deployment and Operations Runbook

**Document ID:** OPS-RUN-CPM-001
**Version:** 1.3.0
**Status:** In Review
**Owner:** Release Engineer
**Author:** Release Engineer
**Reviewers:** QA Lead
**Created:** 2026-12-05
**Last Updated:** 2026-12-06

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-05 | Release Engineer | Procedures taken from the baselined operations architecture and the staging scripts. This phase did not run them. |
| 1.1.0 | 2026-12-05 | Release Engineer | Records the WSL run that stopped on a missing runtime file. |
| 1.2.0 | 2026-12-06 | QA Engineer | Records `STAGING_OK` and the validator load of `target/deploy` objects built without `genesis-open`. |
| 1.3.0 | 2026-12-06 | Release Engineer | §1.3, §8, and §9 record the same run: `STAGING_OK`, the `/ops` body, and the screen journeys on `target/deploy/market.so` `d3d18af5`. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Release Engineer | Draft | 2026-12-05 |
| Technical Reviewer | QA Lead | Pending |  |
| Approver | Release Authority | Pending |  |

Writing the procedure is not a validation of the procedure. §1.3, §8, and §9 record the 2026-12-06 run that printed `STAGING_OK`, captured `/ops`, and finished UJ-001 through UJ-005 on `target/deploy/market.so`.

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| OPS-ARCH-CPM-001 | Operations Architecture Specification | 1.0.2 |
| ENV-SPEC-CPM-001 | Environment Specification | 1.0.2 |
| DEP-ARCH-CPM-001 | Deployment Architecture Specification | 1.0.2 |
| REL-CPM-001 | Release Management | 1.0.0 |
| SEC-CPM-001 | Security Specification | 1.0.4 |

# 1. Introduction

## 1.1 Purpose

State the repeatable steps an operator uses to deploy and recover the single-host system. The steps are the ones already in `deploy/README.md`, `scripts/staging-on-server.sh`, and OPS-ARCH-CPM-001. This runbook does not add a second deployment design.

## 1.2 Scope

Staging and the production shape ENV-SPEC-CPM-001 §5 describes. Development on Windows is out of scope. The script comments refuse Windows.

## 1.3 Execution state

On 2026-12-06 the market program was rebuilt with `cargo-build-sbf --manifest-path programs/market/Cargo.toml` and `MARKET_BUILD_FEATURES` unset. `target/deploy/market.so` sha256 is `d3d18af5db253d4e3dd0d6d1eaf50b514a2c7cf46325eecca87e944136f1b716`, 1,354,360 bytes. `GENESIS_AUTHORITY` in that build is `Co47jLRRZ37hJMQCum6exLJwqPyNa9xS6ay4UZ9KvLMH`, the staging deployer. The placeholder `Gen1111111111111111111111111111111111111111` remains the rejected constant.

A new `solana-test-validator` on port 8899, ledger `/tmp/cpm-staging-ledger`, loads `target/deploy/vault.so`, `market.so`, `resolution.so`, and `risk.so`. `tmp/cpm-g7-sbf/market.so` is not loaded.

`init_protocol` on that market object: signer `ExNwWWeD2yfSek6RQXKunfQ2WF5oFFQx6Y7e8CLeoeBB` was refused with NotOfficial 6039 at `programs/market/src/lib.rs:151`. The log names that signer on the left and `Co47jLRRZ37hJMQCum6exLJwqPyNa9xS6ay4UZ9KvLMH` on the right. The deployer then succeeded: signature `3JrRdPJWJDmB7j9RXKwH2ePppvvCd96s2ZhzeDiggRqNKTsmQPAnVXBjxjjU9QTYJNxeVMby69sUeMgtZ1vZ4gDu`, protocol `5qpqkJuUwt8dKroGvKrrhzv3DSDKojdqCWCjGFhGPKq1`.

`scripts/staging-on-server.sh` then ran with `STAGING_REMOTE_BUILD=0`, `STAGING_DEPLOY_PROGRAMS=0`, and `STAGING_CHAIN_BOOTSTRAP=0`. It printed `STAGING_OK` and exited 0. The market sha256 was unchanged. The Market API process for the screen run had `PROTOCOL_REPORT_WINDOW_SECS=90` and `PROTOCOL_CHALLENGE_SECS=8`. Program deploy and chain bootstrap stayed off. The 2026-12-05 run that stopped on a missing runtime file is the earlier record in version 1.1.0.

UJ-001 through UJ-005 then ran on that same market object. `tmp/playwright-lifecycle/report.md` generated 2026-12-06 07:17:27 UTC has verdict PASS. Gaussian market `GT5mMufjvxy2yGxVLvD1Aw25pzGEsE7VZko58DarE8T4` went through create+review, open-session, trade confirmed, auction-quote, wait-close, resolve+settle Lock ρ, lp-claims, platform-claims, and portfolio `claim_buttons=0`. The ops step is `ops-read`. The payer was `Co47jLRRZ37hJMQCum6exLJwqPyNa9xS6ay4UZ9KvLMH`. That market is the first board in the §8 status body.

# 2. System Overview

The operated set is OPS-ARCH-CPM-001 §2: the fast path, the settlement chain, PostgreSQL, and one notification file placement. Deployment units in that document are DU-GW, DU-CHAIN, DU-API with its embedded indexer, DU-PG, and DU-FILE for the heartbeat and `NOTIFY_DIR`. DU-WEB and DU-KEEPER run with the product. They are not a second ledger.

The restart script starts market-api, gateway, and web. It does not start the keeper. OPS-ARCH-CPM-001 §4. The operator starts `scripts/keeper-standby.py` separately.

# 3. Deployment Prerequisites

| Prerequisite | Source |
|---|---|
| Linux host. Ubuntu/Debian or CentOS/RHEL/Rocky/Alma | `deploy/README.md`. Prep scripts refuse the other family |
| Passwordless sudo for the prep user when prep is remote | `deploy/README.md` |
| `cargo`, `cargo-build-sbf`, `npm`, and `solana` on the host when the script builds | `scripts/staging-on-server.sh` `need_cmd` |
| `deploy/runtime.env` present | The script exits when the file is missing |
| `CPM_ENV` is `staging`, `production`, or `prod` | The script exits on any other value, including `local` and unset |
| `ALLOW_MEMORY_ONLY` is not `1` | The script exits when it is `1` |
| `RPC_URL`, `ER_RPC`, `DATABASE_URL`, `PLATFORM_PUBKEY`, `SIWS_SECRET`, and `SOLANA_KEYPAIR` are set | The script requires each name |
| The keypair file named by `SOLANA_KEYPAIR` exists | The script exits when it does not |
| PostgreSQL is already reachable at `DATABASE_URL` | The script does not start PostgreSQL |

One-time package install is `scripts/staging-prep-ubuntu.sh` or `scripts/staging-prep-centos.sh`, directly or through `scripts/deploy-staging.sh --prep-ubuntu` or `--prep-centos`.

# 4. Environment Configuration

| `CPM_ENV` | What the operator prepares |
|---|---|
| `staging` | `deploy/runtime.env` from `deploy/runtime.env.example`. Test Solana L1 and MagicBlock test ER. `VAULT_FEATURES_DEVNET=1` while the test L1 uses Circle devnet USDC |
| `production` or `prod` | The same script. Different database URL, key directory, notification directory, heartbeat path, journal directories, receipt directory, and chain endpoints from staging. ENV-SPEC-CPM-001 §5. `VAULT_FEATURES_DEVNET=0` when the cluster uses the mainnet mint |

`MARKET_BUILD_FEATURES` must not enable `genesis-open`. The script exits when that string is present.

Listeners default to loopback: Market API `127.0.0.1:8080`, gateway `127.0.0.1:8081`, web `127.0.0.1:3000`.

# 5. Secrets and Credentials

Values are not written in this runbook.

| Secret | Where it lives | In git |
|---|---|---|
| `SIWS_SECRET` | `deploy/runtime.env` on the host, then the web process environment | No |
| Deployer keypair | Path in `SOLANA_KEYPAIR`. Example `/opt/cpm/keys/deployer.json` | No |
| Program keypairs | `$ROOT/keys/<program>-keypair.json` when a first deploy uses them | No |
| Keeper key | `KEEPER_KEYPAIR` in the keeper's environment. The baseline does not use `$HOME/.config/solana/id.json` | No |
| PostgreSQL password | Inside `DATABASE_URL` on the host | No, for staging and production |
| SSH identity | Admin host | No |

No HSM and no KMS product is selected. ENV-SPEC-CPM-001 §7. A leaked `SIWS_SECRET` is rotated. Issued cookies then fail verification. A leaked keeper key is replaced as the deployed keeper key. SEC-CPM-001 §15.

# 6. Deployment Procedures

From a Linux admin host, after `deploy/staging.env` names `STAGING_SSH` and `STAGING_REMOTE_DIR`:

1. `bash scripts/deploy-staging.sh` syncs source and runs the remote script.
2. Optional flags in `deploy/README.md`: `--sync-only`, `--build-only`, `--restart-only`, `--with-programs`, `--bootstrap-chain`.

On the host, `bash scripts/staging-on-server.sh` does the following when the matching switch is on. Defaults are build on, restart on, program deploy off, chain bootstrap off.

1. Source `deploy/runtime.env` and reject a bad environment, as §3.
2. Create `var`, `var/run`, `var/log`, and the notify, journal, and receipt directories when they are absent.
3. When building: `cargo build --release -p cli -p gateway -p readpath`, then `cargo-build-sbf` for vault, market, resolution, and risk. Vault receives `--features devnet` when `VAULT_FEATURES_DEVNET` is `1`. The same build then runs `npm ci` when `apps/web/package-lock.json` exists, otherwise `npm install`, and then `npm run build` in `apps/web`.
4. When program deploy is on: `solana program deploy` for vault, market, resolution, and risk. A keypair file under `keys/` is a deploy with that program id. A missing keypair file is an upgrade of the id already in the script.
5. When chain bootstrap is on: `cpm vault-init`, `cpm protocol-init`, and `cpm committee init --m 1`. The script continues if one of those commands returns non-zero (`|| true`).
6. When restarting: stop market-api, gateway, and web from their pid files, then start the three processes. The stop path sends `kill`, waits one second, then `kill -9`. It does not drain connections.

The 2026-12-06 run recorded in §1.3 rebuilt market without `genesis-open`, restarted the three processes, and left program deploy and chain bootstrap off. `scripts/deploy-staging.sh` was not run. `init_protocol` was a separate `cpm protocol-init` on the loaded `target/deploy/market.so`.

# 7. Database Migration Procedures

There is no migration command in `staging-on-server.sh`. Market API startup calls `open_required_pool`, which calls `pg_migrate_and_load`. That function connects to `DATABASE_URL` and runs `migrate_projections` and `migrate_journals`.

G6 worktree §2 and §13.4 record that those functions created thirteen public tables on a temporary PostgreSQL 17 cluster, and that the migrate sources last changed in commit `09f32ce`, an ancestor of `b30f3eb`. This phase did not open a new cluster and did not re-apply the functions.

A column added with a default remains after a process rollback. REL-CPM-001 §5. The operator does not drop those columns as part of a restart.

# 8. Health Verification

After restart, the script calls `wait_http` three times, up to 60 attempts, one second apart:

| Check | URL | Pass recorded by the script |
|---|---|---|
| market-api | `http://$LISTEN_API/v1/health` | `curl -fsS` succeeds |
| gateway | `http://$LISTEN_GW/v1/health` | `curl -fsS` succeeds |
| web | `http://$WEB_HOSTNAME:$WEB_PORT/` | `curl -fsS` succeeds |

A timeout prints the last 80 lines of that process log and exits 1. Success prints `STAGING_OK` and the URLs.

OPS-ARCH-CPM-001 §3 states what those health bodies contain and what a pass does not mean. The script's `curl -fsS` checks HTTP success. It does not read `keeper_ok`. Keeper health is `GET /v1/ops/status` on the Market API. A missing heartbeat leaves `keeper_ok` false and still returns HTTP success. The restart script does not request that route.

The §1.3 invocation printed `STAGING_OK` and exited 0. After that line, `http://127.0.0.1:3000/ops` returned HTTP 200. `http://127.0.0.1:8080/v1/health` returned `ok: true`, `pg: true`. `http://127.0.0.1:8080/v1/ops/status` at slot 1120 returned `pg: true`, `boards: 2`, `c_r_total: 200`, `c_p_pool: 20`, `cover_pool: 0`, `keeper_ok: false`, `read_only: true`, `withdraw_disabled: true`, and `create_platform` `Co47jLRRZ37hJMQCum6exLJwqPyNa9xS6ay4UZ9KvLMH`. One board is `GT5mMufjvxy2yGxVLvD1Aw25pzGEsE7VZko58DarE8T4`. `read_only` and `withdraw_disabled` are constants in the status handler. `keeper_ok` is false because the script does not start the keeper.

# 9. Monitoring and Alerting

Alerting is the operator reading `/ops` and the three log files. OPS-ARCH-CPM-001 §6. No alert destination, on-call product, threshold product, or trace id is selected. Logs are appended at `$ROOT/var/log/{market-api,gateway,web}.log`. The script does not rotate them and does not create `keeper.log`.

This model was shown on the running target in §1.3. `/ops` returned HTTP 200, and `/v1/ops/status` returned the body in §8. The three process logs exist at `var/log/market-api.log`, `var/log/gateway.log`, and `var/log/web.log`.

# 10. Scaling Procedures

Scaling actions stay in DEP-ARCH-CPM-001 §7. This runbook does not add hosts. A change to `NEXT_PUBLIC_*` needs a web rebuild. A change to `RPC_URL` or `DATABASE_URL` needs a process restart. A change to keeper destinations needs `ER_URL` and `KEEPER_KEYPAIR` in the keeper environment. The gateway and Market API in the restart script receive `ER_RPC`. The keeper uses `ER_URL`. OPS-ARCH-CPM-001 §4.

# 11. Backup Procedures

The repository installs no backup job. OPS-ARCH-CPM-001 §7.

| Store | What the operator has from this repository |
|---|---|
| Chain accounts | Remain on the cluster. A host restore does not recreate them |
| PostgreSQL | The data directory is the only copy the repository provides. A dump is an operator action outside the unit |
| Receipts and both journal directories | Two directories on the same disk. No second copy is taken by the script |
| Heartbeat and inbox | No backup. A new file starts on the next write |
| Keys | No backup. The operator replaces a lost file |

# 12. Recovery Procedures

| Loss | Recovery the baseline states |
|---|---|
| market-api, gateway, or web process | Restart through `staging-on-server.sh`. The indexer may rebuild projections. Catalog rows have no chain rebuild procedure |
| PostgreSQL data directory | Restore a dump the operator took, then start Market API so the indexer can run |
| One journal directory | The other directory is the remaining copy, and only if it is still on the disk. The restart script creates an empty directory when the path is missing |
| Heartbeat file | The next keeper write starts a new file. Deleted events are not recovered |
| Keeper process | Start `scripts/keeper-standby.py` again. Trading does not roll back because the keeper is down |
| False projection | Rebuild from chain accounts. Do not edit `market_proj` into a receipt. SEC-CPM-001 §15 |

`scripts/monthly-durability-drill.md` describes an indexer stop, a keeper failover, an ER stop, and a PostgreSQL stop. Its record table is empty. This phase did not run that drill.

# 13. Rollback Procedures

| Object | Procedure |
|---|---|
| market-api, gateway, web | Check out the source revision to restore, run the same script, and restart. No previous release binary is stored |
| Chain program | A further `solana program deploy` of the previous binary. Process restart does not change the program on the cluster. The script does not keep that previous binary |
| Database columns added with a default | Left in place. REL-CPM-001 §5 |

There is no git tag to name a previous release. REL-NOTE-CPM-001 §4.

# 14. Incident Response

| Event | Action |
|---|---|
| `SIWS_SECRET` leaked | Rotate the secret. Existing cookies fail verification |
| Keeper key leaked | Replace `KEEPER_KEYPAIR`. The new key is the only checkpoint signer. It is not a change of market creator |
| Health wait fails | Read the last 80 lines the script prints, correct the configuration, and restart |
| `/ops` shows `keeper_ok` false | The heartbeat file is missing or the stored `ok` field is false. Start or repair the keeper. Do not withdraw from that screen |
| Staging data reused as production | Stop. ENV-SPEC-CPM-001 §5 forbids a shared database, key, or notification directory |

`/ops` stays read-only. OPS-CON-004.

# 15. Troubleshooting

| Symptom | Where to look |
|---|---|
| Script exits before build | The message names the missing variable, the bad `CPM_ENV`, `ALLOW_MEMORY_ONLY`, or the missing keypair file |
| `FATAL: MARKET_BUILD_FEATURES must not enable genesis-open` | Unset that feature and rebuild |
| `missing command` | Install the named tool. Prep is per distro family |
| `timeout waiting for` | The matching log under `var/log` |
| Market API exits on database connect | `DATABASE_URL` and the PostgreSQL server. Memory-only is refused in this environment |
| Keeper idle while the three processes are up | Expected until the operator starts the keeper |

# 16. Operational Contacts

The repository names no person and no on-call roster. OPS-ARCH-CPM-001 §6 selects no alert destination. The operator is the account that holds the host and the deployer key. This phase does not invent a name or a telephone number.
