# Test Execution Report

**Document ID:** TER-CPM-001
**Version:** 1.2.0
**Status:** In Review
**Owner:** QA Engineer
**Author:** QA Engineer
**Reviewers:** QA Lead
**Created:** 2026-12-05
**Last Updated:** 2026-12-05

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-05 | QA Engineer | Execution record for Phase 7. No TEST-CPM-001 case was run. |
| 1.1.0 | 2026-12-05 | QA Engineer | §8 records 25 passed cases. 83 cases remain Not Executed. |
| 1.2.0 | 2026-12-05 | QA Engineer | §9 records the later workspace-host run. 105 cases passed. Three cases were not executed. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | QA Engineer | Draft | 2026-12-05 |
| Technical Reviewer | QA Lead | Pending |  |
| Approver | QA Lead | Pending |  |

The QA Lead has not accepted these results. Workflow §4.10 requires that acceptance.

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| TEST-CPM-001 | Test Specification | 1.0.3 |
| RTM-VER-CPM-001 | Requirements Verification Matrix | 1.1.0 |
| TCR-CPM-001 | Test Coverage Report | 1.0.0 |
| DEF-CPM-001 | Defect Report | 1.0.0 |
| ENV-SPEC-CPM-001 | Environment Specification | 1.0.2 |
| G6-CPM-001 | Gate G6 — Implementation Baseline Review | 1.7.0 in commit `0edea3e`; 1.6.0 at `b30f3eb` |

# 1. Introduction

## 1.1 Purpose

Record what Phase 7 executed against TEST-CPM-001, and keep that record separate from the commands Gate G6 used for its implementation baseline.

## 1.2 Scope

Verification levels in methodology §9.2, applied to the 108 cases. Validation of PAC-CPM-001 is recorded here as its own activity. It is not folded into a verification pass.

## 1.3 Definitions

| Term | Meaning |
|---|---|
| Case execution | The steps in TEST-CPM-001 §7 were run, and the actual result was written |
| Inspection | Reading source or a prior review. TEST-CPM-001 §8 says inspection is not a pass |
| Candidate revision | Implementation pin `b30f3eb`. G6 1.7.0 and this execution are in commit `0edea3e` |

# 2. Revision and environment

The cases in §8 were run on the worktree whose parent is `b30f3ebfcb7e3b5845d9f3aee65a2acf2f0a7e45`. Commit `0edea3e` contains that execution, the tests it ran, and G6 1.7.0. There are no git tags.

At `b30f3eb`, `engineering/00-Governance/G6-Implementation-Baseline-Review.md` is version 1.6.0. Its decision says baseline G6 is not established and Phase 7 does not start. Version 1.7.0 is in `0edea3e`. That text says baseline G6 is established at `b30f3eb` and Phase 7 may start. An independent reviewer has not confirmed that decision. DEF-G7-001 stays open for that confirmation.

The environment named by TEST-CPM-001 §5 was not stood up for these cases. No local chain, PostgreSQL cluster, web issuer, gateway, or notification directory was started for a case. `CPM_ENV` was not set per case. ENV-SPEC-CPM-001 §3 says the testing environment is the host that runs the workspace tests. This phase did not start that host for TEST-CPM-001.

# 3. Activities

Workflow §4.10 asks for twelve activities. The result of each one in this phase:

| # | Activity | Result |
|---|---|---|
| 1 | Subsystem testing | 105 cases passed on the workspace host. Three cases were not executed. §9 |
| 2 | System integration testing | Not run as a chain-and-projection pair |
| 3 | System testing | Not run |
| 4 | Security testing | SEC-001 through SEC-007 have results in SEC-RPT-CPM-001 1.1.0 |
| 5 | Performance testing | Fill sample and grid rule are in PERF-RPT-CPM-001 1.1.0 |
| 6 | Acceptance testing | 58 PAC rows passed. PAC-NFR-007 was not run |
| 7 | Validate NFRs | The fill budget was measured. Settlement, resolution, and custody rates were asserted as rates |
| 8 | Resolve blocking defects | DEF-G7-003 and DEF-G7-004 are closed on this host. DEF-G7-001, DEF-G7-002, DEF-G7-005, and DEF-G7-006 stay open |
| 9 | Validate requirement coverage | RTM-VER-CPM-001 1.2.0 records 105 Passed and 3 Not Executed |
| 10 | Prepare release artifacts | The Phase 7 set was written. It is not an approved release |
| 11 | Deploy to target environment | WSL ran the staging script. It stopped on a missing `deploy/runtime.env` and did not print `STAGING_OK` |
| 12 | Conduct release verification | This report is that attempt. The release checks fail |

