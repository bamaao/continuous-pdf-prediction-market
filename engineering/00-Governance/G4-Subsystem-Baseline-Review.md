# Gate G4 — Subsystem Baseline Review

**Document ID:** G4-CPM-001
**Version:** 1.6.0
**Status:** Recorded
**Owner:** Requirements Lead
**Author:** Requirements Lead
**Reviewers:** Architecture Reviewer, Requirements Reviewer
**Created:** 2026-12-03
**Last Updated:** 2026-12-04

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-03 | Requirements Engineer | Authoring-session inspection of the Phase 4 SRS set at 1.0.0. The checklist was applied by the author of those SRS documents. That inspection is not an independent review. |
| 1.1.0 | 2026-12-03 | Requirements Reviewer | Independent review of the same 1.0.0 SRS set and RTM-SUB-CPM-001. Two blocking comments are open. The Subsystem SRS review is Rework Required. Gate P6 fails. Baseline G4 is not established. |
| 1.2.0 | 2026-12-03 | Requirements Engineer | Author correction of B-G4-001 and B-G4-002 in the 1.0.1 SRS and RTM texts. This entry does not re-run the Subsystem SRS review and does not approve baseline G4. |
| 1.3.0 | 2026-12-03 | Requirements Reviewer | Independent review of the 1.0.1 SRS set and RTM-SUB-CPM-001. B-G4-002 is closed. B-G4-001 is not closed. Three blocking comments remain. The Subsystem SRS review is Rework Required. Gate P6 fails. Baseline G4 is not established. |
| 1.4.0 | 2026-12-03 | Requirements Engineer | Author correction of B-G4-003, B-G4-004, and B-G4-005. This entry does not re-run the Subsystem Architecture review or the Subsystem SRS review, and it does not approve baseline G4. |
| 1.5.0 | 2026-12-04 | Requirements Reviewer | Independent review of the 1.0.4 architecture delta and the corrected SRS set. B-G4-003, B-G4-004, and B-G4-005 are closed. Both document reviews are Approved. Gates P5 and P6 are BLOCKED on the named role signatures. Baseline G4 is not established. |
| 1.6.0 | 2026-12-04 | Requirements Lead | The user approved the passed review. Gates P5 and P6 are PASS. Baseline G4 is established. This entry is not a new document review. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Requirements Lead | Approved | 2026-12-04 |
| Technical Reviewer | Requirements Reviewer | Complete | 2026-12-04 |
| Approver | Requirements Lead | Approved | 2026-12-04 |

Review 1.5.0 is the document review. Version 1.6.0 records the approval the user gave after that review found no blocking defect. It is not a new document review. The agent did not invent a personal name. The same direction supplies the System Architect signature for SUB-ARCH-TRD 1.0.4 and SYS-INT-CPM-001 1.0.4, and the Requirements Lead signature for the SRS set. Version 1.4.0 remains the author's correction record.

## Related Documents

| Document ID | Document Title | Version reviewed |
|---|---|---|
| ENG-METH-STD-001 | Product-to-Engineering Development Methodology & Documentation Standard | 1.1.0 |
| ENG-DOC-STD-001 | Engineering Document Templates & Standards | 1.1.0 |
| ENG-WF-STD-001 | Engineering Workflow & AI Agent Orchestration Standard | — |
| G2-CPM-001 | Gate G2 — System Architecture Baseline Review | 1.8.0 |
| G3-CPM-001 | Gate G3 — Deployment Baseline Review | 1.5.0 |
| SYS-REQ-CPM-001 | System Requirements Specification | 1.0.3 |
| RTM-SUB-CPM-001 | Subsystem Requirement Traceability Matrix | 1.0.2 |
| SUB-SRS-ACC | Participant Access SRS | 1.0.0 |
| SUB-SRS-CAT | Market Catalog SRS | 1.0.0 |
| SUB-SRS-TRD | Trading SRS | 1.0.2 |
| SUB-SRS-RSK | Risk Capital SRS | 1.0.0 |
| SUB-SRS-CUS | Custody SRS | 1.0.0 |
| SUB-SRS-RES | Resolution SRS | 1.0.2 |
| SUB-SRS-READ | Market Read Model SRS | 1.0.1 |
| SUB-SRS-NTF | Notification SRS | 1.0.1 |
| PAC-CPM-001 | Product Acceptance Criteria | 1.0.2 |
| SYS-INT-CPM-001 | System Interaction Specification | 1.0.4 |
| SUB-ARCH-ACC | Participant Access Architecture | 1.0.3 |
| SUB-ARCH-CAT | Market Catalog Architecture | 1.0.3 |
| SUB-ARCH-TRD | Trading Architecture | 1.0.4 |
| SUB-ARCH-RSK | Risk Capital Architecture | 1.0.3 |
| SUB-ARCH-CUS | Custody Architecture | 1.0.3 |
| SUB-ARCH-RES | Resolution Architecture | 1.0.3 |
| SUB-ARCH-READ | Market Read Model Architecture | 1.0.3 |
| SUB-ARCH-NTF | Notification Architecture | 1.0.3 |

Version 1.5.0 reviews SUB-ARCH-TRD 1.0.4, SYS-INT-CPM-001 1.0.4, Trading SRS 1.0.2, Resolution SRS 1.0.2, and RTM-SUB-CPM-001 1.0.2. The other seven architectures remain 1.0.3 and Baselined. Market Read Model SRS and Notification SRS remain 1.0.1. The other four SRS documents remain 1.0.0. Section 14 is the author correction. It is not this review.

# 1. Decision

| Item | Result |
|---|---|
| Subsystem Architecture review of the 1.0.4 delta (templates §26.2 and §26.1) | **Approved.** No blocking comment is open. Evidence is §15. |
| Subsystem SRS review of the corrected set (templates §26.2 and §26.1) | **Approved.** B-G4-003, B-G4-004, and B-G4-005 are closed. No blocking comment is open. |
| Gate P5 Subsystem Architecture Approval | **PASS.** The user approved SUB-ARCH-TRD 1.0.4 and SYS-INT-CPM-001 1.0.4. The 1.0.3 pass does not by itself cover the delta. Version 1.6.0 does. |
| Gate P6 Subsystem SRS Approval | **PASS.** The user approved the SRS set named below. |
| Baseline G4 | **Established.** |

Review 1.5.0 found no blocking defect. The user then directed approval. That direction closes Gates P5 and P6. It is not a new document review.

