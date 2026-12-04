# Gate G1 — Product Baseline Review

**Document ID:** G1-CPM-001
**Version:** 1.5.0
**Status:** Recorded
**Owner:** Product Owner
**Author:** Product Reviewer
**Reviewers:** Product Reviewer
**Created:** 2026-12-03
**Last Updated:** 2026-12-03

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-03 | Product Reviewer | Gate P1 review of the Phase 1 product documents. |
| 1.1.0 | 2026-12-03 | Product Reviewer | Re-review after the content actions were closed in the product documents 1.0.1. Document review recorded as Approved. Checkpoint left BLOCKED on the Product Owner signature. |
| 1.2.0 | 2026-12-03 | Product Reviewer | Independent re-review. Withdrew the 1.1.0 document approval. Document review recorded as Rework Required. Gate P1 is FAIL. Baseline G1 is not established. |
| 1.3.0 | 2026-12-03 | Requirements Engineer | Author closed A-G1-007 and A-G1-008. Corrected documents are In Review. This entry does not re-run Gate P1 and does not approve the baseline. |
| 1.4.0 | 2026-12-03 | Product Reviewer | Independent re-review of the corrected set. Document review Approved. Gate P1 BLOCKED on the Product Owner signature. Baseline G1 is not established. |
| 1.5.0 | 2026-12-03 | Product Owner | The user approved the passed review. Gate P1 is PASS. Baseline G1 is established. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Product Owner | Approved | 2026-12-03 |
| Technical Reviewer | Product Reviewer | Complete | 2026-12-03 |
| Approver | Product Owner | Approved | 2026-12-03 |

Review 1.4.0 is the document review. Version 1.5.0 records the approval the user gave after that review found no blocking defect. The agent did not invent a second review or a personal name.

## Related Documents

| Document ID | Document Title | Version reviewed |
|---|---|---|
| ENG-METH-STD-001 | Product-to-Engineering Development Methodology & Documentation Standard | 1.1.0 |
| ENG-DOC-STD-001 | Engineering Document Templates & Standards | 1.1.0 |
| ENG-WF-STD-001 | Engineering Workflow & AI Agent Orchestration Standard | — |
| PRD-CPM-001 | Product Requirements Document | 1.0.2 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |
| UC-CPM-001 | Use Case Specification | 1.0.2 |
| UJ-CPM-001 | User Journey Specification | 1.0.1 |
| PAC-CPM-001 | Product Acceptance Criteria | 1.0.2 |
| PROD-SPEC-001 | Product Specification — Continuous PDF Prediction Market | 1.33 |

Review 1.2.0 judged the 1.0.1 set and failed. Review 1.4.0 judges the versions in the table above. Those are the headers now in the repository.

# 1. Decision

| Item | Result |
|---|---|
| Document review (templates §26.2 and §26.1) | **Approved** |
| Gate P1 | **PASS** |
| Baseline G1 | **Established** |
| Product Owner decision | **Approve**, given by the user on 2026-12-03 after review 1.4.0 |

A-G1-007 and A-G1-008 are confirmed closed. Review 1.2.0’s consistency failure is not present in this set. No blocking comment was open. The user then approved.

Baseline G1 is the set named in Related Documents: PRD 1.0.2, BR 1.0.2, UC 1.0.2, UJ 1.0.1, and PAC 1.0.2. Those headers stay at the reviewed versions. The approval annotation and the closure of OI-004 do not change requirement text and do not open a new document version. The five documents are **Baselined**.

# 2. What was reviewed

The product is already implemented. These documents were reverse-authored on 2026-12-03 from PROD-SPEC-001 v1.33 (`website/content/product-specification.md` in the product tree; the repository copy is `docs/product-specification.md`) and from the behavior that specification already locked. They are a Phase 1 baseline candidate.

Phase 1 required documents (methodology §3.3):

