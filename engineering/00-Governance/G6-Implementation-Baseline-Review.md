# Gate G6 — Implementation Baseline Review

**Document ID:** G6-CPM-001
**Version:** 1.7.0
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
| 1.3.0 | 2026-12-04 | Software Engineer | Records the WSL `settle-flow` run in §9. This entry does not sign Gate P8. |
| 1.4.0 | 2026-12-04 | Software Engineer | Records the passing WSL `settle-flow` run in §10. This entry does not sign Gate P8. |
| 1.5.0 | 2026-12-04 | Code Reviewer | Independent re-review. §1 replaces the 1.1.0 decision. Gate P8 fails. |
| 1.6.0 | 2026-12-04 | Software Engineer | Records the rework in §12. This entry does not replace §1 and it does not sign Gate P8. |
| 1.7.0 | 2026-12-04 | Code Reviewer | Independent review of commit `b30f3eb`. §1 replaces the 1.5.0 decision. Gate P8 passes. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Code Reviewer | Complete | 2026-12-04 |
| Technical Reviewer | Code Reviewer | Complete | 2026-12-04 |
| Approver | Software Architect | Not a Gate P8 signature |  |
| Code Reviewer independent of the implementing agent | Approved | 2026-12-04 |  |

Version 1.7.0 was written by a session that did not author the implementation and did not write G6 1.0.0 through 1.6.0. That separation is the independent review required by workflow §5.4. The same model instance does not become independent by changing its role. Workflow §4.9 requires this code review. It does not require a separate Software Architect signature. No personal name is invented.

## Related Documents

| Document ID | Document Title | Version reviewed |
|---|---|---|
| ENG-METH-STD-001 | Product-to-Engineering Development Methodology & Documentation Standard | 1.1.0 |
| ENG-DOC-STD-001 | Engineering Document Templates & Standards | 1.1.0 |
| ENG-WF-STD-001 | Engineering Workflow & AI Agent Orchestration Standard | current |
| G5-CPM-001 | Gate G5 — Design Baseline Review | 1.9.0 |
| DEV-STD-CPM-001 | Development Standards | 1.0.2 |
| CODE-CPM-001 | Coding Guidelines | 1.0.1 |
| REPO-CPM-001 | Repository Structure | 1.0.0 |
| CICD-CPM-001 | CI/CD Specification | 1.0.1 |
| REL-CPM-001 | Release Management | 1.0.0 |
| RTM-IMP-CPM-001 | Implementation Traceability Matrix | 1.0.2 |
| API-CPM-001 | API Specification | 1.0.4 |
| RTM-DES-CPM-001 | Design Traceability Matrix | 1.0.4 |
| TEST-CPM-001 | Test Specification | 1.0.3 |

# 1. Decision

| Item | Result |
|---|---|
| Phase 6 document set (§8.2) | **Present.** The six documents cover the §8.2 topics. Their status lines still say In Review. Gate G6 has no §26.2 checklist. This decision is the baseline record. |
| Definition of done (methodology §8.4) | **Met** on commit `b30f3eb`. The twelve items are in §13.4. |
| Configuration (§8.5) | **Met.** The revision that was executed is committed. The worktree was clean. |
| Independent code review (workflow §4.9 and §5.4) | **Approved.** |
| Gate P8 Implementation Readiness | **PASS.** |
| Baseline G6 | **Established** at `b30f3eb`. |

This decision supersedes the 1.5.0 text that previously occupied §1. Sections 2 through 12 remain the earlier record. Section 13 is the review that supports this decision. TEST-CPM-001 stays Not Executed. That execution is Phase 7. Phase 7 may start. This review does not sign Gate P9.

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

The status column is the 1.1.0 review. Section 11 updates it.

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

# 9. WSL execution record 1.3.0