Baseline G4 is SUB-ARCH-TRD 1.0.4, SYS-INT-CPM-001 1.0.4, the other seven architectures at 1.0.3, the eight SRS documents at the versions in Related Documents, and RTM-SUB-CPM-001 1.0.2. Those headers stay at those versions. The documents are **Baselined**. G2 remains the approval of the 1.0.3 architecture set. This baseline supersedes SUB-ARCH-TRD and SYS-INT-CPM-001 at 1.0.4. Observations F-G4-008 through F-G4-013 and open issue OI-TRD-001 stay open. They did not block the review.

Sections 3 through 9 are the 1.1.0 findings against the 1.0.0 text. Section 11 is the 1.2.0 correction record. Section 13 is the 1.3.0 review. Section 14 is the 1.4.0 correction record and is not a checklist result. Section 15 is the 1.5.0 review. Section 16 records the approval.

# 2. What was reviewed

Baseline G1, baseline G2, and baseline G3 are established. Phase 4 requires a subsystem architecture and a subsystem SRS for each bounded context. The architectures are the eight baselined files. The SRS set under review is the eight files at 1.0.0, plus RTM-SUB-CPM-001 at 1.0.0.

Methodology §6.4 also names an SDS and a test specification. Gate G4, methodology §2.4 and §6.5, closes on the Subsystem Architecture review, the Subsystem SRS review, Gate P5, and Gate P6. The SDS, API specification, ICD field schemas, database design, security specification, and test specification are Gate P7 inputs. Their absence does not by itself fail the SRS checklist. It also does not cure a gap in an allocated system requirement.

This review did not execute PAC scenarios. Three implementation facts cited by the trace matrix were read again:

| Claim | Observation |
|---|---|
| A sell does not apply a fill | `sell_set` calls `fill` with the buy flag false. `require_buy` returns `SellsClosed` before later fill steps. |
| One market accepts at most 64 quotes | `MAX_QUOTES` is 64. The quote path rejects when the count is not below that cap. |
| The heartbeat is five facts and the inbox is three | `Heartbeat` is slot, ts, last, market, and ok. `Event` is ts, kind, and market. |

Those reads are not a test pass. They confirm the three statements the SRS set makes about sell, the quote cap, and the two notification records.

Structural comparison of the eight SRS documents: 70 functional requirements, 27 interface requirements, and 9 non-functional requirements. Identifiers are unique. Each functional inventory matches its detailed headings. Each §11 lists the same identifiers as the headings. Every functional requirement has a statement, source, preconditions, input, output, postconditions, failure conditions, and acceptance criteria. Every interface requirement has input, output, failure conditions, and acceptance criteria. Every quantitative NFR has a measurement method, workload, and threshold. That structural pass does not close the two comments below.

# 3. Relationship to the 1.0.0 inspection

Version 1.0.0 applied the checklist in the authoring session and recorded no blocking defect. Workflow §5.4 does not allow that session to approve its own SRS. This review is the independent application of the same checklist. Where 1.0.0 said Pass, this review keeps Pass only for the items it rechecked and found intact. Two items fail.

# 4. Blocking comments

| ID | Comment | Required correction |
|---|---|---|
| B-G4-001 | SYS-IF-007 requires the system to expose keeper close, checkpoint, and alert through the CLI, and to keep those writes off the operations screen. SYS-OP-001 requires the same three actions from the keeper interface. Close is addressed: IX-010 and TRD-SRS-FR-008 make the close time the rule, and a keeper submission is one way that rule is applied. Alert is addressed: NTF-SRS-FR-002 and NTF-SRS-IF-002 define the inbox record and keep it off the screen. The screen prohibition is addressed in READ-SRS-FR-003. Checkpoint is not addressed. No SRS requirement states who accepts a keeper checkpoint, what it changes, when it fails, or which PAC scenario demonstrates it. RTM-SUB-CPM-001 §3 cites the heartbeat, the screen prohibition, and two negative sentences, and does not cite a checkpoint requirement. The word is also ambiguous. In Trading and in the read model it is the settlement-chain commit that must not define a fill. In Resolution §9 and in Notification's workflow sentence it is a keeper write. SUB-ARCH-RES 1.0.3 does not define that write, and the interaction inventory has no checkpoint interface. | Specify the keeper checkpoint as one testable requirement on the subsystem that owns the command, using the baselined architecture and the existing interaction inventory. State input, effect, failure, and the acceptance scenario. If the command is only the CLI component in SYS-ARCH CMP-CLI, say which subsystem instruction it submits and what that instruction must do. Do not leave RES §9 saying Resolution may accept a checkpoint the Resolution architecture does not contain. Use one meaning of checkpoint in each sentence, distinct from the settlement-chain commit that must not define a fill. Update the SYS-IF-007 row in the RTM so it cites that requirement. |
| B-G4-002 | TRD-SRS-FR-004 and TRD-SRS-FR-013 both name BR-005 as the related business rule. BR-005 is face equals 1, and Trading SRS §7 assigns it only to TRD-SRS-FR-005. SYS-FR-008, the source of FR-004, has no business rule. SYS-NFR-007, the source of FR-013, is the explicit outcome set; the system matrix names BR-016 for that NFR, and BR-016 is the canonical English identity owned by Catalog. The requirement statements themselves do not apply the face rule. The related-rule fields contradict §7 and point a reader at the wrong locked rule. | Remove the BR-005 citation from TRD-SRS-FR-004 and from TRD-SRS-FR-013. FR-004 should say that no commercial rule applies, with SYS-FR-008 as the source. FR-013 should cite only a rule that actually governs the outcome set on the position, or say that none does. §7 and the requirement fields must name the same rule. |

# 5. Subsystem Architecture checklist

Source: templates §26.2. G2-CPM-001 §7 recorded Pass for every item on the 1.0.3 set, and version 1.8.0 established that approval. This review compared the architecture headers with the SRS sources. All eight remain Version 1.0.3 and Status Baselined. No architecture statement was edited.

B-G4-001 does not reopen this review. The missing behavior is an SRS and traceability gap against a requirement the system specification already allocates. The correction has to follow SUB-ARCH-RES, SUB-ARCH-TRD, and the interaction inventory. It must not add a Resolution operation those baselined documents do not contain.

Gate P5 stays PASS.

# 6. Subsystem SRS checklist

The checklist is applied to the set. One failed item fails the review.