| Document | Mandatory or conditional | Present | Header |
|---|---|---|---|
| PRD | Mandatory | `engineering/01-Product/PRD.md` | 1.0.2 |
| Business Rules Specification | Mandatory | `engineering/01-Product/Business-Rules.md` | 1.0.2 |
| Product Acceptance Criteria | Mandatory | `engineering/01-Product/Acceptance-Criteria.md` | 1.0.2 |
| Use Case Specification | Conditional | Included. Several actors have distinct goals. Exit criterion 3 requires the workflows. | 1.0.2 |
| User Journey Specification | Conditional | Included. Each human role finishes across more than one screen. | 1.0.1 |

This review did not execute PAC scenarios against a running system. Gate G1 judges the product documents. Implementation evidence belongs to Gates G6 and G7.

This session reviews artifacts written in an earlier session. It signs as Product Reviewer only. Workflow §5.4: a role change inside the authoring session is not this review. Workflow §11.4: this review does not sign as Product Owner.

# 3. Closure of the 1.2.0 failure

| ID | Required correction | Result in the reviewed set |
|---|---|---|
| A-G1-007 | PRD §10 assigns one priority to PRD-NFR-011 and does not describe that decision as an open issue. | Closed. The requirement body, §10, A-004, OI-002, and PAC-NFR-011 all say Must Have and no conformance claim. §10 has no Should Have row. OI-002 remains Closed. |
| A-G1-008 | Related-document tables cite the header versions in force. | Closed. PRD, BR, UC, and PAC cite 1.0.2 for those four documents. Every table that cites UJ cites 1.0.1. PROD-SPEC-001 is cited as 1.33, which matches its header. |

# 4. Product Documents checklist

Source: Engineering Document Templates & Standards §26.2. Methodology §2.4 names this as the document review for baseline G1. §26.3 withholds approval while a blocking comment is open. None is open.

| Check | Result | Evidence |
|---|---|---|
| Product objectives are explicit | Pass | PRD §1.4 G-001 through G-007. §1.5 states behavioral metrics and refuses invented volume targets. |
| Target users are identified | Pass | PRD §2.1 and §2.2. |
| Stakeholders and user roles are identified | Pass | PRD §2.1 and §2.3. |
| Product scope is defined | Pass | PRD §3.1 in scope, §3.2 Won't Have, §4.1 capabilities, §10 priorities. §10 now matches the requirement bodies. |
| Business scenarios are documented | Pass | PRD §4.2 BP-001 through BP-005. UC-001 through UC-008. UJ-001 through UJ-005. |
| Business rules and constraints are defined | Pass | BR-001 through BR-023. INV-001 through INV-008. Decision tables BR §6. PRD §3.4 C-001 through C-007. |
| Functional requirements are identifiable | Pass | PRD-FR-001 through PRD-FR-030. Each FR block has priority, source, description, rationale, actors, preconditions, main behavior, alternative behavior, postconditions, and acceptance identifiers. |
| NFRs are measurable where applicable | Pass | Fast-path latency, grid size, quote cap, and the numeric settlement checks are measurable. PRD-NFR-004 records that this product has no monthly availability percentage. PRD-NFR-011 records that it claims no accessibility conformance level. Both are specified decisions, verified by PAC-NFR-004 and PAC-NFR-011. |
| Acceptance criteria are defined | Pass | PAC-G-001 through PAC-G-008, PAC-FR-001 through PAC-FR-030, PAC-NFR-001 through PAC-NFR-012, and PAC-FR-029 for PRD-NFR-013. PAC-NUM-001 through PAC-NUM-009. Each Must Have FR has a scenario. |
| External dependencies and integrations are identified | Pass | PRD §4.5 and §7 EXT-001 through EXT-007. |

# 5. Phase 1 exit criteria

Source: methodology §3.4. These conditions describe the engineering content. They do not by themselves close Gate P1.

| Criterion | Result | Evidence |
|---|---|---|
| 1. Product scope | Pass | PRD §3 and §10 agree. PRD-FR-001 through PRD-FR-029 and every Specified NFR are Must Have. PRD-FR-030 is Could Have. §3.2 is Won't Have. |
| 2. Stakeholders and user roles | Pass | PRD §2 |
| 3. Primary business workflows | Pass | BP-001 through BP-005, UC-001 through UC-008 |
| 4. Functional requirements | Pass | PRD §5. Thirty requirements, each in the template shape. |
| 5. Applicable non-functional requirements | Pass | PRD §6, PRD-NFR-001 through PRD-NFR-013, all Must Have and Specified. |
| 6. Business rules and constraints | Pass | BR-CPM-001 |
| 7. Measurable acceptance criteria | Pass | PAC-CPM-001 |
| 8. External dependencies and integrations | Pass | PRD §4.5, §7 |
| 9. Initial ubiquitous language | Pass | PRD §4.6 |