This run used WSL `cargo-build-sbf` 3.1.13 (platform-tools v1.52). `market` was built with `genesis-open`. The shared objects are `vault.so`, `market.so`, `resolution.so`, `risk.so`, and `session_keys.so` in the repository `target/deploy`. `.cargo/config.toml` points `SBF_OUT_DIR` at that directory. Host test binaries used a separate `CARGO_TARGET_DIR` so a later `cargo test` does not delete those objects.

`cargo test -p settle-flow --no-fail-fast -- --test-threads=1` then a rerun of `cpi_market_rho_haircut`:

| Binary | Result |
|---|---|
| `cover_lp_loss` | Pass. The fixture market is the `["market", id_hash]` PDA. |
| `session_token_buy` | Pass. Three tests. A closed sell returns custom error 6038. |
| `cpi_market_rho_haircut` | Fail. Create, seal, buy, bond lock, submit, finalize, `open_book`, and `begin_settle` succeed. At least one of the two payouts is 0, so the assertion that both winners are paid fails. `C_M` in the test is 0. |
| `phase7_delegate` | Fail. After delegate, the L1 buy returns custom error 6028 (`Delegated`). `commit_book` then aborts in the SBF VM: access violation at `0x662456aeecccfafe`, size 8. The transaction error is `ProgramFailedToComplete`. |

B-G6-004 stays open in this section. The package did not pass. This entry does not sign Gate P8.

# 10. WSL execution record 1.4.0

`commit_book` aborted because `CommitBook::try_accounts` put `Market` and `Committee` on the SBF stack. The frame was 4864 bytes. The limit is 4096. The access violation at `0x662456aeecccfafe` was that overflow, on the first pointer load in the handler. `CommitBook` now boxes `Market`, `Committee`, and `Protocol`. `SyncVault.market` and the two vault slash views of `Market` are boxed for the same limit. The next `cargo-build-sbf` of `vault` and of `market` (`genesis-open`) printed no stack-frame error.

`cargo test -p settle-flow -- --test-threads=1` then exited 0. Host binaries used `CARGO_TARGET_DIR=/tmp/cpm-target`. `SBF_OUT_DIR` was unset, so ProgramTest loaded `target/deploy`.

| Binary | Result |
|---|---|
| `cover_lp_loss` | Pass. 1 test. |
| `cpi_market_rho_haircut` | Pass. 1 test. Both winners are paid. |
| `phase7_delegate` | Pass. 1 test. The L1 buy after delegate returns custom error 6028. `commit_book` and `undelegate_book` complete. |
| `session_token_buy` | Pass. 3 tests. |

The package command exited 0 on this run. This entry does not close B-G6-004, does not replace §1, and does not sign Gate P8. An independent reviewer repeats the command. Baseline G6 is not established. Phase 7 does not start.

# 11. Independent re-review 1.5.0

This section is the review §10 asked for. It replaces the decision in §1. It does not sign Gate P8.

## 11.1 Revision under review

`HEAD` is `09f32ce` on `master`. That commit contains G6 1.2.0. The worktree differs from it:

| Path | What the diff contains |
|---|---|
| `engineering/00-Governance/G6-Implementation-Baseline-Review.md` | Sections 8 through 10, and this section |
| `programs/market/src/lib.rs` | `CommitBook` boxes `Market`, `Committee`, and `Protocol`. `SyncVault.market` is boxed. `invoke_magic_commit` returns before CPI when the magic program has no bytecode |
| `programs/vault/src/lib.rs` | `SlashBond.market` and `SlashChallengeBond.market` are boxed |
| `tests/settle-flow/tests/*.rs` | The four flow tests, 4 files |

There are no git tags. §8.5 requires the implementation artifacts to be version-controlled. The sources that item 9 executed are not in `HEAD`. B-G6-006 stays open. This review does not make the commit.

## 11.2 Commands