| Check | Result | Evidence |
|---|---|---|
| All allocated system requirements are addressed | Fail | SYS-FR-001 through SYS-FR-030 have a primary statement, and the supporting duties that are real software behavior are stated. SYS-NFR-004, SYS-NFR-008, SYS-NFR-011, SYS-NFR-012, SYS-IF-002, and SYS-IF-006 are accounted for as cross-cutting or as a client deployment unit. SYS-IF-007 is only partly addressed. B-G4-001. |
| Requirements are uniquely identified | Pass | 106 identifiers across ACC, CAT, TRD, RSK, CUS, RES, READ, and NTF. No duplicates. Inventories match the detailed functional headings. |
| Requirements are unambiguous | Fail | B-G4-001. Checkpoint names both the settlement-chain commit and an unspecified keeper write. |
| Requirements are traceable to allocated system requirements | Fail | Source fields are present. The SYS-IF-007 row in RTM §3 does not trace the checkpoint limb. B-G4-002 cites a business rule the source requirement does not use. |
| Inputs and outputs are defined where applicable | Pass | Functional and interface requirements define both. The checkpoint command has no such requirement, which is B-G4-001 rather than a missing field on an existing identifier. |
| Business rules are referenced | Fail | Where a commercial rule applies, the statement cites the BR identifier and does not copy a rate, a surplus ratio, or a tap formula. B-G4-002 cites BR-005 where it does not apply. |
| Failure conditions are addressed | Pass | Each functional and interface requirement has failure conditions, and each SRS §8 collects them. |
| Acceptance criteria are testable | Fail | Existing acceptance lines name a PAC scenario. The scenarios were not executed. The keeper checkpoint has no acceptance line. B-G4-001. |
| Interface requirements are documented | Pass | Wallet sign-in, application, review, quote, buy, sell, receipt, settlement movement, heartbeat, inbox, and the operations read are separate interface requirements. The missing checkpoint command is B-G4-001. |
| NFRs are measurable where applicable | Pass | TRD-SRS-NFR-001 states 10 milliseconds, the excluded network, and the measurement point. TRD-SRS-NFR-002 states 256, 512, 1024, below 32, and a default that is not 8. The three settlement-chain NFRs state that missing 10 milliseconds is not a failure of those actions. Security NFRs state the forbidden action. No SRS adds a monthly availability percentage or an accessibility level. |
| Requirements use the ubiquitous language of the bounded context | Pass | Each SRS §1.3 points at the architecture §5.1 and does not supply a second glossary. Coverage and recovery rate are not used as synonyms. Query credential and trading session stay apart. Heartbeat and inbox event stay different. The checkpoint ambiguity is B-G4-001, not a second glossary. |
| Requirements do not prescribe aggregate design, persistence schema, or software layering | Pass | The 1.0.0 text does not name a nonce, a table, a database product, or a framework. Component lines cite an architecture section. Scope sections leave schemas and layering to the later design baseline. |

# 7. Phase 4 completion criteria

Source: methodology §6.5. These conditions describe the engineering content. They do not close Gate P6 by themselves.

| Criterion | Result | Evidence |
|---|---|---|
| 1. Responsibility and boundary approved | Pass | Carried from the baselined architectures. SRS §1.2 restates the same exclusions. |
| 2. Internal architecture documented | Pass | Architecture §4, unchanged. |
| 3. SRS complete | Fail | Template sections 1 through 12 are present. Completeness against the allocated requirements fails on B-G4-001. |
| 4. Requirements traceable to system requirements | Fail | B-G4-001 and B-G4-002. |
| 5. External interfaces defined | Fail | The interfaces that are written are at requirement level. Field-level schemas remain a Phase 5 ICD or API specification. The keeper checkpoint interface is not defined. |
| 6. Data ownership established | Pass | Architecture §6. The SRS states retained facts and validation. It does not assign a store. |
| 7. Security requirements addressed | Pass | Session, allowlist, platform timeout, fee claim, public fills, and the read-only operations view are SRS requirements traced to SYS-NFR-005, SYS-NFR-010, and SYS-FR-029. |
| 8. Test strategy defined | Pass | Architecture §9.1, already accepted at G2. SRS §10 names the same PAC evidence. Executing it is a later gate. |
| 9. Dependencies documented | Pass | Architecture §2.4 and §7. SRS assumptions name the owning context for facts they do not decide. |
| 10. Bounded context and ubiquitous language approved | Pass | Carried from Gate P5. The SRS uses that language, except the checkpoint wording in B-G4-001. |
| 11. Aggregate consistency boundaries identified | Pass | Architecture §5.3. The SRS does not redraw them. |

# 8. Quality criteria

Source: templates §26.1.

| Criterion | Result | Note |
|---|---|---|
| Completeness | Fail | Required headings are present. SYS-IF-007's checkpoint limb is absent. |
| Correctness | Pass | The sell path, the quote cap, and the two notification records match the code that was read. This is not a full code audit. |
| Consistency | Fail | TRD-SRS-FR-004 and TRD-SRS-FR-013 disagree with Trading SRS §7. Resolution §9 names a checkpoint write that SUB-ARCH-RES does not define. |
| Traceability | Fail | B-G4-001 and B-G4-002. Related-document tables otherwise pin the architectures and the system requirements at 1.0.3. |
| Verifiability | Fail | Named PAC scenarios are testable and were not executed. The checkpoint command has nothing to execute. |
| Clarity | Fail | Two uses of checkpoint in the SRS set. |
| Maintainability | Pass | Surplus ratios, the recovery-rate formula, and the tap cap stay in BR-CPM-001. CUS-SRS-FR-008 repeats the zero-surplus closure already stated in SYS-FR-022 and cites BR-011 for the split. It does not copy the 20/70/30 figures. |
| Reviewability | Pass | Open-issues sections say none. That is accurate only after B-G4-001 and B-G4-002 are closed. Approval rows remain Pending, which matches a set that is not approved. |

# 9. Observations

These observations do not by themselves add a blocking comment.

| ID | Observation |
|---|---|
| F-G4-001 | TRD-SRS-NFR-002 says a requested grid below 32 is warned or rejected. SYS-NFR-003, already baselined, uses the same alternative. This review does not reopen that system requirement. |
| F-G4-002 | SYS-FR-022's supporting duty on SUB-RES is publication of the rate. RES-SRS-FR-004 states that publication under SYS-FR-018. The RTM row for SYS-FR-022 does not repeat SUB-RES. The behavior is not missing. |
| F-G4-003 | SYS-FR-027's supporting sources are named in the description of READ-SRS-FR-002. Custody, Trading, and Resolution do not need a second requirement to remain the owners of those facts. |
| F-G4-004 | Version 1.0.0 of this record said the author found no blocking defect. That statement is the author's inspection. It is not the outcome of review 1.1.0. |

