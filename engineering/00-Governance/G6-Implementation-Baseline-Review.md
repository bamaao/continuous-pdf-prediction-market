# Gate G6 — Implementation Baseline Review

**Document ID:** G6-CPM-001
**Version:** 1.2.0
**Status:** Recorded
**Owner:** Code Reviewer
**Author:** Code Reviewer
**Reviewers:** Code Reviewer
**Created:** 2026-12-04
**Last Updated:** 2026-12-04

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-04 | Code Reviewer | First checklist review of the Phase 6 set and of §8.4 against the working tree. Six blocking comments. Gate P8 fails. |
| 1.1.0 | 2026-12-04 | Code Reviewer | Independent re-review. The unit-test commands and both migrate functions were executed. Format, clippy, and settle-flow failed. Gate P8 fails. |
| 1.2.0 | 2026-12-04 | Software Engineer | Records the corrections in §8. This entry is not a checklist review and it does not sign Gate P8. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Code Reviewer | Complete | 2026-12-04 |
| Technical Reviewer | Code Reviewer | Complete | 2026-12-04 |
| Approver | Software Architect | Pending |  |
| Code Reviewer independent of the implementing agent | Reviewed, not approved | 2026-12-04 |  |

This session did not author the implementation or G6 1.0.0. That separation is the independent review required by workflow §5.4. The review does not approve the tree. No personal name is invented. No one has approved Gate P8.

## Related Documents

| Document ID | Document Title | Version reviewed |
|---|---|---|
| ENG-METH-STD-001 | Product-to-Engineering Development Methodology & Documentation Standard | 1.1.0 |
| ENG-DOC-STD-001 | Engineering Document Templates & Standards | 1.1.0 |
| ENG-WF-STD-001 | Engineering Workflow & AI Agent Orchestration Standard | current |
| G5-CPM-001 | Gate G5 — Design Baseline Review | 1.8.0 |
| DEV-STD-CPM-001 | Development Standards | 1.0.0 |
| CODE-CPM-001 | Coding Guidelines | 1.0.0 |
| REPO-CPM-001 | Repository Structure | 1.0.0 |
| CICD-CPM-001 | CI/CD Specification | 1.0.0 |
| REL-CPM-001 | Release Management | 1.0.0 |
| RTM-IMP-CPM-001 | Implementation Traceability Matrix | 1.0.0 |
| API-CPM-001 | API Specification | 1.0.2 |
| RTM-DES-CPM-001 | Design Traceability Matrix | 1.0.4 |
| TEST-CPM-001 | Test Specification | 1.0.3 |

# 1. Decision

| Item | Result |
|---|---|
| Phase 6 document set (§8.2) | **Approved with Actions.** The six documents still cover the §8.2 topics, the repository map, the release identity, and an RTM with sections 1 through 9. Their open-issue sentences still describe the 1.0.0 execution record. This review supersedes that record. The sentences were not edited. |
| Definition of done (methodology §8.4) | **Not met.** Items 5, 7, 9, and 11 fail. Item 4 was performed and is not an approval. Items 3, 6, 8, 10, and 12 hold on the evidence below. Items 1 and 2 hold on the sample that was read, and item 1 is not closed while item 9 is open. |
| Independent code review (workflow §4.9 and §5.4) | **Performed. Not approved.** |
| Gate P8 Implementation Readiness | **FAIL.** |
| Baseline G6 | **Not established.** |

The document outcome is not a pass of the gate. Gate P8 closes only when §8.4 holds, including an approved code review. The open actions are blocking for the gate.

# 2. What was reviewed

Baseline G5 is established at G5-CPM-001 1.8.0. Phase 6 is `engineering/06-Implementation/`. The methodology template calls that folder `07-Implementation`. The project numbers folders by phase. REPO-CPM-001 records the rename.

`HEAD` is `ccf07ff` on `master`. G6 1.0.0 is in that commit and still names `HEAD` `c33c71b`. The worktree is dirty: 16 tracked files, 209 insertions and 119 deletions, plus untracked `engineering/06-Implementation/`. There are no git tags. This review judged that worktree.

The route table in `crates/services/readpath/src/api.rs` was compared with API-CPM-001 1.0.2. Gateway `/v1/health`, `/v1/submit`, and `/v1/receipt` match. The four SIWS routes and `/api/me` match. `POST /v1/tickets` does not. `put_ticket` writes a fill through `put_fill`, `set_fill`, and `persist_fill_journal`.

These code paths were read again:

| Claim | Observation |
|---|---|
| `commit_book` accepts only the keeper | `commit_book` calls `require_keeper`. The authority must equal the keeper, and the keeper must not be the default public key. |
| Refund does not use `recovery_rate` | `compute_refund` sets liability and `c_max` from `cost_basis`, sets the refund phase, and sets surplus to 0. It does not call `recovery_rate`. `refund_position_inner` credits `cost_paid`. |
| Omitted interval grid is 256, and a grid below 32 is rejected | `interval_n` uses 256 when `n` is omitted and rejects a value outside 32 through 1024. `open_interval` rejects `n` outside 32 through `MAX_N`. |
| Review allowlist fails closed outside local | An empty `REVIEWER_PUBKEYS` is open only when `CPM_ENV` is not staging or production. |
| Query credential cannot spend | `verify/route.ts` returns HTTP 500 when `jwtCannotSpend` is false, and it refuses `dev-siws-not-for-prod` when the environment is staging or production. |

`open_board` still allows `n` from 2 through `MAX_N`. Interval creates call `open_interval` first. This review does not reopen that design gap.

Domain isolation was checked on the modules the SDS names as pure. `crates/services/readpath/src/domain` imports `serde` and `std` only. `programs/resolution/src/machine.rs` has no Anchor import. `crates/notify/src/lib.rs` uses `serde` and the filesystem. `MAX_QUOTES` is 64 in `programs/risk/src/matching.rs`.

Commands run in this review:

| Command | Result |
|---|---|
| `npm test` in `packages/sdk` | 6 files, 24 tests, passed |
| `cargo test -p math -p notify -p journal -p quote@0.1.0 --offline` | journal 3, math 58, notify 2, quote 10, passed |
| `cargo test -p readpath --offline` | lib 44, `http_quote` 35, passed |
| `cargo test -p gateway -p client -p cli --offline` | cli 1, client 3, gateway 6, passed |
| `cargo test -p market -p vault -p resolution -p risk --offline -- --test-threads=1` | market 27, resolution 19, risk 12, vault 40, passed |
| `cargo fmt --all -- --check` | Exit 1. 46 files differ. |
| `cargo clippy --workspace --all-targets --offline -- -D warnings` | Exit 101. `math` failed with `needless_range_loop` and `too_many_arguments`. The library target reported 8 errors. The workspace run stopped there. |
| `cargo test -p settle-flow --offline -- --test-threads=1` | Exit 101. `cover_lp_loss` panicked: no SBF shared objects, and program file data for vault was not available. `target/deploy` is absent. The other settle-flow binaries did not start. |
| `market-api` against a temporary PostgreSQL 17 cluster | `pg_migrate_and_load` returned. The process printed `market-api listen 127.0.0.1:18080`. Thirteen public tables were present: `catalog_tag`, `fill_journal`, `layer_proj`, `ledger_proj`, `listing`, `listing_application`, `market_comment`, `market_proj`, `pool_proj`, `position_proj`, `quote_proj`, `resolution_proj`, `review_log`. The process was then stopped and the cluster directory removed. Port 5432 was closed and was not used. |

TEST-CPM-001 was not executed. That execution remains Phase 7.

# 3. Blocking comments

| ID | §8.4 item | Status | Comment | Required correction |
|---|---|---|---|---|
| B-G6-001 | 7 and 11 | Open | `POST /v1/tickets` is registered as `put_ticket` and writes a fill row. API-CPM-001 1.0.2 does not name the path. | Add the contract to the API baseline, or remove the route. Do not leave a mutating path outside the interface baseline. |
| B-G6-002 | 3 | Closed | The unit-test commands in DEV-STD-CPM-001 §8, plus `gateway`, `client`, and `cli`, passed. Counts are in §2. | None. |
| B-G6-003 | 5 | Open | `cargo fmt --all -- --check` exited 1 on 46 files. `cargo clippy --workspace --all-targets -- -D warnings` exited 101 in `math` and did not finish the workspace. The only workflow is still GitHub Pages. | Both policy commands must exit 0 on the revision the baseline will pin. A later clippy run must cover the workspace, not only `math`. |
| B-G6-004 | 9 | Open | `cargo test -p settle-flow -- --test-threads=1` failed before an assertion. ProgramTest found no SBF shared objects. `target/deploy` does not exist. | Build the program objects that ProgramTest loads, then rerun the package. A missing binary is not a pass. |
| B-G6-005 | 4 and 8 | Open on item 4. Item 8 closed | The migrate functions were applied. See §2. This review does not approve the code while B-G6-001, B-G6-003, B-G6-004, and B-G6-006 are open. | An approval of the code follows those closures. It is not granted in this version. |
| B-G6-006 | §8.5 | Open | The working tree is not a committed revision. `engineering/06-Implementation/` is untracked. Phase 6 describes that tree, not `HEAD` alone. `HEAD` is `ccf07ff`. | Commit the implementation and the engineering records that the baseline will pin. This review does not make that commit. |

# 4. Definition of done

