# Gate G5 — Design Baseline Review

**Document ID:** G5-CPM-001
**Version:** 1.9.0
**Status:** Recorded
**Owner:** Software Architect
**Author:** Software Architect
**Reviewers:** Design Reviewer
**Created:** 2026-12-04
**Last Updated:** 2026-12-04

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-04 | Design Reviewer | Independent review of the Phase 5 set at 1.0.0. Two blocking comments. Rework Required. Gate P7 fails. |
| 1.1.0 | 2026-12-04 | Design Reviewer | Re-review after the 1.0.1 correction. B-G5-001 and B-G5-002 were not closed. Rework Required. Gate P7 fails. |
| 1.2.0 | 2026-12-04 | Design Reviewer | Re-review of the 1.0.2 correction. Both blocking comments are closed. Document reviews are Approved or Approved with Actions. Gate P7 is BLOCKED on the named role signatures. Baseline G5 is not established. |
| 1.3.0 | 2026-12-04 | Design Reviewer | Independent re-review of the same Phase 5 versions. Coverage is 108 requirements, 108 design rows, and 108 test cases. No new blocking comment. Gate P7 stays BLOCKED. Baseline G5 is not established. |
| 1.4.0 | 2026-12-04 | Design Reviewer | A-G5-001 through A-G5-006 are closed in the modules and the design documents. This entry records the correction. It is not a new checklist review and it does not sign Gate P7. |
| 1.5.0 | 2026-12-04 | Design Reviewer | Independent checklist review of the corrected Phase 5 set. B-G5-001 and B-G5-002 stay closed. B-G5-003 is open. The ICD review is Rework Required. Gate P7 fails. Baseline G5 is not established. |
| 1.6.0 | 2026-12-04 | Software Designer | B-G5-003, A-G5-007, and A-G5-008 are corrected in the design documents. This entry records the correction. It is not a checklist review and it does not sign Gate P7. |
| 1.7.0 | 2026-12-04 | Design Reviewer | Independent checklist review of the corrected Phase 5 set. B-G5-003, A-G5-007, and A-G5-008 are closed. No new blocking comment. Document reviews are Approved. Gate P7 is BLOCKED on the named role signatures. Baseline G5 is not established. |
| 1.8.0 | 2026-12-04 | Software Architect | The user approved the passed review. Gate P7 is PASS. Baseline G5 is established. This entry is not a new document review. |
| 1.9.0 | 2026-12-04 | Software Architect | The user directed the G6 rework. The interface pin moves to API-CPM-001 1.0.4. This entry is not a new document review and it does not sign Gate P8. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Software Architect | Approved | 2026-12-04 |
| Technical Reviewer | Design Reviewer | Complete | 2026-12-04 |
| Approver | Software Architect | Approved | 2026-12-04 |
| Interface Owner | Interface Owner | Approved | 2026-12-04 |
| Security Lead | Security Lead | Approved | 2026-12-04 |

Review 1.7.0 is the document review. Version 1.8.0 records the approval the user gave after that review found no blocking defect. It is not a new document review. The agent did not invent a personal name. The same direction supplies the Software Architect signature for the eight SDS documents, DB-CPM-001, TEST-CPM-001, and RTM-DES-CPM-001, the Interface Owner signature for API-CPM-001 and ICD-CPM-001, and the Security Lead signature for SEC-CPM-001.

## Related Documents

| Document ID | Document Title | Version reviewed |
|---|---|---|
| ENG-METH-STD-001 | Product-to-Engineering Development Methodology & Documentation Standard | 1.1.0 |
| ENG-DOC-STD-001 | Engineering Document Templates & Standards | 1.1.0 |
| ENG-WF-STD-001 | Engineering Workflow & AI Agent Orchestration Standard | current |
| G4-CPM-001 | Gate G4 — Subsystem Baseline Review | 1.6.0 |
| SYS-INT-CPM-001 | System Interaction Specification | 1.0.4 |
| SUB-SDS-ACC | Participant Access SDS | 1.0.2 |
| SUB-SDS-CAT | Market Catalog SDS | 1.0.2 |
| SUB-SDS-TRD | Trading SDS | 1.0.3 |
| SUB-SDS-RSK | Risk Capital SDS | 1.0.1 |
| SUB-SDS-CUS | Custody SDS | 1.0.2 |
| SUB-SDS-RES | Resolution SDS | 1.0.2 |
| SUB-SDS-READ | Market Read Model SDS | 1.0.2 |
| SUB-SDS-NTF | Notification SDS | 1.0.2 |
| API-CPM-001 | API Specification | 1.0.2 |
| ICD-CPM-001 | Interface Control Document | 1.0.3 |
| DB-CPM-001 | Database Design Specification | 1.0.2 |
| SEC-CPM-001 | Security Specification | 1.0.4 |
| TEST-CPM-001 | Test Specification | 1.0.3 |
| RTM-DES-CPM-001 | Design Traceability Matrix | 1.0.4 |