# 10. What closes G4

This section is the 1.2.0 exit condition. Review 1.3.0 performed that review and did not approve the 1.0.1 set. The current exit condition is §13.7.

The author correction is the 1.0.1 set recorded in §11. The baselined architectures were not changed.

An independent Requirements Reviewer applies templates §26.2 to that corrected set. Review 1.1.0 does not carry forward as approval of the corrected text.

If that later review is Approved or Approved with Actions, the Requirements Lead or the Subsystem Owner approves the SRS set. That approval is Gate P6. Gate P5 is already PASS. Both checkpoints, with both document reviews Approved or Approved with Actions, establish baseline G4.

Until then the SRS documents stay unapproved. Downstream design that needs an approved SRS is not baselined.

# 11. Author correction recorded in 1.2.0

The Requirements Engineer changed the documents. This section is the correction record. It is not a second application of the checklist.

| Comment | Where the 1.0.1 text answers it |
|---|---|
| B-G4-001 | TRD-SRS-FR-015 and TRD-SRS-IF-006 require the keeper checkpoint: the commit of a delegated book, submitted by CMP-CLI, refused to a trading session and to the operations screen, and not the criterion that a fill exists. Acceptance names PAC-FR-028 and PAC-FR-029. Resolution §9 states that Resolution does not accept that write. Notification and the read model use "keeper checkpoint" for that commit and "settlement-chain checkpoint" for the fill criterion. RTM §3 traces SYS-IF-007 and SYS-OP-001 to those requirements. The eight architectures were not edited. |
| B-G4-002 | TRD-SRS-FR-004 and TRD-SRS-FR-013 cite no business rule. Trading SRS §7 assigns BR-005 only to TRD-SRS-FR-005. |

# 12. Change History

| Version | Date | Description |
|---|---|---|
| 1.0.0 | 2026-12-03 | Authoring-session inspection. Checklist marked Pass. Formal §26.3 outcome not issued. Gate P6 left blocked on an independent review. |
| 1.1.0 | 2026-12-03 | Independent review of the 1.0.0 set. B-G4-001 and B-G4-002 open. Subsystem SRS review Rework Required. Gate P6 FAIL. Baseline G4 not established. |
| 1.2.0 | 2026-12-03 | Author correction in the 1.0.1 SRS and RTM texts. Checklist not re-run. Gate P6 remains FAIL. Baseline G4 not established. |
| 1.3.0 | 2026-12-03 | Independent review of the 1.0.1 set. B-G4-002 closed. B-G4-003, B-G4-004, and B-G4-005 open. Subsystem SRS review Rework Required. Gate P6 FAIL. Baseline G4 not established. |
| 1.4.0 | 2026-12-03 | Author correction of B-G4-003, B-G4-004, and B-G4-005. Checklist not re-run. Gate P5 is open for the architecture delta. Gate P6 remains FAIL. Baseline G4 not established. |
| 1.5.0 | 2026-12-04 | Independent review of the 1.0.4 delta and the corrected SRS set. Both document reviews Approved. Gates P5 and P6 BLOCKED on the named signatures. Baseline G4 not established. |
| 1.6.0 | 2026-12-04 | User approved the passed review. Gates P5 and P6 PASS. Baseline G4 established. Not a new document review. |

# 13. Independent review of the 1.0.1 set

This section is review 1.3.0. The text under review is Trading, Resolution, Market Read Model, and Notification at 1.0.1, the other four SRS documents at 1.0.0, and RTM-SUB-CPM-001 at 1.0.1. The eight architectures were read at 1.0.3 and were not edited. PAC-CPM-001 1.0.2 and SYS-INT-CPM-001 1.0.2 were read for the new acceptance lines and for the missing interaction. `programs/market/src/lib.rs` `commit_book` was read to check the author's implementation note. That read is not a test pass and is not an architecture approval.

Heading count of the eight SRS documents: 108 requirement headings. Trading contributes 15 functional, 6 interface, and 2 non-functional headings. The RTM's count of 71 functional, 28 interface, and 9 non-functional headings matches that total. TRD-SRS-FR-015 and TRD-SRS-IF-006 are the added identifiers. No second heading uses either identifier.

## 13.1 Disposition of the 1.1.0 comments

| ID | Disposition |
|---|---|
| B-G4-002 | **Closed.** TRD-SRS-FR-004 cites SYS-FR-008 and no commercial rule. TRD-SRS-FR-013 cites SYS-NFR-007 and says BR-016 belongs to Market Catalog and BR-005 belongs to TRD-SRS-FR-005. Trading SRS §7 assigns BR-005 only to TRD-SRS-FR-005. |
| B-G4-001 | **Not closed.** The 1.0.1 text does add a requirement, splits the two checkpoint phrases, removes the Resolution acceptance sentence, and updates the RTM row. Those edits do not satisfy the constraint that the requirement follow SUB-ARCH-TRD 1.0.3 and the interaction inventory. The acceptance lines are also not executable as written. The open defects are B-G4-003, B-G4-004, and B-G4-005. |

## 13.2 Blocking comments