| # | Criterion | Result |
|---|---|---|
| 1 | Satisfies assigned requirements | Open. §3 of the RTM names a module for all 108 requirements. The settlement integration command did not pass, so satisfaction of that flow is not shown. |
| 2 | Follows the approved design | Holds on the sample in §2. `open_board` allowing `n` from 2 is not the interval rule. |
| 3 | Unit tests pass | Pass. B-G6-002 is closed. |
| 4 | Code review approved | Fail. The independent review was performed. It does not approve the tree. B-G6-005. |
| 5 | Static analysis passes | Fail. B-G6-003. |
| 6 | Security requirements addressed | Holds for the controls that were read: keeper checkpoint, review fail-closed outside local, SIWS secret refusal, gitignore of env files, `jwtCannotSpend`. This is not a security test. |
| 7 | API and documents synchronized | Fail. B-G6-001. The other listed paths in API-CPM-001 are registered. |
| 8 | Migrations validated | Pass. Both migrate functions ran through `open_required_pool` on PostgreSQL 17. Thirteen tables were created. The temporary cluster was removed after the list was read. |
| 9 | Integration tests pass | Fail. B-G6-004. |
| 10 | Traceability updated | Holds as a document. RTM-IMP-CPM-001 §3 has 108 code rows, counted in this review. The file is untracked. RTM-DES-CPM-001 stays at 1.0.4 and still says implementation references are not a G6 baseline. That sentence remains true. |
| 11 | No unresolved critical defect | Fail. B-G6-001 is unresolved. |
| 12 | Bounded contexts preserved | Holds. Pure modules match the SDS. Catalog, the read model, and evidence HTTP share `readpath` because the SDS places them there. |

# 5. Traceability questions

Template §22.4, answered from RTM-IMP-CPM-001:

1. Requirements without subsystem allocation: none in this matrix. Allocation stays in RTM-SUB-CPM-001.
2. Subsystem requirements without a source requirement: none.
3. Requirements without a design reference: none. Design references stay in RTM-DES-CPM-001.
4. Requirements without an implementation reference: none in §3. Several trading and custody rows name a file rather than one function. That is a reference. It is not a test pass.
5. Requirements without verification coverage: none lack a test-case id. All 108 cases are Not Executed.
6. Implemented functionality without an approved requirement or API row: `POST /v1/tickets`. B-G6-001.

# 6. Observations

These did not add a blocking comment.

| ID | Observation |
|---|---|
| A-G6-001 | `quote` is also a crates.io package. The unit-test command must select `quote@0.1.0`. |
| A-G6-002 | `MAX_QUOTES` is defined in `programs/risk/src/matching.rs` and used from `lib.rs`. The matrix row names `lib.rs`. The constant is 64. |
| A-G6-003 | GitHub Pages deployment is operating as a documentation site. It is not evidence for §8.4. |
| A-G6-004 | `apps/mobile` and `apps/android-twa` are in the tree. The product lock names the Next.js client. They are outside this baseline. |
| A-G6-005 | DEV-STD-CPM-001, CICD-CPM-001, and RTM-IMP-CPM-001 still say the static-analysis commands and the migrate functions were not run. This version is the execution record. Those sentences were left as written. |
| A-G6-006 | The unit-test and clippy executables were built under the tool cache target directory. `settle-flow` looks for SBF objects under the repository `target/deploy`. That directory is absent, so the failure is not an artifact of the cache path alone. |

# 7. What remains

Baseline G5 stays established. TEST-CPM-001 stays Not Executed. Phase 7 does not start from an implementation baseline that this review did not establish.

Closing B-G6-001, B-G6-003, B-G6-004, B-G6-005, and B-G6-006 is a new review. Version 1.1.0 does not schedule that review and does not sign Gate P8.

# 8. Correction record 1.2.0

This section records work done after version 1.1.0. It does not replace §1. It is not an independent review. It does not approve the code and it does not sign Gate P8. The author of this section is the agent that applied the corrections. Workflow §5.4 still requires a reviewer who did not implement them.

| ID | Correction | Remaining gate question |
|---|---|---|
| B-G6-001 | API-CPM-001 1.0.3 adds API-READ-009 for `POST /v1/tickets`. The route stays. Status of 1.0.3 is In Review. G5-CPM-001 1.8.0 approves 1.0.2 only. | A later review checks that the contract matches `put_ticket`. |
| B-G6-003 | `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` exited 0 on 2026-12-04. The unit-test commands in DEV-STD-CPM-001 §8 were run again after those edits and passed. CICD-CPM-001 1.0.1 and CODE-CPM-001 1.0.1 record the static-analysis pass. The workflow still does not run them. | A later review repeats the two commands on the committed revision. |
| B-G6-004 | `cargo-build-sbf` is not installed on this host. `target/deploy` was not created. The package was not rerun. | Still open. Build the program objects, then rerun `cargo test -p settle-flow -- --test-threads=1`. |
| B-G6-005 | Not granted here. | Still open. An independent reviewer approves or rejects the committed revision. |
| B-G6-006 | The commit that contains this record is the candidate revision. | Closed for the dirty-tree finding once that commit exists. The commit is not a gate signature. |

The §1 decision of version 1.1.0 stands until a new independent review. Baseline G6 is not established. Phase 7 does not start.
