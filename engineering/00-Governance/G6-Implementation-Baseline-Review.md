# Gate G6 — Implementation Baseline Review

**Document ID:** G6-CPM-001
**Version:** 1.0.0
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

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Code Reviewer | Complete | 2026-12-04 |
| Technical Reviewer | Code Reviewer | Complete | 2026-12-04 |
| Approver | Software Architect | Pending |  |
| Code Reviewer independent of the implementing agent | Pending | Pending |  |

The agent that wrote the Phase 6 documents also wrote this review. Workflow §5.4 does not treat that role change as an independent code review. No personal name is invented. No one has approved Gate P8.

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
| Phase 6 document set (§26.1) | **Approved with Actions.** The six documents have headers, the §8.2 topics, the repository map, the actual workflow, the release identity, and an RTM with sections 1 through 9. OI-IMP-001 through OI-IMP-004 are written down. They are the actions. |
| Definition of done (methodology §8.4) | **Not met.** Items 3, 4, 5, 7, 8, 9, and 11 fail. Items 2, 6, 10, and 12 hold on the sample that was read. Item 1 is not closed while item 3 and item 9 are open. |
| Independent code review (workflow §4.9 and §5.4) | **Not approved.** This review is not that signature. |
| Gate P8 Implementation Readiness | **FAIL.** |
| Baseline G6 | **Not established.** |

The document outcome is not a pass of the gate. Gate P8 closes only when §8.4 holds, including an approved independent code review. The open actions are blocking for the gate. They are not optional follow-ups after a baseline.

# 2. What was reviewed

Baseline G5 is established at G5-CPM-001 1.8.0. Phase 6 requires the implementation standards in methodology §8.2 and §8.5, the definition of done in §8.4, and the implementation references in methodology §10. This project published them as `engineering/06-Implementation/`. The methodology template calls that folder `07-Implementation`. The project numbers folders by phase. The rename is recorded in REPO-CPM-001 and is not a missing document.

The review read the six Phase 6 documents and compared them with the working tree. `HEAD` is `c33c71b` on `master`. The worktree is dirty. Programs, read path, notify, client, cli, and settle-flow tests differ from `HEAD`. `engineering/` is untracked. There are no git tags.

The route table in `crates/services/readpath/src/api.rs` was compared with the paths in API-CPM-001 1.0.2. The gateway routes `/v1/health`, `/v1/submit`, and `/v1/receipt` match. The four SIWS routes match. One Market API route does not.

These code paths were read again. They still match the closures in RTM-DES-CPM-001 1.0.4:

| Claim | Observation |
|---|---|
| `commit_book` accepts only the keeper | `commit_book` calls `require_keeper`. That function requires the authority to equal the keeper and rejects the default public key. |
| Refund does not use `recovery_rate` | `compute_refund` sets liability and `c_max` from `cost_basis`, sets the refund phase, and sets surplus to 0. It does not call `recovery_rate`. `refund_position_inner` credits `cost_paid`. |
| Omitted interval grid is 256, and a grid below 32 is rejected | `interval_n` uses 256 when `n` is omitted and rejects a value outside 32 through 1024. `open_interval` rejects `n` outside 32 through `MAX_N`. |

`open_board` still allows `n` from 2 through `MAX_N`. Interval creates call `open_interval` first. This review does not reopen that design gap.

Domain isolation was checked on the modules the SDS names as pure. `crates/services/readpath/src/domain` imports `serde` and `std` only. `programs/resolution/src/machine.rs` has no Anchor import. `crates/notify/src/lib.rs` uses `serde` and the filesystem. `verify/route.ts` refuses `dev-siws-not-for-prod` when the environment is staging or production.

Commands run in this review:

| Command | Result |
|---|---|
| `npm test` in `packages/sdk` | 6 files, 24 tests, passed |
| `cargo test -p math -p notify -p journal -p quote@0.1.0 --offline` | math 58, journal 3, notify 2, quote 10, passed. 73 tests |