| ID | Comment | Required correction |
|---|---|---|
| B-G4-003 | TRD-SRS-FR-015 and TRD-SRS-IF-006 require Trading to accept a keeper commit of a delegated book, to record it on the settlement chain, and to refuse a trading session and the operations screen. SUB-ARCH-TRD 1.0.3 does not contain that command. §5.1 defines a settlement-chain checkpoint only as "not a receipt." §5.6 and §5.8 stop at create, delegate, buy, and close. §7.1 lists create-by-family, the two buy instructions, delegate instructions, session instructions, and the rejecting sells. §8 authorizes signatures for create, session changes, and buys. §10 says the keeper may submit close. §12 does not allocate SYS-IF-007. SYS-INT-CPM-001 has no checkpoint interaction. IX-010 is close. The SRS trace cites §10 for a behavior that section does not state. "Keeper checkpoint" is also not a term in the architecture glossary that the SRS claims to use. Notification architecture §5.8 says the keeper finishes a checkpoint and then writes the heartbeat. It does not name the chain instruction. SYS-IF-007's body says ACT-007 uses SUB-TRD and SUB-RES interfaces. SYS-REQ §9 and the decomposition owner table do not list SYS-IF-007. `commit_book` in the current program writes `trades_root` and `commit_ts` for a delegated market and does not move vault USDC. That confirms the author's code note. It does not allocate the command in the baselined architecture. | Add a reviewed architecture delta that names the command in the Trading ubiquitous language, workflows, provided interfaces, keeper authority, and requirement allocation, and add the interaction row. Re-approve that delta under the Subsystem Architecture checklist. Gate P5 must pass again for the delta. Then align FR-015 and IF-006 with the approved instruction, including the refusal cases. Until that delta exists, delete the trace to §10. A sentence that leaves the command only on CMP-CLI must name an instruction already in §7.1 and state what that instruction does. |
| B-G4-004 | AC-TRD-018 is defined twice. On TRD-SRS-FR-014 it is "the buy decision does not read coverage," tied to PAC-FR-014. On TRD-SRS-FR-015 it is "the keeper interface can commit a delegated book, and the operations screen cannot," tied to PAC-FR-029. TRD-SRS-IF-006 cites AC-TRD-018. One identifier now names two tests. | Give the keeper acceptance lines identifiers that FR-001 through FR-014 do not already use. Keep AC-TRD-018 on the coverage statement. |
| B-G4-005 | The new acceptance lines cite PAC-FR-028 and PAC-FR-029. PAC-FR-028's procedure is a trading-node crash before a settlement-chain checkpoint. Its expected result is that a receipted fill remains after replay and an unreceipted buy is not a position. PAC-FR-029's procedure is opening `/ops` and looking for a withdraw. Its expected result is the operations figures and the absence of a withdraw that moves USDC. Neither procedure submits a keeper commit, rejects a book that is not delegated, or checks that a trading session cannot submit the commit. Executing the named scenarios would not demonstrate FR-015. | Cite a scenario whose procedure and expected result include the commit, the non-delegated refusal, the session refusal, and the screen prohibition. If PAC-CPM-001 1.0.2 has no such scenario, say so in Trading SRS §12 and do not cite PAC-FR-028 or PAC-FR-029 as the evidence that the commit happened. A new product scenario is a product-baseline change. This SRS review does not open that baseline. |

## 13.3 Subsystem SRS checklist

The checklist is applied to the 1.0.1 set. One failed item fails the review.

| Check | Result | Evidence |
|---|---|---|
| All allocated system requirements are addressed | Fail | The 1.0.0 coverage of SYS-FR-001 through SYS-FR-030 stands. SYS-IF-007 now has a Trading statement for the checkpoint limb, and Resolution §9 says Resolution does not accept it. That statement is not an allocated behavior of the approved Trading architecture. B-G4-003. |
| Requirements are uniquely identified | Pass | 108 headings. FR-015 and IF-006 appear once each. The duplicate AC-TRD-018 is an acceptance-identifier collision, recorded as B-G4-004, not a second requirement identifier. |
| Requirements are unambiguous | Fail | B-G4-004. The 1.0.1 sentences do separate "keeper checkpoint" from "settlement-chain checkpoint," and Trading SRS §9 says the second phrase is the same commit used only as a negative fill criterion. That split is readable. The shared acceptance identifier is not. |
| Requirements are traceable to allocated system requirements | Fail | Source fields cite SYS-IF-007 and SYS-OP-001, and RTM §3 cites FR-015 and IF-006. The architecture column cites SUB-ARCH-TRD §10, which does not contain the command. B-G4-003. B-G4-002 is closed. |
| Inputs and outputs are defined where applicable | Pass | FR-015 and IF-006 state the delegated market, the keeper signature, the commit or a refusal, and no new position. |
| Business rules are referenced | Pass | §7 and the requirement fields now agree. BR-005 remains on FR-005 only. |
| Failure conditions are addressed | Pass | FR-015 states the non-delegated failure and the session or screen submission as defects. §8 lists both. |
| Acceptance criteria are testable | Fail | B-G4-004 and B-G4-005. The lines name PAC scenarios. Those scenarios do not perform the new behavior, and one identifier denotes two expected results. |
| Interface requirements are documented | Fail | IF-006 is written. It is not in the approved interaction inventory, and §7.1 of the Trading architecture does not list it. B-G4-003. |
| NFRs are measurable where applicable | Pass | Unchanged from review 1.1.0. The 1.0.1 text adds no NFR. |
| Requirements use the ubiquitous language of the bounded context | Fail | The four edited SRS documents still point §1.3 at the architecture glossary and do not add a second glossary section. "Keeper checkpoint" is not a term in SUB-ARCH-TRD §5.1. B-G4-003. |
| Requirements do not prescribe aggregate design, persistence schema, or software layering | Pass | FR-015 states the duty to accept the commit and the effects that are forbidden. It does not name a table, a nonce, a database product, or a framework. The component line cites an architecture section. |

## 13.4 Phase 4 completion criteria

| Criterion | Result | Evidence |
|---|---|---|
| 1. Responsibility and boundary approved | Pass | Carried from the 1.0.3 architectures. |
| 2. Internal architecture documented | Pass | Architecture §4, unchanged. |
| 3. SRS complete | Fail | B-G4-003. The checkpoint limb is written outside the approved boundary. |
| 4. Requirements traceable to system requirements | Fail | B-G4-003. |
| 5. External interfaces defined | Fail | IF-006 has requirement text. The approved interaction inventory has no row for it. |
| 6. Data ownership established | Pass | Unchanged. The SRS does not assign a store to the commit. |
| 7. Security requirements addressed | Pass | FR-015 refuses a trading session and the operations screen. Session, allowlist, and read-only operations requirements from review 1.1.0 remain. |
| 8. Test strategy defined | Fail | Architecture §9.1 still has no keeper-commit case. The new SRS lines cite PAC scenarios that do not run the command. B-G4-005. |
| 9. Dependencies documented | Pass | CMP-CLI remains outside the bounded context. The caller statement is explicit. |
| 10. Bounded context and ubiquitous language approved | Fail | The language approved at P5 does not include the new command term. B-G4-003. |
| 11. Aggregate consistency boundaries identified | Pass | The SRS does not redraw MarketBook or TradingSession. It says the commit does not create a position and does not close the book. |

## 13.5 Quality criteria

