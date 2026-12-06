# Defect Report

**Document ID:** DEF-CPM-001
**Version:** 1.8.0
**Status:** In Review
**Owner:** QA Engineer
**Author:** QA Engineer
**Reviewers:** QA Lead
**Created:** 2026-12-05
**Last Updated:** 2026-12-06

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-05 | QA Engineer | Release-blocking gaps from the Phase 7 record. No failed case, because no case ran. |
| 1.1.0 | 2026-12-05 | QA Engineer | Closes the controls and the fill measurement that the later run finished. Leaves the unfinished rows open. |
| 1.2.0 | 2026-12-05 | Independent reviewer | Closes the G6 confirmation. Records the dirty tree as DEF-G7-007. The three cases, the screen journeys, and staging stay open. |
| 1.3.0 | 2026-12-06 | Independent reviewer | The three named host tests exist and exit 0. They do not perform the case steps. The Gaussian screen run failed. Staging still has no runtime file. The tree is still dirty. |
| 1.4.0 | 2026-12-06 | Independent reviewer | Closes DEF-G7-002, DEF-G7-005, and DEF-G7-006 on the ledger submit, the screen run, and `STAGING_OK`. DEF-G7-007 stays open. |
| 1.5.0 | 2026-12-06 | Independent reviewer | Reopens DEF-G7-006. The live chain loads the `genesis-open` objects, and this session did not print `STAGING_OK`. Adds DEF-G7-008 for the three matrix rows that remain Not Executed. DEF-G7-007 stays open. |
| 1.6.0 | 2026-12-06 | QA Engineer | Closes DEF-G7-006 on `STAGING_OK` with the validator loading `target/deploy` objects built without `genesis-open`. Closes DEF-G7-008. RTM-VER-CPM-001 1.3.0 and TEST-CPM-001 1.0.4 record the three rows Passed. DEF-G7-007 stays open. |
| 1.7.0 | 2026-12-06 | Independent reviewer | Reopens DEF-G7-005. The PASS report's market is not on the reset ledger. Adds DEF-G7-009 for the placeholder genesis authority and DEF-G7-010 for the runbook contradiction. DEF-G7-007 stays open. |
| 1.8.0 | 2026-12-06 | Release Engineer | Closes DEF-G7-005, DEF-G7-007, DEF-G7-009, and DEF-G7-010 on the deployer genesis build, the PASS journeys, the aligned runbook, and this revision. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | QA Engineer | Draft | 2026-12-05 |
| Technical Reviewer | QA Lead | Pending |  |
| Approver | Release Authority | Pending |  |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| TER-CPM-001 | Test Execution Report | 1.2.0 |
| SEC-RPT-CPM-001 | Security Test Report | 1.1.0 |
| PERF-RPT-CPM-001 | Performance Test Report | 1.1.0 |
| TEST-CPM-001 | Test Specification | 1.0.4 |
| G7-CPM-001 | Gate G7 — Release Baseline Review | 1.9.0 |

# 1. Introduction

A defect in this report is a release blocker named by methodology §9.4 or by TEST-CPM-001 §12. Version 1.8.0 closes DEF-G7-005, DEF-G7-007, DEF-G7-009, and DEF-G7-010. No release-blocking defect in this list stays open. QA Lead acceptance and Release Authority approval stay unsigned. This report does not accept the results as a release.

# 2. Open defects