Host commands used `CARGO_TARGET_DIR=D:\tmp\cpm-g6-host`. The SBF build and `settle-flow` ran in WSL. `settle-flow` used `CARGO_TARGET_DIR=/tmp/cpm-g6-settle` and an unset `SBF_OUT_DIR`.

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | Exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | Exit 0. Finished in 7m 07s |
| `npm test` in `packages/sdk` | 6 files, 24 tests, passed |
| `cargo test -p math -p notify -p journal -p quote@0.1.0 --offline` | journal 3, math 58, notify 2, quote 10, passed |
| `cargo test -p readpath --offline` | lib 44, `http_quote` 35, passed |
| `cargo test -p gateway -p client -p cli --offline` | cli 1, client 3, gateway 6, passed |
| `cargo test -p market -p vault -p resolution -p risk --offline -- --test-threads=1` | market 27, resolution 19, risk 12, vault 40, passed |
| `cargo-build-sbf` for `programs/vault` | Exit 0. Release finish in 53.88s. No stack-frame diagnostic |
| `cargo-build-sbf --features genesis-open` for `programs/market` | Exit 0. Release finish in 42.72s. No stack-frame diagnostic |
| `cargo test -p settle-flow -- --test-threads=1` | Exit 0. `cover_lp_loss` 1, `cpi_market_rho_haircut` 1, `phase7_delegate` 1, `session_token_buy` 3 |

ProgramTest loaded `target/deploy/vault.so` and `target/deploy/market.so` from this SBF build. `resolution.so` and `risk.so` were the objects already in `target/deploy`. Their sources are not in the worktree diff. `phase7_delegate` still expects custom error 6028 on the L1 buy after delegate. `session_token_buy` still expects custom error 6038 on the closed sell. Both expectations passed.

A new PostgreSQL cluster was not started. `store.rs` and `infrastructure/pg.rs` are not in the worktree diff. The thirteen `CREATE TABLE` statements read in this review are the thirteen names recorded in §2. Item 8 stays on that execution.

TEST-CPM-001 was not executed. That execution remains Phase 7.

## 11.3 Contract and design sample

`put_ticket` is `POST /v1/tickets`. An empty owner or market returns 400. An empty mask together with no `skellam_kind` returns 400. The response body is `ok` and `set_hash`. The handler does not submit a transaction. `FillJournalRepositoryImpl::save` upserts on owner, market, and `set_hash`. `persist_fill_journal` returns before an append when the journal directories do not open. Those points match API-READ-009.

API-CPM-001 1.0.3 has status In Review. The sentence under its approval table says G5-CPM-001 1.8.0 approves 1.0.2 and does not cover 1.0.3. The approval table on that same page still says Approved. This review does not treat that table as a signature for 1.0.3. The other paths named in API-CPM-001 are registered on the Market API or the gateway. Gateway routes remain `/v1/health`, `/v1/submit`, and `/v1/receipt`.

The design sample was read again on this worktree. `commit_book` calls `require_keeper`, which rejects a default keeper and an authority that is not the keeper. `compute_refund` sets liability and `c_max` from `cost_basis`, sets the refund phase, sets surplus to 0, and does not call `recovery_rate`. `interval_n` uses 256 when `n` is omitted and rejects a value outside 32 through 1024. `open_interval` rejects `n` outside 32 through `MAX_N`. `open_board` still allows `n` from 2 through `MAX_N`. An empty `REVIEWER_PUBKEYS` is open only when `CPM_ENV` is not staging or production. `verify/route.ts` returns HTTP 500 when `jwtCannotSpend` is false, and it refuses `dev-siws-not-for-prod` when the environment is staging or production. `.gitignore` excludes `.env`, `.env.*` except examples, `deploy/staging.env`, and `deploy/runtime.env`.

`crates/services/readpath/src/domain` imports `serde` and `std` only. `programs/resolution/src/machine.rs` has no Anchor import. `crates/notify/src/lib.rs` uses `serde` and `std::fs`. `MAX_QUOTES` is 64 in `programs/risk/src/matching.rs`. RTM-IMP-CPM-001 §3 has 108 code rows.

## 11.4 Current comment status

