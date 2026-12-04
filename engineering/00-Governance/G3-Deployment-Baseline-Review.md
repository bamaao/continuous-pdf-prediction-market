# Gate G3 — Deployment Baseline Review

**Document ID:** G3-CPM-001
**Version:** 1.5.0
**Status:** Recorded
**Owner:** Infrastructure Lead
**Author:** Architecture Reviewer
**Reviewers:** Architecture Reviewer
**Created:** 2026-12-03
**Last Updated:** 2026-12-03

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-03 | Architecture Reviewer | Independent review of the Phase 3 candidate set at 1.0.0. Document review is Rework Required. Gate P4 is not passed. Baseline G3 is not established. |
| 1.1.0 | 2026-12-03 | Architecture Reviewer | Independent re-review of the 1.0.1 set. B-001, B-002, and B-003 are closed. A-001 through A-005 are closed. The document review is Approved. Gate P4 stays BLOCKED on the Infrastructure Lead. Baseline G3 is not established. |
| 1.2.0 | 2026-12-03 | Architecture Reviewer | Independent re-review of the same 1.0.1 set. B-004 is open. The document review is Rework Required. Gate P4 is FAIL. Baseline G3 is not established. |
| 1.3.0 | 2026-12-03 | Infrastructure Architect | Author wrote the B-004 correction into the 1.0.2 documents. This entry does not re-run the Deployment Architecture review and does not pass Gate P4. Baseline G3 is not established. |
| 1.4.0 | 2026-12-03 | Architecture Reviewer | Independent review of the 1.0.2 set. B-004 is closed. The document review is Approved. Gate P4 stays BLOCKED on the Infrastructure Lead. Baseline G3 is not established. |
| 1.5.0 | 2026-12-03 | Infrastructure Lead | The user approved the passed review. Gate P4 is PASS. Baseline G3 is established. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Infrastructure Lead | Approved | 2026-12-03 |
| Technical Reviewer | Architecture Reviewer | Complete | 2026-12-03 |
| Approver | Infrastructure Lead | Approved | 2026-12-03 |

Review 1.4.0 is the document review of the 1.0.2 set. Version 1.5.0 records the approval the user gave after that review found no blocking defect. It is not a new document review. The agent did not invent a second review or a personal name. Version 1.3.0 remains the author's correction record.

## Related Documents

| Document ID | Document Title | Version reviewed |
|---|---|---|
| ENG-METH-STD-001 | Product-to-Engineering Development Methodology & Documentation Standard | 1.1.0 |
| ENG-DOC-STD-001 | Engineering Document Templates & Standards | 1.1.0 |
| ENG-WF-STD-001 | Engineering Workflow & AI Agent Orchestration Standard | — |
| G2-CPM-001 | Gate G2 — System Architecture Baseline Review | 1.8.0 |
| NET-ARCH-CPM-001 | Network Architecture Specification | 1.0.2 |
| DEP-ARCH-CPM-001 | Deployment Architecture Specification | 1.0.2 |
| INF-SPEC-CPM-001 | Infrastructure Specification | 1.0.2 |
| ENV-SPEC-CPM-001 | Environment Specification | 1.0.2 |
| SEC-ZONE-CPM-001 | Security Zone Specification | 1.0.2 |
| OPS-ARCH-CPM-001 | Operations Architecture Specification | 1.0.2 |

The 1.0.2 documents are Baselined. Approver rows are Approved. The approval annotation does not change placement or constraint text and does not open a new document version.

# 1. Decision

| Item | Result |
|---|---|
| Deployment Architecture review (templates §26.2 and §26.1) | **Approved** |
| Gate P4 Infrastructure Approval | **PASS** |
| Baseline G3 | **Established** |
| Infrastructure Lead decision | **Approved** |

Review 1.4.0 found no blocking defect. The user then directed approval. That direction closes Gate P4. It is not a new document review.

Baseline G3 is the set named in Related Documents. Those headers stay at 1.0.2. The six Phase 3 documents are **Baselined**.

# 2. What was reviewed

Baseline G2 is established. SYS-ARCH-CPM-001 and the other Phase 2 documents remain 1.0.3. Review 1.4.0 judged the 1.0.2 placement set. It did not execute product acceptance scenarios and it did not change a system requirement. Version 1.5.0 records the approval the user gave afterward.

Phase 3 required documents (methodology §5.7) are the same six files named above. Security Zone remains in the set: one host has loopback processes, key files, a database port, an SSH path, and external chain RPCs. No cloud SKU is selected. INF-SPEC-CPM-001 §10 records that no cost estimate is produced. That omission matches the workflow condition "where required".

The network template sections 1 through 10 and the deployment template sections 1 through 12 are present. Zone identifiers used by SEC-ZONE-CPM-001 are the zones in NET-ARCH-CPM-001 §3.