| Criterion | Result | Note |
|---|---|---|
| Completeness | Fail | B-G4-003. |
| Correctness | Pass | The commit note matches `commit_book`: a delegated market, a recorded commit, no vault USDC movement. This is not a full code audit. |
| Consistency | Fail | The SRS cites architecture §10 for a command §10 does not contain. Resolution §9 no longer claims Resolution accepts the write. That part of the 1.0.0 contradiction is gone. |
| Traceability | Fail | B-G4-003. B-G4-002 is closed. |
| Verifiability | Fail | B-G4-005. |
| Clarity | Fail | B-G4-004. The two checkpoint phrases are now distinct in the sentences that use them. |
| Maintainability | Pass | No rate, surplus ratio, or tap formula was copied into the correction. |
| Reviewability | Pass | The correction is localized, and the approval rows remain Pending. |

## 13.6 Observations

| ID | Observation |
|---|---|
| F-G4-005 | Trading SRS §9 states that the settlement-chain checkpoint in the fill rule is the same commit as the keeper checkpoint, used only as a negative criterion. The sentences that need one meaning use one phrase. |
| F-G4-006 | `undelegate_book` is a second program instruction. SYS-IF-007 names close, checkpoint, and alert. This review does not treat undelegate as the checkpoint limb. |
| F-G4-007 | SYS-REQ §9 has no row for SYS-IF-007 or SYS-OP-001. The body allocation sentences are the system allocation. The decomposition owner table also omits SYS-IF-007. That gap belongs to the system baseline. This review does not reopen G2. The SRS still has to follow the approved subsystem architecture. |

## 13.7 What closes G4

An author corrects B-G4-003, B-G4-004, and B-G4-005. If the correction changes a baselined architecture or the interaction inventory, the Subsystem Architecture review runs again on that delta and Gate P5 passes for the delta. An independent Requirements Reviewer then applies templates §26.2 to the corrected SRS set. Review 1.3.0 does not approve that later text.

If that later SRS review is Approved or Approved with Actions, the Requirements Lead or the Subsystem Owner approves the SRS set. That approval is Gate P6. Gate P5 must still be PASS, including any delta. Both checkpoints, with both document reviews Approved or Approved with Actions, establish baseline G4.

Until then the SRS documents stay unapproved. Downstream design that needs an approved SRS is not baselined.

# 14. Author correction recorded in 1.4.0

The Requirements Engineer changed the documents named below. This section is the correction record. It is not an application of the checklist, and it does not close Gate P5 or Gate P6.

| Comment | Where the corrected text answers it |
|---|---|
| B-G4-003 | SUB-ARCH-TRD 1.0.4 names the keeper checkpoint in §5.1, the MarketBook and TradingSession invariants, the workflow, §7.1 (`commit_book`), §8, §10, and the SYS-IF-007 allocation. Resolution does not receive the command. SYS-INT-CPM-001 1.0.4 adds IX-025, including the refusal cases, and leaves IX-010 as close. TRD-SRS-FR-015 and TRD-SRS-IF-006 cite §5.1, §7.1, §8, and IX-025. They no longer cite §10 as the authority for the command. |
| B-G4-004 | AC-TRD-018 stays on TRD-SRS-FR-014. The keeper lines are AC-TRD-020 and AC-TRD-021. TRD-SRS-IF-006 cites those two identifiers. |
| B-G4-005 | AC-TRD-020 and AC-TRD-021 state the commit, the non-delegated refusal, the session refusal, the screen prohibition, and the effects on position, receipt, and USDC. They do not cite PAC-FR-028 or PAC-FR-029. Trading SRS §12 records OI-TRD-001: PAC-CPM-001 1.0.2 has no scenario that runs this procedure. The product baseline was not opened. SUB-ARCH-TRD §9.1 records the same gap. RTM §3 no longer treats those two PAC identifiers as evidence that the commit happened. |

The 1.0.4 architecture and interaction texts are In Review. Their approval rows are Pending. An Architecture Reviewer still has to apply the Subsystem Architecture checklist to the delta. An independent Requirements Reviewer then applies the Subsystem SRS checklist to Trading SRS 1.0.2, Resolution SRS 1.0.2, and RTM 1.0.2. Review 1.3.0 does not approve that text.

# 15. Independent review of the 1.0.4 delta and the corrected SRS set

This section is review 1.5.0. It is the review §13.7 and §14 required. The text under review is SUB-ARCH-TRD 1.0.4, SYS-INT-CPM-001 1.0.4, Trading SRS 1.0.2, Resolution SRS 1.0.2, Market Read Model SRS 1.0.1, Notification SRS 1.0.1, the other four SRS documents at 1.0.0, and RTM-SUB-CPM-001 1.0.2. The other seven architectures were confirmed at Version 1.0.3 and Status Baselined and were not edited. PAC-CPM-001 was not edited. `programs/market/src/lib.rs` `commit_book` and `require_book_keys` were read again. That read is not a test pass and is not an implementation approval.

Heading count of the eight SRS documents is unchanged from review 1.3.0: 71 functional, 28 interface, and 9 non-functional headings, 108 in total. Trading still contributes 15 functional, 6 interface, and 2 non-functional headings. No heading was added or removed by the 1.0.2 text.

## 15.1 Disposition of the 1.3.0 comments

| ID | Disposition |
|---|---|
| B-G4-003 | **Closed.** SUB-ARCH-TRD §5.1 defines keeper checkpoint. §5.3 states the MarketBook and TradingSession invariants. §5.6 names `KeeperCheckpointRecorded`. §5.8 puts the command in the workflow and says it is not the crash replay. §7.1 names `commit_book`, the delegated-book acceptance, and the three refusals, and says IX-025 is that instruction. §8 requires the keeper signature and refuses a session and the operations screen. §10 separates the command from close. §12 allocates the keeper-checkpoint limb of SYS-IF-007 to Trading and says Resolution does not accept it. SYS-INT-CPM-001 adds IX-025 in the inventory, sequence §5.7, the message contract, the two failure rows, the timeout row, the idempotency row, the transaction boundary, the signature rule, and the trace to SYS-IF-007 and SYS-OP-001. IX-010 remains close. TRD-SRS-FR-015 and TRD-SRS-IF-006 cite §5.1, §7.1, §8, and IX-025. They do not cite §10 as the authority for the command. Resolution SRS §9 names IX-025 and says this context does not accept it. |
| B-G4-004 | **Closed.** AC-TRD-018 appears only on TRD-SRS-FR-014 and still means the buy decision does not read coverage. The keeper lines are AC-TRD-020 and AC-TRD-021. TRD-SRS-IF-006 cites those two identifiers and does not cite AC-TRD-018. |
| B-G4-005 | **Closed.** AC-TRD-020 states the delegated commit, the non-delegated refusal, the session refusal, and the screen prohibition. AC-TRD-021 states no new position, no removed receipt, and no USDC movement. Neither line cites PAC-FR-028 or PAC-FR-029. Trading SRS §12 records OI-TRD-001. SUB-ARCH-TRD §9.1 records the same missing procedure. RTM §3 and §5 say PAC-CPM-001 1.0.2 does not run this limb. PAC-CPM-001 was not changed. |