| ID | Status | Finding |
|---|---|---|
| B-G6-001 | Open | The route text is API-READ-009. The approved interface baseline is API-CPM-001 1.0.2. Version 1.0.3 is In Review, and its own control sentence says the G5 signature does not cover it. |
| B-G6-002 | Closed | Unit-test commands in §11.2 passed. |
| B-G6-003 | Closed on this worktree | Both policy commands exited 0. The pass belongs to the dirty tree, not to `HEAD`. |
| B-G6-004 | Closed on this worktree | The SBF objects were rebuilt and `settle-flow` exited 0. The pass belongs to the dirty tree, not to `HEAD`. |
| B-G6-005 | Open | Approval is withheld while B-G6-001 and B-G6-006 are open. |
| B-G6-006 | Open | §8.5. The passing sources are not a committed revision. `HEAD` is `09f32ce`. |

## 11.5 Definition of done

| # | Criterion | Result |
|---|---|---|
| 1 | Satisfies assigned requirements | Open. §3 of the RTM names a module for all 108 requirements. The settlement command passed on uncommitted sources, so the committed revision is not the tree that showed it. |
| 2 | Follows the approved design | Holds on the sample in §11.3. `POST /v1/tickets` is outside approved API 1.0.2. `open_board` allowing `n` from 2 is not the interval rule. |
| 3 | Unit tests pass | Pass. B-G6-002. |
| 4 | Code review approved | Fail. The independent review was performed. It does not approve the tree. B-G6-005. |
| 5 | Static analysis passes | Pass on this worktree. B-G6-003. The commands were not run on a clean `HEAD`. |
| 6 | Security requirements addressed | Holds for the controls read in §11.3. This is not a security test. |
| 7 | API and documents synchronized | Fail. The worktree text matches the route. The approved interface does not contain the route. B-G6-001. |
| 8 | Migrations validated | Pass. The 1.1.0 execution stands. This review did not start a cluster. The migrate sources are unchanged in the worktree diff, and the thirteen table names are still those in §2. |
| 9 | Integration tests pass | Pass on this worktree. B-G6-004. `HEAD` does not contain the sources that were built. |
| 10 | Traceability updated | Holds as a document. 108 code rows. RTM-DES-CPM-001 stays at 1.0.4 and still says implementation references are not a G6 baseline. That sentence remains true. |
| 11 | No unresolved critical defect | Fail. B-G6-001 is unresolved. The SBF frame overflow described in §10 is fixed on disk and is not in `HEAD`. |
| 12 | Bounded contexts preserved | Holds. The pure modules match the SDS. Catalog, the read model, and evidence HTTP share `readpath` because the SDS places them there. |

Template §22.4, from RTM-IMP-CPM-001 and the route read in §11.3:

1. Requirements without subsystem allocation: none in this matrix.
2. Subsystem requirements without a source requirement: none.
3. Requirements without a design reference: none.
4. Requirements without an implementation reference: none in §3.
5. Requirements without verification coverage: none lack a test-case id. All 108 cases are Not Executed.
6. Implemented functionality without an approved requirement or API row: `POST /v1/tickets` names READ-SRS-FR-002 and READ-SRS-FR-009 and is written as API-READ-009. That row is not in the approved API baseline. B-G6-001.

## 11.6 Observations

| ID | Observation |
|---|---|
| A-G6-007 | If `mask_bytes` fails, `set_hash` can stay empty. `put_fill` then returns without a row, and `put_ticket` still responds 200. A missing pool takes the same early return. `ALLOW_MEMORY_ONLY=1` is the documented unit-test mode. |
| A-G6-008 | The API 1.0.3 approval table says Approved. The status line says In Review. The following sentence says the G5 signature does not cover 1.0.3. The sentence controls. |
| A-G6-009 | GitHub Actions still does not run the policy commands. CICD-CPM-001 says a recorded local pass is the gate evidence. §11.2 is that record for this worktree. |