Checked against the repository at 1.0.2:

| Claim in the 1.0.2 set | Code or script |
|---|---|
| The Market API does not read `ER_RPC` or `ER_URL` | No match under `crates/services/readpath`. `scripts/staging-on-server.sh` still exports `ER_RPC` into that process. |
| The gateway reads `ER_RPC` | `crates/services/gateway/src/main.rs` |
| The keeper standby script reads `ER_URL`, default `http://127.0.0.1:7799`, and adds `--keypair` only when `KEEPER_KEYPAIR` is non-empty | `scripts/keeper-standby.py` |
| An omitted `--keypair` loads `$HOME/.config/solana/id.json` when `HOME` is set, and `load_kp` runs before `keeper_once` | `default_keypair`, `load_kp`, and `main` in `crates/cli/src/main.rs` |
| The example runtime file sets `ER_RPC` and `SOLANA_KEYPAIR` and does not set `ER_URL` or `KEEPER_KEYPAIR` | `deploy/runtime.env.example` |
| Compose user is `postgres`; role script user is `cpm` | `infra/docker-compose.readpath.yml`, `infra/local-pg-role.sql` |
| Prep installs `postgresql` or `postgresql-server` and does not pin major 16 | `scripts/staging-prep-ubuntu.sh`, `scripts/staging-prep-centos.sh` |
| `index_lag_slots` returns 0 when the heartbeat timestamp is more than 120 seconds old, and `keeper_ok` stays the file's `ok` field | `heartbeat_stale` and `ops_status` in `crates/services/readpath/src/api.rs` |
| `POST /v1/review` compares the reviewer string and does not check a wallet signature | `review_application` and `is_reviewer` |
| Gateway CORS is permissive and the body limit is 16 KiB | `crates/services/gateway/src/lib.rs` |
| Staging and production reject an empty `SIWS_SECRET` and reject the development sentinel | `apps/web/src/app/api/siws/verify/route.ts`, sentinel `dev-siws-not-for-prod` |
| Program ids and `--max-len 2000000` on the keypair deploy path | `scripts/staging-on-server.sh` |
| The Market API refuses `ALLOW_MEMORY_ONLY` when `CPM_ENV` forbids it | `crates/services/readpath/src/bin/market-api.rs` |

# 3. Closure of B-004

Review 1.2.0 required the default path to be named, and required the baseline to say that `KEEPER_KEYPAIR` is required because the CLI default is a different file.

| Location | Statement in 1.0.2 | Matches the code |
|---|---|---|
| NET-ARCH-CPM-001 NET-CON-006 | An unset `KEEPER_KEYPAIR` omits `--keypair`. `cpm` then loads `$HOME/.config/solana/id.json`. If the file exists, the keeper signs with it. If it does not, `cpm` fails after spawn. The standby script does not exit before spawn. This baseline requires `KEEPER_KEYPAIR`. That file is not `SOLANA_KEYPAIR`. | Yes. `run_keeper_once` appends `--keypair` only when `KEEPER_KEYPAIR` is non-empty. `main` calls `load_kp` for `Keeper`. `default_keypair` uses `$HOME/.config/solana/id.json` when `HOME` is set. `read_keypair_file` fails when the file is absent. |
| DEP-ARCH-CPM-001 §3.4 and the DU-KEEPER security cell | The baseline key is `KEEPER_KEYPAIR`. The CLI default file is not that key. The example runtime file does not set the name. | Yes. |
| SEC-ZONE-CPM-001 §5 | The keeper-tick credential is `KEEPER_KEYPAIR`. If unset, `cpm` signs with `$HOME/.config/solana/id.json` when that file exists. That path is not this baseline. | Yes. The missing-file failure is stated in the cited NET-CON-006. |
| OPS-ARCH-CPM-001 §4 | `KEEPER_KEYPAIR` is required. If unset, the spawned command has no `--keypair` and loads the CLI default file. | Yes. |
| ENV-SPEC-CPM-001 §7 | The keeper secret row requires `KEEPER_KEYPAIR` and names the CLI default. | Yes. |
| INF-SPEC-CPM-001 INF-CON-005 | Same split between `SOLANA_KEYPAIR`, `KEEPER_KEYPAIR`, and `$HOME/.config/solana/id.json`. | Yes. |

The six statements agree. Each shorter row cites NET-CON-006 where it does not repeat the missing-file branch.

Two code branches are outside the stated host and are not charged. `default_keypair` uses `USERPROFILE` only when `HOME` is absent. NET-CON-007 already excludes Windows as an application host. An empty `KEEPER_KEYPAIR` is also omitted by `if kp`, which is the same spawn path the unset sentence describes.