# 6. Quality criteria

Source: templates §26.1.

| Criterion | Result | Note |
|---|---|---|
| Completeness | Pass | PRD sections §1 through §11 match the PRD template. Business rules include the catalog, states, constraints, decision tables, dependencies, and change history. Each use case has actor, goal, preconditions, trigger, main flow, alternatives, exceptions, postconditions, rules, and acceptance identifiers. Journeys and acceptance use the universal header plus a type-specific body. No required section is an empty placeholder. |
| Correctness | Pass | Locked rules were taken from PROD-SPEC-001. Three internal conflicts in that source stay resolved in BR §7.2 (A-001 one pool, A-002 sells closed, A-003 no automatic failed resolution). PAC-NUM-001 through PAC-NUM-009 match BR-008 and BR-011, including the default 70/30 surplus shares and a quoted premium of zero when liability exceeds trading revenue. In BR-009, face is the position face. PRD-FR-009 sets that face equal to the share count, so `floor(rate × face)` on a 10-share hit is 5 at rate 0.5 and 9 at rate 0.9. The examples and PAC-NUM-004 and PAC-NUM-008 use that reading. |
| Consistency | Pass | PRD-NFR-011, §10, A-004, OI-002, and PAC-NFR-011 agree: Must Have, no conformance claim, decision closed. The same single-priority reading holds for PRD-NFR-004 and for PRD-FR-030 (Could Have). Sells, one pool, platform timeout, unclassified region, and the premium cap agree across PRD, BR, UC, and PAC. |
| Traceability | Pass | PAC §6 maps each PRD-FR and each Specified NFR to a rule where one exists, a scenario, and a use case or journey where one exists. Related-document pins inside the product set match the headers. |
| Verifiability | Pass | Scenarios state given, when, and then. Evidence rule PAC §1.3 refuses a code-review comment as a pass. |
| Clarity | Pass | Product noun is “prediction market.” Coverage and recovery rate are different terms in §4.6. §10 states one priority per row. |
| Maintainability | Pass | Commercial formulas are authored once in BR-CPM-001 and cited elsewhere. BR-008 remains the recovery-rate authority. PRD-FR-018 and PAC §5 match it. |
| Reviewability | Pass | Assumptions A-001 through A-005 and constraints C-001 through C-007 are listed. OI-001, OI-002, OI-003, and OI-005 were already closed. OI-004 was the remaining signature item. The user closed it by approving this review. |

# 7. Actions

| ID | Action | Status | Resolution |
|---|---|---|---|
| A-G1-001 | Monthly availability objective, or an explicit decision that there is none beyond PRD-FR-028. | Closed | PRD-NFR-004. No monthly percentage. PRD-FR-028 stays in force. |
| A-G1-002 | Accessibility conformance level, or an explicit decision that none is required. | Closed | Requirement body, §10, A-004, OI-002, and PAC-NFR-011. Must Have. No conformance claim. |
| A-G1-003 | Commercial KPIs. | Closed | §1.5. Not requirements. |
| A-G1-004 | GeoIP behavior when a region cannot be classified. | Closed | BR-018, PRD-FR-025, PAC-FR-025. Default is allow. Fail-closed is an operator switch and applies only to a non-empty block list. Settlement is unchanged. |
| A-G1-005 | Name the ledger that pays quoted premium when the rate is 1 and trading revenue has been consumed by winners. | Closed | BR-011 and PAC-NUM-009. The quoted premium is a cap on the no-draw surplus pot. When liability exceeds trading revenue, that pot is zero and the credit is zero. No other ledger is drawn. |
| A-G1-006 | Sign the Approver row of the five product documents. OI-004. | Closed | The user approved on 2026-12-03. Approver rows are Approved. OI-004 is Closed. Gate P1 is PASS. |
| A-G1-007 | Make PRD §10 assign one priority to PRD-NFR-011, and do not describe that decision as an open issue. | Closed | Confirmed in this review. See §3. |
| A-G1-008 | Point related-document tables at the header versions actually in force. | Closed | Confirmed in this review. See §3. |