## 15.2 Blocking comments

None. The observations in §15.6 do not require a change before this document review can be approved.

## 15.3 Subsystem Architecture checklist

The checklist is applied to the 1.0.4 delta. The other seven architectures stay at the Gate P5 approval recorded in G2-CPM-001 1.8.0. One failed item would fail this review.

| Check | Result | Evidence |
|---|---|---|
| Major system capabilities are allocated | Pass | The new capability is the keeper checkpoint of a delegated book. §2.2 and §12 name it. Close and alert stay where they were. |
| Subsystem boundaries are explicit | Pass | CMP-CLI submits the instruction and holds no aggregate. Resolution does not receive the command. The operations screen remains the read model. |
| Responsibilities have no unresolved ownership conflicts | Pass | Trading owns the commit. Notification still owns the heartbeat and the alert. IX-010 remains close. IX-025 is not IX-010. The system sentence that also names SUB-RES is F-G4-008. |
| Internal architecture is documented | Pass | §4.2 assigns the instruction to TRD-CMP-001. The diagram adds the keeper path to MarketBook. |
| Data ownership is defined | Pass | §6. The commit records the delegated book and does not replace a receipt. The journal stays with the read model. No new store is assigned. |
| Dependencies are documented | Pass | §2.4 is unchanged. The caller is CMP-CLI, outside the bounded context. |
| Cross-subsystem interactions are defined | Pass | IX-025 is specified from the inventory through §13. A later heartbeat write is excluded from the interaction. |
| Interface ownership is established | Pass | SUB-TRD owns the commit. The keeper, CMP-CLI, and ACT-007 are one caller, not a second owner. |
| Applicable system requirements are allocated | Pass | §1.3 and §12 allocate the keeper-checkpoint limb of SYS-IF-007 and the supporting duty of SYS-OP-001. |
| Security requirements are addressed | Pass | §8 and IX-025 require the keeper signature and refuse a trading session and the operations screen. The signer set in the current program is F-G4-009. |
| A test strategy is defined | Pass | §9.1 names the commit, both refusals, the screen prohibition, and the forbidden effects. It records that PAC-CPM-001 1.0.2 has no such scenario. That is the strategy and the known gap, not a missing case. |
| The subsystem is exactly one bounded context | Pass | The command is inside Trading. No second context was added. |
| The ubiquitous language is defined and owned here | Pass | §5.1 defines keeper checkpoint and says the settlement-chain checkpoint in the receipt rule is that same commit used only as a negative criterion. |
| Aggregates and their consistency boundaries are defined | Pass | MarketBook and TradingSession keep their boundaries. The commit does not create a fill, freeze the density, close trading, or move USDC. The session cannot submit it. |

## 15.4 Subsystem SRS checklist

The checklist is applied to the corrected set. One failed item would fail this review.

| Check | Result | Evidence |
|---|---|---|
| All allocated system requirements are addressed | Pass | SYS-FR-001 through SYS-FR-030 keep the coverage accepted in review 1.1.0. SYS-IF-007 now has close on TRD-SRS-FR-008, the keeper checkpoint on TRD-SRS-FR-015 and TRD-SRS-IF-006, the alert and the heartbeat on Notification, and the screen prohibition on READ-SRS-FR-003. Resolution SRS §9 refuses the checkpoint. |
| Requirements are uniquely identified | Pass | 108 headings. FR-015 and IF-006 appear once each. AC-TRD-020 and AC-TRD-021 are not reused. AC-TRD-019 is unused. That gap is F-G4-011. |
| Requirements are unambiguous | Pass | Each sentence that needs one role uses either keeper checkpoint or settlement-chain checkpoint. §5.1 says the second phrase is the same commit used only as a negative fill criterion. The acceptance identifiers no longer collide. |
| Requirements are traceable to allocated system requirements | Pass | FR-015 and IF-006 cite SYS-IF-007 and SYS-OP-001. RTM §3 cites those requirements and IX-025. The architecture citations are §5.1, §7.1, and §8, which contain the command. B-G4-002 stays closed. |
| Inputs and outputs are defined where applicable | Pass | FR-015 and IF-006 state the delegated market, the keeper signature, the record or a refusal, and no new position. |
| Business rules are referenced | Pass | Trading SRS §7 assigns BR-005 only to TRD-SRS-FR-005. FR-004 and FR-013 cite no business rule. FR-015 says the commit is not a commercial rule and leaves BR-023 on FR-010. |
| Failure conditions are addressed | Pass | A book that is not delegated records nothing. A session or an operations-screen submission is refused. §8 lists both. |
| Acceptance criteria are testable | Pass | AC-TRD-020 and AC-TRD-021 state observable results. They were not executed. OI-TRD-001 says which product scenario is absent. Execution remains a later gate. The lines no longer point at a scenario that does not perform the command. |
| Interface requirements are documented | Pass | IF-006 is the requirement. IX-025 is the interaction. §7.1 lists the instruction. |
| NFRs are measurable where applicable | Pass | Unchanged from review 1.1.0. The corrected text adds no NFR. The checkpoint is stated to be outside the fill budget. |
| Requirements use the ubiquitous language of the bounded context | Pass | Trading SRS §1.3 names SUB-ARCH-TRD §5.1 as the glossary and does not define a second keeper checkpoint. The pointer table omits the new term. That omission is F-G4-010. The requirements use the term §5.1 defines. |
| Requirements do not prescribe aggregate design, persistence schema, or software layering | Pass | FR-015 states the duty, the refusals, and the forbidden effects. It cites the architecture section for the instruction. It does not name a table, a nonce, a database product, or a framework. |

## 15.5 Phase 4 completion criteria and quality criteria