B-001, B-002, B-003, and A-001 through A-005 stay closed. The code checks in §2 still match those closures.

# 4. Blocking comments

None.

# 5. Deployment Architecture checklist

Source: templates §26.2. One failed item fails the review.

| Check | Result | Evidence |
|---|---|---|
| All deployment units are identified | Pass | DEP-ARCH §3 and §4. DU-WEB, DU-API, DU-GW, DU-KEEPER, DU-CLI, DU-PG, DU-FILE, and DU-CHAIN. No API-gateway product. No broker. The restart script does not start the keeper. |
| Logical-to-physical mapping is complete | Pass | §4 maps each unit to the logical component, runtime, host, zone, dependencies, scaling, availability, and security. The indexer stays inside DU-API. The eight contexts remain the eight in SYS-ARCH-CPM-001 §13.1. DU-GW's dependency cell names DU-CHAIN. NET-007 and DEP-ARCH §3.3 name `ER_RPC`. |
| Network topology is documented | Pass | NET-ARCH §3 and §4. One application host, loopback, SSH, and the external cluster. FIG-NET-001 includes the keeper and ends the SSH edge on the host. |
| Communication paths are identified | Pass | NET-001 through NET-011. The Market API uses `RPC_URL` and PostgreSQL. The gateway uses `RPC_URL` and `ER_RPC`. The keeper standby script uses `RPC_URL` and `ER_URL`. NET-ARCH §5.4 places the server-rendered calls on the baked Market API URL. |
| Infrastructure dependencies are identified | Pass | INF-SPEC. One Linux host, the toolchain the prep scripts install, local directories, and the two RPCs. Absent products are named as absent. |
| Environment separation is defined | Pass | ENV-SPEC. `local`, test runs, `staging`, and `production` or `prod` do not share database, keys, notification files, or chain endpoints. `ALLOW_MEMORY_ONLY` is refused outside local by the restart script and by `market-api`. |
| Security controls are specified | Pass | Loopback binds, FW-001 through FW-006, `POST /v1/review` kept off public ingress, and empty `REVIEWER_PUBKEYS` failing closed outside local match the code. B-004 is closed: the unset-`KEEPER_KEYPAIR` path names `$HOME/.config/solana/id.json` and requires `KEEPER_KEYPAIR`. |
| Reliability and recovery are addressed | Pass | No monthly availability percentage and no recovery-time number. Chain, receipts, journals, rebuildable projections, and catalog rows that have no chain rebuild are distinguished. No backup timer is claimed. A stale heartbeat does not clear `keeper_ok`. |
| Deployment constraints are established | Pass | DEC-DEP-001 through DEC-DEP-005. One host, embedded indexer, keeper as its own process, `genesis-open` refused, public HTTPS outside the repository. |
| The deployment architecture is consistent with the approved system architecture | Pass | Colocation does not merge contexts. Placement matches SYS-ARCH-CPM-001 §13.1. Journals stay files, which matches SYS-ARCH AP-001 and SYS-CON-007. TECH-ARCH-CPM-001 §3.3 also names "fill journal" in the PostgreSQL use cell. This set follows the system architecture and `crates/journal`, not that cell. TECH-ARCH §3.7 says review uses an operator allowlist. This set uses `REVIEWER_PUBKEYS`, which is what `is_reviewer` reads. Neither G2 wording is charged as a Phase 3 defect. |

§26.1 was applied to the same set. The six documents agree with one another at 1.0.2 and cite the G2 documents at 1.0.3. The keeper-key sentences are verifiable against `scripts/keeper-standby.py` and `crates/cli/src/main.rs`.

# 6. Phase exit criteria

Methodology §5.8:

| Criterion | Result |
|---|---|
| Logical components map to deployment units | Met. DEP-ARCH §4 |
| Network boundaries are defined | Met. NET-ARCH §3 |
| Communication paths are defined | Met |
| Infrastructure dependencies are identified | Met. INF-SPEC |
| Environment separation is defined | Met. ENV-SPEC |
| Security controls are defined | Met. B-004 is closed |
| Availability and recovery are addressed | Met. DEP-ARCH §8 and §11, OPS-ARCH |
| Deployment constraints are established | Met. DEP-ARCH §13 |

The same section requires the Deployment Architecture review to pass and Gate P4 to pass. Both have passed. Gate P4 passed by the approval recorded in version 1.5.0.

# 7. Approval decision

Review 1.4.0 found no blocking defect. The user then directed approval. That direction is the decision for the Infrastructure Lead. It is not a new document review, and it does not reopen B-004.

| Choice | Effect |
|---|---|
| Approve | Selected. Gate P4 is PASS. Baseline G3 is established at the 1.0.2 set named in Related Documents. |