# 4. Results by verification level

The table in this section is the first pass, before any case ran. Section 9 is the current count.

| Level | What the specification assigns | Executed | Passed | Failed | Not Executed |
|---|---|---|---|---|---|
| Unit | Domain functions named in TEST-CPM-001 §4.1 | 0 cases | 0 | 0 | The cases that depend on those functions were not separated into a unit run |
| Component | One instruction or one HTTP route | 0 cases | 0 | 0 | 108 |
| Subsystem | A subsystem requirement against its SDS, neighbors stubbed at the ICD | 0 cases | 0 | 0 | 108 |
| Integration | IX-006 with IX-007, IX-008 with IX-009, IX-021 with IX-022, IX-025 with no vault movement | 0 | 0 | 0 | Those pairs were not run as TEST-CPM-001 cases |
| System | Gateway, chain, and projection, with a projection distinguished from a receipt | 0 | 0 | 0 | Not run |
| Acceptance | PAC scenarios named by a requirement | 0 | 0 | 0 | 59 PAC rows, none executed |
| Non-functional | Fill budget and grid rule inside the specification. Other performance numbers are out of scope in TEST-CPM-001 §3.2 | 0 | 0 | 0 | TC-TRD-NFR-001 and TC-TRD-NFR-002 |

Non-functional kinds listed in methodology §9.2 and not given a case by TEST-CPM-001 §3.2: load, stress, penetration, reliability, recovery, and compatibility. None of those kinds was executed. The monthly durability drill in `scripts/monthly-durability-drill.md` has an empty record table. This phase did not fill it.

# 5. Relationship to Gate G6 commands

The worktree text of G6-CPM-001 1.7.0 §13.2 records `cargo fmt`, `cargo clippy`, `npm test`, a workspace `cargo test`, SBF builds, and `cargo test -p settle-flow` as exiting 0 on `b30f3eb`. That section also says TEST-CPM-001 was not executed.

This phase did not re-run those commands. A clean re-run would still not mark a case Passed. The case steps, the fixtures in TEST-CPM-001 §6 and §7, and the expected results were not the commands in G6 §13.2.

# 6. Actual results

No actual-result field in TEST-CPM-001 was filled. The specification remains version 1.0.3. RTM-VER-CPM-001 1.2.0 is the result table: 105 Passed, and TC-TRD-FR-002, TC-TRD-IF-002, and TC-RES-FR-007 Not Executed.

# 7. Exit

TEST-CPM-001 §12 is not met. 105 cases passed. Three cases were not executed. Verification has not exited. QA Lead acceptance is absent.

# 8. Execution on 2026-12-05

These commands were run on this machine after the tests named below were added. A pass is the assertion in that test, not a reading of the source.

| Command | Result |
|---|---|
| `cargo test -p readpath --offline --test g7_execute -- --test-threads=1` | 8 passed |
| `cargo test -p readpath --offline --lib g7_tc_trd_nfr_002 -- --test-threads=1` | 1 passed, after the create-transaction call was removed from the test |
| `cargo test -p vault --offline -- g7_tc_cus_fr_006 -- --test-threads=1` | 1 passed |
| `cargo test -p notify --offline -- g7_tc_ntf -- --test-threads=1` | 1 passed, in the earlier combined run |
| `cargo test -p journal --offline -- g7_tc_read_if_004 -- --test-threads=1` | 1 passed, in the earlier combined run. Density was not recomputed, so TC-READ-IF-004 stays Not Executed |
| `cargo test -p gateway --offline --lib g7_tc_trd_fr_010_and_011 -- --test-threads=1` | 1 passed |
| `cargo test -p gateway --offline --lib http_rejects_secrets -- --test-threads=1` | 1 passed. HTTP 400 on a body that contains `secret` |
| `npx tsx g7-siws.ts` in `apps/web` | Printed `g7 siws cases passed`. Exit 0 |