| Criterion | Result | Evidence |
|---|---|---|
| 1. Responsibility and boundary approved | Pass | The delta states the boundary. The document approval that makes the architecture baselined is still the System Architect signature. The engineering content is complete. |
| 2. Internal architecture documented | Pass | §4 and §5, including the new command. |
| 3. SRS complete | Pass | Template sections remain present. The checkpoint limb is a requirement inside the architecture the delta defines. |
| 4. Requirements traceable to system requirements | Pass | RTM §3. |
| 5. External interfaces defined | Pass | IX-025 is defined at interaction level. Field-level schemas remain a Phase 5 ICD or API specification. |
| 6. Data ownership established | Pass | Unchanged ownership. The commit does not assign a new store. |
| 7. Security requirements addressed | Pass | Session, allowlist, fee claim, public fills, the read-only screen, and the keeper-only checkpoint. |
| 8. Test strategy defined | Pass | §9.1 names the case and the missing PAC scenario. SRS §10 and §12 name the same evidence and the same gap. |
| 9. Dependencies documented | Pass | CMP-CLI remains outside the bounded context. |
| 10. Bounded context and ubiquitous language approved | Pass | The term is defined in the Trading architecture. The SRS uses it. Language approval still waits on the System Architect signature for this delta. |
| 11. Aggregate consistency boundaries identified | Pass | The SRS does not redraw MarketBook or TradingSession. |

| Quality criterion | Result | Note |
|---|---|---|
| Completeness | Pass | SYS-IF-007's three writes each have an owner and a requirement. |
| Correctness | Pass | `commit_book` records `trades_root` and `commit_ts` only when `market.delegated` is set, and the function body does not move vault USDC. This is not a full code audit. The signer check is wider than the keeper sentence. F-G4-009. |
| Consistency | Pass | The SRS, the Trading architecture, IX-025, and Resolution §9 name the same command and the same owner. IX-010 stays close. |
| Traceability | Pass | B-G4-003 is closed. The Trading architecture related-document table does not pin the interaction specification. F-G4-012. |
| Verifiability | Pass | AC-TRD-020 and AC-TRD-021 can be executed as written. No PAC identifier claims to have done so. |
| Clarity | Pass | The two checkpoint phrases stay distinct. The acceptance identifiers are unique. |
| Maintainability | Pass | No rate, surplus ratio, or tap formula was copied into the delta. |
| Reviewability | Pass | OI-TRD-001 is stated. Approval rows on the source documents remain Pending, which matches a set whose named approvers have not signed. |

## 15.6 Observations

| ID | Observation |
|---|---|
| F-G4-008 | SYS-IF-007's allocation sentence still says ACT-007 uses SUB-TRD and SUB-RES interfaces. ACT-007's context definition is close, checkpoint, and the heartbeat. The three writes are now Trading and Notification. IX-012 remains the platform timeout and is not IX-025. This is the same class of system-baseline gap as F-G4-007. This review does not reopen G2. |
| F-G4-009 | `require_book_keys` accepts `market.creator` or a committee member. SUB-ARCH-TRD §8 and IX-025 require the keeper signature and refuse a trading session and the operations screen. They do not name the creator or the committee member. A trading session fails that key check unless the session key is the creator or a member. Alignment of the named instruction with the keeper sentence belongs to a later design or implementation review. It does not remove the SYS-IF-007 limb. |
| F-G4-010 | Trading SRS §1.3 lists five pointers into SUB-ARCH-TRD §5.1 and does not list keeper checkpoint. The section already says §5.1 is the glossary, and §5.1 defines the term. The table is not a second definition. |
| F-G4-011 | AC-TRD-019 is not used. AC-TRD-018, AC-TRD-020, and AC-TRD-021 each have one meaning. |
| F-G4-012 | SUB-ARCH-TRD's related-document table does not pin SYS-INT-CPM-001 1.0.4. §7.1 and the SRS cite IX-025. Notification architecture 1.0.3 still says the keeper finishes "a checkpoint" and then writes the heartbeat. Notification SRS 1.0.1 uses keeper checkpoint for that commit and keeps the heartbeat in this context. The baselined notification architecture was not part of the delta. Its sentence remains true. |
| F-G4-013 | The IX-025 retry row says a chain signature in that group is accepted once. A later `commit_book` with a new signature can overwrite `trades_root` and `commit_ts`. The idempotency row requires that a repeated checkpoint still create no position and move no USDC. Those effects hold. The text does not require the book record to be write-once. |

## 15.7 What closes G4

Both document reviews are Approved. That is the templates §26.3 outcome. It is not yet Gate P5 or Gate P6.

Gate P5 passes when the System Architect approves SUB-ARCH-TRD 1.0.4 and SYS-INT-CPM-001 1.0.4. Gate P6 passes when the Requirements Lead or the Subsystem Owner approves the SRS set at the versions in §1. Workflow §4.6 and §4.7 require those signatures. This review does not supply them. Until they exist, both checkpoints are BLOCKED, the source documents stay In Review, and baseline G4 is not established.

OI-TRD-001 stays open. Closing it adds a product scenario and changes the product baseline. This review does not open that baseline. Downstream design may use the approved requirement text only after the two signatures establish G4. A design that needs an approved SRS is not baselined before that.

The user direction that established G2 after review 1.7.0 is the precedent for the signature. A later version of this record can mark the checkpoints PASS and the documents Baselined only after that direction. It must not be written as a new document review.

# 16. Approval recorded in 1.6.0

The user directed approval after review 1.5.0. This section records that direction. It does not re-apply the checklist.

| Checkpoint | Result |
|---|---|
| Gate P5 | PASS for SUB-ARCH-TRD 1.0.4 and SYS-INT-CPM-001 1.0.4, together with the seven architectures already baselined at 1.0.3 |
| Gate P6 | PASS for the eight SRS documents and RTM-SUB-CPM-001 1.0.2 |
| Baseline G4 | Established |

Document versions are unchanged. Approval rows are Approved. Requirement statements, interaction rows, and architecture statements are unchanged. Each SRS requirement status that said In Review now says Baselined. That is the approval annotation.

OI-TRD-001 remains open. F-G4-008 through F-G4-013 remain observations. None of them is a blocking comment. Closing OI-TRD-001 still requires a product-baseline change. Downstream design may rely on this SRS set. Field-level API schemas, the SDS, and execution of the acceptance scenarios remain later gates.