A-G6-001 through A-G6-006 remain as written in §6. A-G6-005 is stale: DEV-STD-CPM-001 1.0.1, CICD-CPM-001 1.0.1, and RTM-IMP-CPM-001 1.0.1 now record the fmt, clippy, and migrate facts. Those edits were left as written.

## 11.7 What remains

Baseline G5 stays established at API-CPM-001 1.0.2 and the other versions named in G5-CPM-001 1.8.0. TEST-CPM-001 stays Not Executed.

Closing the gate requires all three of the following, and then a new independent review of that committed revision:

1. Commit the program, test, and engineering-record changes that this review executed. The commit is not a gate signature.
2. Close B-G6-001. The interface owner approves API-CPM-001 1.0.3 as a controlled revision that names 1.0.3, or the route is removed. The approval table is corrected so it does not disagree with the status line.
3. That later review approves or rejects the commit. Version 1.5.0 does not give that approval and does not sign Gate P8.

Baseline G6 is not established. Phase 7 does not start.

# 12. Rework record 1.6.0

This section records the correction requested after version 1.5.0. It does not replace §1. The author applied the correction. Workflow §5.4 still requires a reviewer who did not implement it. This entry does not sign Gate P8.

| ID | Correction |
|---|---|
| B-G6-001 | The route stays. API-CPM-001 1.0.4 states API-READ-009. A body that does not yield a `set_hash` is HTTP 400. The status line is Approved. The approval table is Approved. The sentence under the table names 1.0.4 and says the user directed this rework. It does not claim that G5-CPM-001 1.8.0 reviewed 1.0.4. G5-CPM-001 1.9.0 moves the interface pin to 1.0.4. |
| A-G6-007 | `put_ticket` derives the hash or returns 400 before `put_fill`. A storage error returns 500 and does not write the memory index. An absent pool still returns success from `put_fill`, and the memory index is written. That is the unit-test mode. |
| A-G6-008 | The status line and the approval table now agree on 1.0.4. |
| B-G6-006 | The commit that contains this record also contains the program and `settle-flow` sources from §10 and §11. That commit is the candidate revision. It is not a gate signature. |

`put_ticket` calls `ticket_set_hash` when `set_hash` is blank. A Skellam body uses `skellam_kind`. Any other body uses `mask_bytes` and rejects an empty decoding. `tickets_reject_a_mask_that_does_not_yield_a_set_hash` covers the odd-length mask.

The §1 decision of version 1.5.0 stands until a new independent review of the committed revision. Baseline G6 is not established. Phase 7 does not start.

# 13. Independent review 1.7.0

This section is the review §12 asked for. It replaces the decision in §1. The reviewer did not implement the correction in §12.

## 13.1 Revision under review

`HEAD` is `b30f3eb` on `master`, committed 2026-12-04 21:39 +0800. `git status --short` was empty before this section was written. There are no git tags. The sources named in §8.5 are in that commit: program and service code, `tests/settle-flow`, the migrate statements in `store.rs` and `infrastructure/pg.rs`, API-CPM-001, `deploy/runtime.env.example`, `deploy/staging.env.example`, and `.env.example`. Secret files remain ignored.

`store.rs` and `infrastructure/pg.rs` last changed in `09f32ce`. That commit is an ancestor of `b30f3eb`. The thirteen `CREATE TABLE` statements are the thirteen names recorded in §2. Item 8 stays on that execution. This review did not start a PostgreSQL cluster.

## 13.2 Commands