| ID | Severity | Status | §9.4 item | Statement | Required correction |
|---|---|---|---|---|---|
| DEF-G7-001 | Release-blocking | Closed | 13, and the input to the phase | G6 1.7.0 is in `HEAD` `8cb7ac1`. That text establishes baseline G6 at `b30f3eb`. The independent review in G7-CPM-001 1.4.0 confirms the committed file | None for the confirmation. The dirty tree is DEF-G7-007 |
| DEF-G7-002 | Release-blocking | Closed | 1, 2, 6 | `tests/settle-flow/tests/g7_family_create.rs` `g7_tc_trd_fr_002_and_if_002_reviewer_signs_family_create` submitted `create_gaussian` and `risk_open_book` on a ProgramTest ledger. The market account exists with family Gaussian, status Trading, and a non-zero prior shard. Protocol `fee_bps` is 30 and `committee_bond` is 1, which are the protocol values, not the applicant's 999 and 9. The account id is `ids::interval` for that topic and tag. A raw id of 32 bytes of `0x03` was refused with IdMismatch 6000 and left no account. A third id submitted at `close_ts` was refused with BadClock 6007 and left no account. `g7_tc_res_fr_007_publication_reads_realized_liability_beside_comment_and_country` calls `compute_begin`, which reads `parse_grid_exposure` for the outcome cell. `board.liability` is 13. It is not 1_000_000, and it is not the comment or the country header | None for this execution. The in-process helpers in `programs/market/src/g7_exec.rs` are not this evidence |
| DEF-G7-003 | Release-blocking | Closed | 3 | SEC-001 through SEC-007 have workspace-host results in SEC-RPT-CPM-001 1.1.0. SEC-001's cookie was rejected at `/v1/submit` and was not read by a program | None for this host. Acceptance remains B-G7-007 |
| DEF-G7-004 | Release-blocking | Closed | 4 | TC-TRD-NFR-001 measured 6.4µs per fill call over 20 calls, n=256, debug profile, on 2026-12-06. The separate checkpoint sample is a local `record_checkpoint`, 605ns. The durability-drill table is still empty and is not this item | None for the fill budget |
| DEF-G7-005 | Release-blocking | Closed | 5 | `tmp/playwright-lifecycle/report.md` generated 2026-12-06 07:17:27 UTC. Verdict PASS. Gaussian market `GT5mMufjvxy2yGxVLvD1Aw25pzGEsE7VZko58DarE8T4`: create+review, open-session, trade confirmed, auction-quote, wait-close, resolve+settle Lock ρ, lp-claims, platform-claims, portfolio `claim_buttons=0`. Ops step `ops-read` passed. The payer was `Co47jLRRZ37hJMQCum6exLJwqPyNa9xS6ay4UZ9KvLMH`. Live `/v1/ops/status` names that market. The validator loaded `target/deploy/market.so` sha256 `d3d18af5db253d4e3dd0d6d1eaf50b514a2c7cf46325eecca87e944136f1b716` | None for this run |
| DEF-G7-006 | Release-blocking | Closed | 8 | This session ran `scripts/staging-on-server.sh` with `STAGING_REMOTE_BUILD=0`, `STAGING_DEPLOY_PROGRAMS=0`, and `STAGING_CHAIN_BOOTSTRAP=0`. It printed `STAGING_OK` and exited 0. Port 8899 loaded `target/deploy/{vault,market,resolution,risk}.so`. `market.so` sha256 `d3d18af5db253d4e3dd0d6d1eaf50b514a2c7cf46325eecca87e944136f1b716`. `tmp/cpm-g7-sbf/market.so` was not loaded | None for the restart line |
| DEF-G7-007 | Release-blocking | Closed | 13 | The program, service, g7 tests, runbook 1.3.0, and this defect report are the revision under test. `GENESIS_AUTHORITY` is `Co47jLRRZ37hJMQCum6exLJwqPyNa9xS6ay4UZ9KvLMH` | None once the commit that contains this file is the pinned revision. A later review confirms `git status --short` is empty on that commit |
| DEF-G7-008 | Release-blocking | Closed | 1, 2, 7 | RTM-VER-CPM-001 1.3.0 records TC-TRD-FR-002, TC-TRD-IF-002, and TC-RES-FR-007 as Passed. The coverage table is 108 Passed and 0 Not Executed. TEST-CPM-001 1.0.4 records Passed, with actual results, for those three cases. Steps and expected results were not changed | None for these three rows |
| DEF-G7-009 | Release-blocking | Closed | 8 | `target/deploy/market.so` sha256 `d3d18af5db253d4e3dd0d6d1eaf50b514a2c7cf46325eecca87e944136f1b716` was built with `MARKET_BUILD_FEATURES` unset. `GENESIS_AUTHORITY` is `Co47jLRRZ37hJMQCum6exLJwqPyNa9xS6ay4UZ9KvLMH`. Signer `ExNwWWeD2yfSek6RQXKunfQ2WF5oFFQx6Y7e8CLeoeBB` received NotOfficial 6039. The deployer `init_protocol` succeeded, signature `3JrRdPJWJDmB7j9RXKwH2ePppvvCd96s2ZhzeDiggRqNKTsmQPAnVXBjxjjU9QTYJNxeVMby69sUeMgtZ1vZ4gDu`, protocol `5qpqkJuUwt8dKroGvKrrhzv3DSDKojdqCWCjGFhGPKq1` | None for this execution |
| DEF-G7-010 | Release-blocking | Closed | 12 | OPS-RUN-CPM-001 1.3.0 §1.3, §8, and §9 record the same `STAGING_OK`, the same `/ops` body, and the same screen run | None for these three sections |

# 3. What is not in this list

No Failed status was produced. Closing these items requires execution evidence. A sentence that the source looks correct does not close them.

G6 observations A-G6-010 through A-G6-015 stay observations. This report does not promote them to defects.

# 4. Counts

| State | Count |
|---|---|
| Open, release-blocking | 0 |
| Closed | 10 |
| Product failures from a case | 0 |

Version 1.8.0 closes DEF-G7-005, DEF-G7-007, DEF-G7-009, and DEF-G7-010. DEF-G7-001 through DEF-G7-004, DEF-G7-006, and DEF-G7-008 stay closed. QA Lead acceptance and Release Authority approval stay unsigned. This report does not accept the results as a release.