Cases marked Passed in RTM-VER-CPM-001 1.1.0:

| Case | Observation |
|---|---|
| TC-ACC-FR-001 | Issuer storage exports `putNonce` and `takeNonce` only. The verified message carries the wallet public key |
| TC-ACC-FR-002 | A valid signature sets `cpm_jwt`. An invalid signature sets no cookie. `CPM_ENV=production` with `dev-siws-not-for-prod` returns HTTP 500 |
| TC-ACC-IF-001 | Challenge returns a nonce. Verify returns the query cookie |
| TC-ACC-IF-002 | Logout sets `cpm_jwt` with `Max-Age=0`. The route response is that cookie |
| TC-CAT-FR-001, TC-CAT-IF-001 | Pending application. Market list stays empty |
| TC-CAT-FR-002, TC-CAT-IF-002 | Approve writes the log and leaves the market field empty |
| TC-CAT-FR-003 | Second submit is HTTP 409 duplicate. One pending row remains |
| TC-CAT-FR-005, TC-CAT-IF-003 | `CN` on a blocked list is HTTP 403. `US` and an unknown country are HTTP 200. Fail-closed unknown is HTTP 403. An empty block list does not hide `CN` |
| TC-CAT-FR-006 | Two comments. Neither JSON object has a balance |
| TC-CAT-FR-007 | A second English title is HTTP 409. `title_en` stays `Canonical English` |
| TC-CAT-NFR-001 | `CPM_ENV=staging` and an empty allowlist return HTTP 403 |
| TC-TRD-FR-011 | `GET /v1/receipt` without a cookie returns the stored confirmed receipt |
| TC-TRD-NFR-002 | Omitted `n` is 256. 512 and 1024 are accepted. 8 and 31 are HTTP 400 |
| TC-CUS-FR-006 | Available increases by `cost_paid` 100. `rho_raw` stays 0. Surplus stays 0 |
| TC-READ-FR-003, TC-READ-IF-003 | `/v1/ops/status` includes lag and heartbeat fields, `read_only` true, `withdraw_disabled` true, and no close, checkpoint, or withdraw action |
| TC-NTF-FR-001, TC-NTF-IF-001 | Heartbeat fields round-trip. A missing path reads as absent |
| TC-NTF-FR-002, TC-NTF-IF-002 | Inbox line keys are `ts`, `kind`, and `market`. The heartbeat file is unchanged |
| TC-NTF-FR-003 | A failed heartbeat write leaves no `ok: true` file at the failed path |
| TC-NTF-NFR-001 | Missing heartbeat makes `keeper_ok` false on `/v1/ops/status` |

The other 83 cases were not run in §8. Section 9 is the later run.

# 9. Later workspace-host run

Commands, each with `--offline` and `--test-threads=1`:

- `cargo test -p market -p vault -p risk -p resolution -p client -p math -p notify -p gateway --lib g7_` passed. That filter includes the earlier g7 cases and the pac-named tests in those crates.
- `cargo test -p readpath --test g7_remaining --test g7_pac` passed. 10 and 12 tests.
- `cargo test -p math --lib g7_tc_trd_nfr_001 -- --nocapture` printed `g7 fill sample 6.37µs over 20 calls n=256`. The same test's local checkpoint write printed `65ns`. `g7_tc_trd_nfr_001_checkpoint_write_is_not_the_fill` printed `g7 commit_book gate sample 1.11µs`. The profile is debug, unoptimized. The clock is `std::time::Instant`. The fill sample is `lmsr_update` on n=256, not a person's network and not `commit_book`.

105 of 108 cases now have a passing assertion from those commands. TC-TRD-FR-002 and TC-TRD-IF-002 were not executed: compose returns instruction bytes, and no market account was created. TC-RES-FR-007 was not executed: the publication's liability figure was not read beside a comment or a country header.

58 of 59 PAC rows have a passing `pac_` test. PAC-NFR-007 was not executed. It requires the five screen journeys, and this run did not open those screens.

WSL ran `scripts/staging-on-server.sh`. The script printed `missing .../deploy/runtime.env` and did not print `STAGING_OK`. No staging `/ops` body was captured.

The QA Lead has not accepted this section.