Host commands used `CARGO_TARGET_DIR=D:\tmp\cpm-g6-17`, except the format check, which does not write a target directory. A first unit-test run on `D:\tmp\cpm-g6-host` exited 101 because the `readpath` rlib was missing from that cache. The clean directory below is the unit-test evidence. SBF builds used WSL `CARGO_TARGET_DIR=/mnt/d/tmp/cpm-g6-sbf`. `settle-flow` used `CARGO_TARGET_DIR=/mnt/d/tmp/cpm-g6-settle` and an unset `SBF_OUT_DIR`.

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | Exit 0 |
| `cargo clippy --workspace --all-targets --offline -- -D warnings` | Exit 0. Finished in 6m 43s |
| `npm test` in `packages/sdk` | 6 files, 24 tests, passed |
| `cargo test -p math -p notify -p journal -p quote@0.1.0 -p readpath -p gateway -p client -p cli -p market -p vault -p resolution -p risk --offline -- --test-threads=1` | Exit 0. journal 3, math 58, notify 2, quote 10, readpath lib 44, `http_quote` 36, client 3, gateway 6, cli 1, market 27, resolution 19, risk 12, vault 40 |
| `cargo-build-sbf` for `programs/vault`, `programs/resolution`, and `programs/risk` | Exit 0 |
| `cargo-build-sbf --features genesis-open` for `programs/market` | Exit 0. No stack-frame diagnostic |
| `cargo test -p settle-flow -- --test-threads=1` | Exit 0 on the rebuilt objects. `cover_lp_loss` 1, `cpi_market_rho_haircut` 1, `phase7_delegate` 1, `session_token_buy` 3 |

The first `settle-flow` run also exited 0, and it loaded the older `resolution.so` and `risk.so`. Those two files were not byte-identical to the rebuild. The run in the table copied the four new objects into `target/deploy` and is the one this review relies on. `vault.so` and `market.so` from the rebuild were byte-identical to the objects already in `target/deploy`. `session_keys.so` has no manifest under `programs/`. The object dated 19:32 was left in place. `session_token_buy` loaded it and passed.

`tickets_reject_a_mask_that_does_not_yield_a_set_hash` passed inside `http_quote`. TEST-CPM-001 was not executed.

## 13.3 Contract and design sample

`put_ticket` is `POST /v1/tickets`. An empty owner or market returns 400. An empty mask together with no `skellam_kind` returns 400. A blank `set_hash` is derived by `ticket_set_hash`. An empty mask decoding returns 400 before `put_fill`. A storage error from `put_fill` returns 500 and does not call `set_fill`. The response body is `ok` and `set_hash`. The handler does not submit a transaction. `FillJournalRepositoryImpl::save` upserts on owner, market, and `set_hash`. `persist_fill_journal` returns before an append when the journal directories do not open. Those points match API-READ-009 in API-CPM-001 1.0.4.

G5-CPM-001 1.9.0 pins that API revision. The other paths named in API-CPM-001 are registered on the Market API, the gateway, or the four Next.js routes. Gateway routes remain `/v1/health`, `/v1/submit`, and `/v1/receipt`.

`commit_book` calls `require_keeper`, which rejects a default keeper and an authority that is not the keeper. `compute_refund` sets liability and `c_max` from `cost_basis`, sets the refund phase, sets surplus to 0, and does not call `recovery_rate`. `interval_n` uses 256 when `n` is omitted and rejects a value outside 32 through 1024. `open_interval` rejects `n` outside 32 through `MAX_N` before it calls `open_board`. `CommitBook` boxes `Market`, `Committee`, and `Protocol`. An empty `REVIEWER_PUBKEYS` is open only when `CPM_ENV` is not staging or production. `verify/route.ts` returns HTTP 500 when `jwtCannotSpend` is false, and it refuses `dev-siws-not-for-prod` when the environment is staging or production. The gateway rejects JSON keys that carry secret material.

`crates/services/readpath/src/domain` imports `serde` and `std` only. `programs/resolution/src/machine.rs` has no Anchor import. `MAX_QUOTES` is 64 in `programs/risk/src/matching.rs`. RTM-IMP-CPM-001 §3 has 108 code rows.

## 13.4 Definition of done