These are the texts read in review 1.7.0. Each related-document pin inside this set names the version in this table, or the baselined upstream version that file currently carries. The pin check found no lag.

# 1. Decision

| Item | Result |
|---|---|
| SDS review (templates §26.2) | **Approved.** The sixteen SDS checks pass on the eight SDS documents. A-G5-007 and A-G5-008 are closed. |
| API review (§26.1 and the API template) | **Approved.** Sections 1 through 10 are present. The checkpoint row is the deployed keeper key. API-CAT-008 is a read-model port. |
| ICD review (§26.1 and the ICD template) | **Approved.** Sections 1 through 7 are present. ICD-010 and ICD-019 definition headers match §2 and SYS-INT-CPM-001 1.0.4. B-G5-003 is closed. |
| Database review (§26.1 and the database template) | **Approved.** Sections 1 through 17 are present. TABLE-001 through TABLE-013 use the column table. |
| Security review (§26.1 and the security template) | **Approved.** SEC-001 through SEC-007. SEC-005 matches the deployed keeper key. |
| Test review (templates §26.2 Verification) | **Approved.** 108 cases, each with expected results, status Not Executed. |
| RTM review (template §22.2 and §22.4) | **Approved.** Sections 1 through 9. The six §22.4 questions are answered. |
| Gate P7 Software Design Approval | **PASS.** The user approved the design set named below. |
| Baseline G5 | **Established.** |

Review 1.7.0 found no blocking defect. The user then directed approval. That direction closes Gate P7. It is not a new document review.

Baseline G5 is the eight SDS documents and API-CPM-001, ICD-CPM-001, DB-CPM-001, SEC-CPM-001, TEST-CPM-001, and RTM-DES-CPM-001 at the versions in Related Documents. Those headers stay at those versions. The documents are **Baselined**. B-G5-001, B-G5-002, and B-G5-003 stay closed. A-G5-001 through A-G5-008 stay closed. The four interface glosses and the five Method-line paths remain observations. They did not block the review. Test execution remains Phase 7. An implementation baseline remains Gate G6.

Version 1.9.0 moves the API pin only. The interface baseline is API-CPM-001 1.0.4. The other versions named above stay as 1.8.0 left them. Section 9 records that move.

# 2. What was reviewed

Baseline G4 is established at G4-CPM-001 1.6.0. Phase 5 requires an SDS, and separate API, ICD, database, security, and test specifications when those concerns are not left inside the SDS. This project published them as separate documents. The applicable checklist is templates §26.2 for the SDS and for the test specification. API, ICD, database, and security use §26.1 plus the required template sections, because §26.2 has no separate bullet list for those four. Gate P7 is workflow §4.8.

Review 1.7.0 counted the baselined subsystem headings again. The count is 71 functional requirements, 28 interface requirements, and 9 non-functional requirements. The union is 108 unique identifiers. Each heading appears in the matching SDS §14, in RTM §3 exactly once, and as the related requirement of exactly one test case. Each of the 108 cases has the template test-case fields, including expected results, and status Not Executed.

Each SDS contains template sections 1.1 through 15. Each component identifier that the SDS defines has a component block with the template fields. RES-CMP-003 is defined in the Resolution SDS. The Custody SDS only cites it.

The review compared the three module statements that earlier reviews recorded as closed:

| Claim | Observation in review 1.7.0 |
|---|---|
| `compute_refund` follows ALG-CUS-006 | `compute_refund` does not call `recovery_rate`. It stores the cost basis as the liability and sets the refund phase. `refund_position_inner` credits `cost_paid`. |
| An omitted interval grid is 256, and a grid below 32 is rejected | `interval_n` uses 256 when `n` is omitted and rejects a value outside 32 through 1024. `open_interval` rejects `n` outside 32 through `MAX_N`. |
| `commit_book` accepts only the deployed keeper key | `commit_book` calls `require_keeper`, which accepts the signer only when it equals `Protocol.keeper`. `require_book_keys` remains the check for halt, wide cancel before close, and undelegate. |

Those reads confirm the recorded closures. They are not a test pass. TEST-CPM-001 still marks every case Not Executed. RTM §4 still states that no implementation reference is a G6 baseline.

# 3. Blocking comments

## 3.1 Opened in review 1.0.0

| ID | Comment | Required correction |
|---|---|---|
| B-G5-001 | IX-025, TRD-SRS-FR-015, and SUB-ARCH-TRD §8 require the keeper signature. The 1.0.0 Trading SDS, ICD-025, the API authentication table, and SEC-005 made `require_book_keys` the normative signer: market creator or a live committee member. A creator or a member need not be ACT-007. A deployed keeper key need not be either. | The normative signer is the deployed keeper key of ACT-007. The code check may be named as a gap. It must not remain the rule. |
| B-G5-002 | RTM-DES-CPM-001 1.0.0 had an introduction, a coverage table, and an open-issue list. Template §22.2 requires sections 1 through 9. §22.4 requires an explicit statement of requirements without a source, without a design, without an implementation reference, and without verification. | Add those sections. State empty sets where they are empty. Point implementation gaps at the open issues. |

## 3.2 Still open in review 1.1.0

| ID | What remained |
|---|---|
| B-G5-001 | ICD-025 request schema still said the signer is the market creator or a live committee member, while authentication already said ACT-007. SEC-005's objective still said the creator or a member. The incident sentence still treated a leaked keeper key as a roster or creator change. |
| B-G5-002 | Sections 1 through 9 existed. §7 did not state whether any subsystem requirement has no source requirement. |

## 3.3 Closed in review 1.2.0

| ID | Where the 1.0.2 text answers it |
|---|---|
| B-G5-001 | ALG-TRD-003 step 1, Trading SDS §9 and §15, API authentication table, ICD-025 request schema and authentication, SEC-005 objective, requirement, and incident sentence. One signer: the deployed keeper key. `require_book_keys` is only OI-SDS-003. |
| B-G5-002 | RTM §2 through §9. §7 states that no subsystem requirement lacks a source requirement. |

Review 1.7.0 rechecked those locations on the current texts. Both comments stay closed. SEC-005 1.0.4 names `require_keeper` and `Protocol.keeper` as the control. The requirement text is unchanged: the signer is the deployed keeper key.

## 3.4 Review 1.3.0 and the 1.4.0 correction record

Review 1.3.0 read the pre-correction versions against methodology §7.4, templates §26.2, and workflow §4.8. No new blocking comment was opened. Version 1.4.0 recorded that A-G5-001 through A-G5-006 were closed. It was not a checklist review. Review 1.5.0 was the checklist review of that correction.

## 3.5 Opened in review 1.5.0

| ID | Comment | Required correction |
|---|---|---|
| B-G5-003 | ICD-CPM-001 §2 gives ICD-010 the provider "Keeper or a late buy" and the consumer SUB-TRD. It gives ICD-019 the provider Committee and the consumer SUB-RES. Those rows match SYS-INT-CPM-001 1.0.4. The ICD-010 definition header swapped them: provider SUB-TRD, consumer "A late buy, or the keeper as a submitter only." The ICD-019 definition header also swapped them: provider "Market API blob store," consumer "Committee, citing the hash." The introduction says SYS-INT wins on who talks to whom. The definition headers contradicted that rule and contradicted §2 of the same document. | Make the ICD-010 and ICD-019 definition headers name the same provider and the same consumer as §2 and as SYS-INT-CPM-001 1.0.4. Keep the behavior sentences: close follows the clock, and the evidence bytes are not a listing. |

## 3.6 Closed in review 1.7.0