No new action is opened. Closing A-G1-007 and A-G1-008 does not authorize an availability percentage, a conformance level, or a commercial KPI.

# 8. Findings

| ID | Finding | Review treatment |
|---|---|---|
| F-001 | PROD-SPEC-001 uses both “published layers” and “one pool, no attachment tower.” | Accepted A-001. BR-020 is the baseline. |
| F-002 | PROD-SPEC-001 §1.2.4 still narrates a sell moving the density. §1.1 and §16 forbid live sells. | Accepted A-002. BR-002 is the baseline. |
| F-003 | PROD-SPEC-001 §11 names an automatic failed resolution. §1.1 and §10.3 send an unresolved vote to the platform. | Accepted A-003. BR-015 is the baseline. An explicit failed resolution, if recorded, refunds under BR-014. |
| F-004 | PRD constraint C-002 names Solana, MagicBlock, Anchor, and Next.js. | Accepted. Methodology §3.1 allows an explicit product constraint. These names are not a subsystem architecture and do not close Gate G2. |
| F-005 | The 1.0.0 and 1.1.0 reviews were recorded by the authoring session under a second role. | Superseded for the approval decision by review 1.2.0. Review 1.4.0 did not sign as Product Owner. The user gave that approval in version 1.5.0. |
| F-006 | Review 1.1.0 marked Consistency Pass while PRD §10 still contradicted PRD-NFR-011. | Withdrawn in 1.2.0. The contradiction is absent at PRD 1.0.2. Consistency passes in this review. |
| F-007 | PRD cites ENG-DOC-STD-001 with version “—”. The standard header is 1.1.0. | Accepted. The product-set pins required by A-G1-008 match. The process-standard dash does not give any requirement a second priority and does not reopen a closed issue. Not an action. |
| F-008 | PRD-NFR-012’s acceptance line names the primary journeys. PAC-NFR-012 demonstrates the store exclusion on UJ-001. | Accepted. PAC-NFR-007 already requires UJ-001 through UJ-005 to finish. PAC-NFR-012’s distinct check is that no journey depends on an app-store install. Not an action. |

# 9. Product Owner decision

Review 1.4.0 found no blocking defect. The user then directed approval. That direction is the Product Owner decision. It is not a new document review, and it does not reopen the accepted findings F-007 and F-008.

| Choice | Effect |
|---|---|
| Approve | Selected. Gate P1 is PASS. Baseline G1 is established at PRD 1.0.2, BR 1.0.2, UC 1.0.2, UJ 1.0.1, and PAC 1.0.2. |

| Role | Name | Decision | Date |
|---|---|---|---|
| Product Owner | Product Owner | Approve | 2026-12-03 |

# 10. Change History

| Version | Date | Change |
|---|---|---|
| 1.0.0 | 2026-12-03 | Initial Gate P1 review. Document review Approved with Actions. Checkpoint BLOCKED on Product Owner signature. |
| 1.1.0 | 2026-12-03 | Content actions closed. Document review Approved. Checkpoint still BLOCKED on Product Owner signature. |
| 1.2.0 | 2026-12-03 | Independent re-review. Consistency fails on PRD §10 versus PRD-NFR-011. Document review Rework Required. Gate P1 FAIL. Baseline G1 not established. Technical approval on the five product documents withdrawn. |
| 1.3.0 | 2026-12-03 | Author closed A-G1-007 and A-G1-008. Corrected documents submitted as In Review. No new Gate P1 result. |
| 1.4.0 | 2026-12-03 | Independent re-review of the corrected set. Both actions confirmed. Document review Approved. Gate P1 BLOCKED pending Product Owner approval. Baseline G1 not established. |
| 1.5.0 | 2026-12-03 | User approved the passed review. Gate P1 PASS. Baseline G1 established at the versions in the related-document table. OI-004 and A-G1-006 closed. |