| # | Criterion | Result |
|---|---|---|
| 1 | Satisfies assigned requirements | Pass. §3 of the RTM names a module for all 108 requirements. The settlement command passed on objects built from this revision. TEST-CPM-001 remains Phase 7. |
| 2 | Follows the approved design | Pass on the sample in §13.3. `POST /v1/tickets` is API-READ-009 in the interface pin G5-CPM-001 1.9.0 records. |
| 3 | Unit tests pass | Pass. §13.2. |
| 4 | Code review approved | Pass. This section is that approval. |
| 5 | Static analysis passes | Pass. Both policy commands exited 0 on this revision. |
| 6 | Security requirements addressed | Pass for the controls read in §13.3. This is not a security test. |
| 7 | API and documents synchronized | Pass. The registered routes match API-CPM-001 1.0.4, including API-READ-009. |
| 8 | Migrations validated | Pass. The 1.1.0 execution stands. The migrate sources are unchanged since `09f32ce`. |
| 9 | Integration tests pass | Pass. `settle-flow` exited 0 on the rebuilt program objects. |
| 10 | Traceability updated | Pass. 108 code rows are in the committed RTM-IMP-CPM-001 1.0.2. |
| 11 | No unresolved critical defect | Pass. B-G6-001 is closed by the pinned API contract and the 400 path. No new critical defect was found. |
| 12 | Bounded contexts preserved | Pass. The pure modules match the SDS. Catalog, the read model, and evidence HTTP share `readpath` because the SDS places them there. |

Template §22.4, from RTM-IMP-CPM-001 1.0.2 and the route read in §13.3:

1. Requirements without subsystem allocation: none in this matrix.
2. Subsystem requirements without a source requirement: none.
3. Requirements without a design reference: none.
4. Requirements without an implementation reference: none in §3.
5. Requirements without verification coverage: none lack a test-case id. All 108 cases are Not Executed.
6. Implemented functionality without an approved requirement or API row: none. `POST /v1/tickets` is API-READ-009.

## 13.5 Comment status

| ID | Status | Finding |
|---|---|---|
| B-G6-001 | Closed | API-CPM-001 1.0.4 is the interface pin in G5-CPM-001 1.9.0. The route matches API-READ-009, including HTTP 400 when the body does not yield a `set_hash`. |
| B-G6-002 | Closed | Unit-test commands in §13.2 passed. |
| B-G6-003 | Closed | Both policy commands exited 0 on `b30f3eb`. |
| B-G6-004 | Closed | The four local programs were rebuilt and `settle-flow` exited 0 on those objects. |
| B-G6-005 | Closed | This review approves `b30f3eb`. |
| B-G6-006 | Closed | §8.5. The executed sources are commit `b30f3eb`. The worktree was clean. |

## 13.6 Observations

| ID | Observation |
|---|---|
| A-G6-010 | Market Read Model SDS public interfaces stop at API-READ-007. API-READ-009 is in the API pin. The SDS already names `fill_journal` as the set index the route writes. |
| A-G6-011 | DEV-STD-CPM-001 §4 still says the working tree differed from `HEAD`. §12 of that document says the later commit is the candidate revision. The paragraph in §4 is stale. |
| A-G6-012 | `open_board` still allows `n` from 2 through `MAX_N`. Interval creates call `open_interval` first, and that function rejects `n` below 32. This review does not reopen that gap. |
| A-G6-013 | An absent pool makes `put_fill` return success, and `put_ticket` then writes the memory index. `memory_forbidden_for_env` refuses `ALLOW_MEMORY_ONLY` outside local. The unit-test router uses no pool. |
| A-G6-014 | GitHub Actions still does not run the policy commands. CICD-CPM-001 says a recorded local pass is the gate evidence. §13.2 is that record for `b30f3eb`. |
| A-G6-015 | `session_keys.so` was not rebuilt. There is no `programs/session_keys` manifest. The existing object was loaded by `session_token_buy`. |

A-G6-001 through A-G6-009 remain as written. None of them is a blocking comment.

Baseline G6 is established at `b30f3eb`. Phase 7 may start. TEST-CPM-001 stays Not Executed. This review does not sign Gate P9.