| ID | Where ICD-CPM-001 1.0.3 answers it |
|---|---|
| B-G5-003 | ICD-010 header: provider "Keeper or a late buy," consumer SUB-TRD. Purpose still says the close time is the rule and the keeper is a submitter only. ICD-019 header: provider Committee, consumer SUB-RES. The header still says the hash is part of the case and the bytes are not a listing. Both headers match §2 and SYS-INT-CPM-001 1.0.4. |

Review 1.7.0 compared every inventory row with its definition header. Four headers add a gloss and do not reverse the parties: ICD-003 says "Reviewer wallet as a public key," ICD-011 says "Committee member," ICD-012 says "Platform key," and ICD-025 says "Keeper, CMP-CLI, ACT-007" where §2 says "Keeper." The ICD-025 gloss matches the SYS-INT-CPM-001 provider. These four are not a new comment.

Version 1.6.0 recorded the text correction. It was not this checklist review.

# 4. SDS checklist

Source: templates §26.2. Applied in review 1.7.0 to the eight SDS documents at the versions in Related Documents.

| Check | Result | Evidence |
|---|---|---|
| All relevant SRS requirements have design coverage | Pass | 108 headings. Each SDS §14 names a design element. RTM §3 points at that section and at one test case. |
| Components are defined | Pass | Every component identifier defined by an SDS has a component block. The template fields are present. Custody cites RES-CMP-003. Resolution defines it. |
| Dependencies are documented | Pass | Each SDS §3.4. |
| Data structures are specified | Pass | Aggregate fields, including the heartbeat record and the inbox record named by the notification and read-model designs. |
| Data design respects defined data ownership | Pass | DB-CPM-001 §3 matches the architecture ownership. Chain accounts stay on the account inventory. PostgreSQL tables are projections, catalog rows, or the fill-journal index. |
| Algorithms are sufficiently defined | Pass | ALG-TRD-003, ALG-TRD-004, and ALG-CUS-006 still state the keeper signer, the interval grid, and the cost-paid refund. The modules match those three statements. |
| State transitions are defined where applicable | Pass | Catalog, trading, session, resolution stored phase, and the custody board. |
| Interfaces are compatible with approved interface contracts | Pass | The SDS rules for IX-025 match SYS-INT-CPM-001 1.0.4. ICD-010 and ICD-019 now match that inventory. Catalog SDS §7.2 stops at API-CAT-007. Read Model SDS §7.2 names API-CAT-008 as the resolution projection. |
| Error handling is documented | Pass | Each SDS §8. |
| Security mechanisms are specified | Pass | SEC-001 through SEC-007, and each SDS §9. |
| The design is testable | Pass | One case per requirement, with expected results. |
| Operational feasibility is addressed | Pass | Each SDS §13. The checkpoint is outside the 10 ms fill budget. |
| Implementation decisions are consistent with the architecture | Pass | The normative checkpoint signer matches SUB-ARCH-TRD §8. |
| Aggregates, invariants, domain events, and repository contracts are specified | Pass | Each SDS §5.2 through §5.7. |
| Domain services and application services are distinct | Pass | Examples: `require_buy` and `fill`; `machine::apply` and the instructions; `recovery_rate` only in ALG-CUS-004. |
| Data design follows the aggregate boundaries and does not define a second domain model | Pass | Projections and `fill_journal` are named as copies or as a set index. The replay aggregate is the file journal. |

# 5. Other document reviews

| Document | Result | Note |
|---|---|---|
| API-CPM-001 1.0.2 | Approved | Sections 1 through 10 and the convention subsections are present. Twenty-three endpoint contracts carry method, authentication, authorization, description, errors, idempotency, and related requirements. Five multi-route endpoints state the path on the Method line. The path is present. API-CAT-008 states that the resolution display route is a read-model port. The checkpoint row is the deployed keeper key. |
| ICD-CPM-001 1.0.3 | Approved | Sections 1 through 7 are present. ICD-001 through ICD-025 each name a schema, authentication, timeout, retry, and idempotency. B-G5-003 is closed. |
| DB-CPM-001 1.0.2 | Approved | Sections 1 through 17 are present. TABLE-001 through TABLE-013 have the column table, indexes, and constraints. TABLE-014 is the chain-account inventory, not a SQL table. |
| SEC-CPM-001 1.0.4 | Approved | Sections 1 through 16, including threat-model subsections 4.1 through 4.5. SEC-005 requires `Protocol.keeper`. |
| TEST-CPM-001 1.0.3 | Approved | Verification checklist passes. Scope, environment, data, expected results, and exit criteria are present. Shared fixtures are named in §6, and each case names its own data. Every status is Not Executed. |
| RTM-DES-CPM-001 1.0.4 | Approved | Sections 1 through 9. The six §22.4 questions are answered. §7 states that no subsystem requirement lacks a source requirement. Implementation references are not a G6 baseline. |