Not run: `cargo fmt`, `cargo clippy`, `cargo test -p readpath`, program package tests, `cargo test -p settle-flow`, and either migrate function against PostgreSQL. TEST-CPM-001 was not executed. That execution remains Phase 7. It does not replace §8.4 items 3 and 9.

# 3. Blocking comments

| ID | §8.4 item | Comment | Required correction |
|---|---|---|---|
| B-G6-001 | 7 | `POST /v1/tickets` is registered as `put_ticket` and writes a fill row. API-CPM-001 1.0.2 does not name the path. OI-IMP-001. | Add the contract to the API baseline, or remove the route. Do not leave a mutating path outside the interface baseline. |
| B-G6-002 | 3 | Unit tests in programs, `readpath`, `gateway`, `client`, and `cli` were not executed. The 97 tests that passed do not cover those crates. | Run the unit-test commands in DEV-STD-CPM-001 §8 and record the output. A failure is a new defect, not a closed item. |
| B-G6-003 | 5 | CICD-CPM-001 §3 requires `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`. Neither command was run. The only workflow is GitHub Pages. OI-IMP-002. | Record a passing run, or change the policy in a new review. A policy that was not executed is not a pass. |
| B-G6-004 | 9 | `tests/settle-flow` was not executed. `Anchor.toml` names that package as the integration command. | Run `cargo test -p settle-flow -- --test-threads=1` and record the output. |
| B-G6-005 | 4 and 8 | No code review independent of the implementing agent is approved. `migrate_journals` and `migrate_projections` were not executed against PostgreSQL. OI-IMP-004. The same session wrote the Phase 6 text and this review. | An independent reviewer approves the code review. The two migrate functions are applied to a database and the result is recorded. |
| B-G6-006 | §8.5 | The working tree is not a committed revision. `engineering/` is untracked. Phase 6 describes that tree, not `HEAD` alone. OI-IMP-003. | Commit the implementation and the engineering records that the baseline will pin. This review does not make that commit. |

# 4. Definition of done

| # | Criterion | Result |
|---|---|---|
| 1 | Satisfies assigned requirements | Open. Modules are named for all 108 requirements. Satisfaction is not shown while B-G6-002 and B-G6-004 are open. |
| 2 | Follows the approved design | Holds on the sample in §2. `open_board` allowing `n` from 2 is not the interval rule. |
| 3 | Unit tests pass | Fail. B-G6-002. The executed subset passed. |
| 4 | Code review approved | Fail. B-G6-005. |
| 5 | Static analysis passes | Fail. B-G6-003. |
| 6 | Security requirements addressed | Holds for the controls that were read: keeper checkpoint, SIWS secret refusal, gitignore of env files, `jwtCannotSpend`. This is not a security test. |
| 7 | API and documents synchronized | Fail. B-G6-001. The other listed paths in API-CPM-001 are registered. |
| 8 | Migrations validated | Fail. The functions match DB-CPM-001 §13. They were not run. B-G6-005. |
| 9 | Integration tests pass | Fail. B-G6-004. |
| 10 | Traceability updated | Holds as a document. RTM-IMP-CPM-001 §3 has 108 code rows. RTM-DES-CPM-001 stays at 1.0.4 and still says implementation references are not a G6 baseline. That sentence remains true. |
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
| A-G6-001 | `quote` is also a crates.io package. The unit-test command must select `quote@0.1.0`. The first invocation without the version failed before any test ran. |
| A-G6-002 | `MAX_QUOTES` is defined in `programs/risk/src/matching.rs` and used from `lib.rs`. The matrix row names `lib.rs`. The constant is the same value, 64. |
| A-G6-003 | GitHub Pages deployment is operating as a documentation site. It is not evidence for §8.4. |
| A-G6-004 | `apps/mobile` and `apps/android-twa` are in the tree. The product lock names the Next.js client. They are outside this baseline. |

# 7. What remains

Baseline G5 stays established. TEST-CPM-001 stays Not Executed. Phase 7 does not start from an implementation baseline that this review did not establish.

Closing B-G6-001 through B-G6-006 is a new review. This version does not schedule that review and does not sign Gate P8.