# 6. Actions

| ID | Action | Status |
|---|---|---|
| A-G5-001 | Change `compute_refund` and `refund_position` to ALG-CUS-006. | Closed. Confirmed in review 1.7.0. |
| A-G5-002 | Default an omitted interval grid to 256 and reject a grid below 32, including `interval_bounds`. | Closed. Confirmed in review 1.7.0. |
| A-G5-003 | Accept only the deployed keeper key on `commit_book`. | Closed. Confirmed in review 1.7.0. |
| A-G5-004 | Render TABLE-006 through TABLE-012 in the template's column table. | Closed. DB-CPM-001 1.0.2. |
| A-G5-005 | Give individual test cases concrete fixtures where §6 currently names only a category. | Closed. TEST-CPM-001 1.0.3. |
| A-G5-006 | Expand the components that have a responsibility section but not a full component block. | Closed. Confirmed in review 1.7.0. |
| A-G5-007 | Name API-CAT-008 in Market Read Model SDS §7.2. The API specification already assigns that route to the read model. Catalog SDS §7.2 correctly stops at API-CAT-007. | Closed. SUB-SDS-READ 1.0.2 §7.2 and the READ-SRS-FR-002 row. |
| A-G5-008 | Update related-document pins to the versions reviewed. | Closed. Review 1.7.0 compared every design-set pin with the current header. No pin lags. |

# 7. What closes G5

Review 1.7.0 closes the document reviews. It does not close Gate P7.

Gate P7 still requires the Software Architect to approve the design, the Interface Owner to approve API-CPM-001 and ICD-CPM-001, and the Security Lead to approve SEC-CPM-001. Workflow §4.8. Templates §26.3 uses BLOCKED when the document reviews can be evaluated and the named approvals are absent. This record does not supply those signatures.

Until those signatures are recorded, the design documents stay In Review. They are not Baselined. Downstream work is not authorized by this record to treat G5 as closed. Test execution remains Phase 7. An implementation baseline remains Gate G6.

Section 8 records the later user approval. It is not part of review 1.7.0.

# 8. Approval recorded in 1.8.0

The user directed approval after review 1.7.0. This section records that direction. It does not re-apply the checklist.

| Checkpoint | Result |
|---|---|
| Gate P7 | PASS for the eight SDS documents, API-CPM-001 1.0.2, ICD-CPM-001 1.0.3, DB-CPM-001 1.0.2, SEC-CPM-001 1.0.4, TEST-CPM-001 1.0.3, and RTM-DES-CPM-001 1.0.4 |
| Baseline G5 | Established |

Document versions are unchanged. Approval rows are Approved. Design statements are unchanged. Each Phase 5 document status that said In Review now says Baselined. That is the approval annotation.

The four interface glosses and the five Method-line paths remain observations. None of them is a blocking comment. Downstream implementation may rely on this design set. Executing the test cases remains Phase 7. An implementation baseline remains Gate G6.

# 9. Interface pin moved in 1.9.0

The user directed the G6 rework on 2026-12-04. This section records that direction. It does not re-apply the checklist and it does not sign Gate P8.

API-CPM-001 1.0.4 is the interface baseline. It keeps API-READ-009 and rejects a body that does not yield a `set_hash`. G5-CPM-001 1.8.0 remains the approval of API-CPM-001 1.0.2 and of every other document named in §8. No personal name is invented.

| Checkpoint | Result |
|---|---|
| Gate P7 | PASS. The design set in §8 stays established. The API pin is 1.0.4. |
| Baseline G5 | Established. |
