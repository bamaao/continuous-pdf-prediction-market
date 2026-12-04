# Gate G2 — System Architecture Baseline Review

**Document ID:** G2-CPM-001
**Version:** 1.8.0
**Status:** Recorded
**Owner:** System Engineering Lead
**Author:** Architecture Reviewer
**Reviewers:** Architecture Reviewer
**Created:** 2026-12-03
**Last Updated:** 2026-12-03

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-03 | Architecture Reviewer | Checklist inspection of the Phase 2 candidate set. Checkpoints were not closed. That inspection was made in the authoring session. |
| 1.1.0 | 2026-12-03 | Architecture Reviewer | Independent review of the same 1.0.0 candidate set. Document reviews are Rework Required. Gates P2, P3, and P5 fail. Baseline G2 is not established. |
| 1.2.0 | 2026-12-03 | Requirements Engineer | Author closed A-G2-005 through A-G2-009 in the 1.0.1 documents. This entry does not re-run the three reviews and does not approve baseline G2. |
| 1.3.0 | 2026-12-03 | Architecture Reviewer | Independent review of the 1.0.1 set. A-G2-005, A-G2-006, A-G2-007, and A-G2-009 are closed. A-G2-008 is reopened. B-006 and B-007 remain. Document reviews are Rework Required. Gates P2, P3, and P5 fail. Baseline G2 is not established. |
| 1.4.0 | 2026-12-03 | System Architect | Author closed A-G2-008, A-G2-010, and F-001 in the 1.0.2 documents. This entry does not re-run the three reviews and does not approve baseline G2. |
| 1.5.0 | 2026-12-03 | Architecture Reviewer | Independent review of the 1.0.2 set. A-G2-008, A-G2-010, and F-001 are closed. B-008 remains. Document reviews are Rework Required. Gates P2, P3, and P5 fail. Baseline G2 is not established. |
| 1.6.0 | 2026-12-03 | System Architect | Author closed A-G2-011 in the 1.0.3 documents. This entry does not re-run the three reviews and does not approve baseline G2. |
| 1.7.0 | 2026-12-03 | Architecture Reviewer | Independent review of the 1.0.3 set. A-G2-011 is closed. No blocking comment is open. The three document reviews are Approved. Gates P2, P3, and P5 are BLOCKED on the named role signatures. Baseline G2 is not established. |
| 1.8.0 | 2026-12-03 | System Engineering Lead | The user approved the passed review. Gates P2, P3, and P5 are PASS. Baseline G2 is established. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | System Engineering Lead | Approved | 2026-12-03 |
| Technical Reviewer | Architecture Reviewer | Complete | 2026-12-03 |
| Approver | System Engineering Lead | Approved | 2026-12-03 |

Review 1.7.0 is the document review of the 1.0.3 set. Version 1.8.0 records the approval the user gave after that review found no blocking defect. It is not a new document review. The agent did not invent a second review or a personal name. Version 1.6.0 remains the author's correction record.

## Related Documents

| Document ID | Document Title | Version reviewed |
|---|---|---|
| ENG-METH-STD-001 | Product-to-Engineering Development Methodology & Documentation Standard | 1.1.0 |
| ENG-DOC-STD-001 | Engineering Document Templates & Standards | 1.1.0 |
| ENG-WF-STD-001 | Engineering Workflow & AI Agent Orchestration Standard | — |
| G1-CPM-001 | Gate G1 — Product Baseline Review | 1.5.0 |
| PRD-CPM-001 | Product Requirements Document | 1.0.2 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |
| SYS-REQ-CPM-001 | System Requirements Specification | 1.0.3 |
| SYS-CTX-CPM-001 | System Context Specification | 1.0.3 |
| SYS-ARCH-CPM-001 | System Architecture Specification | 1.0.3 |
| SYS-DEC-CPM-001 | System Decomposition Specification | 1.0.3 |
| SYS-INT-CPM-001 | System Interaction Specification | 1.0.3 |
| TECH-ARCH-CPM-001 | Technology Architecture Specification | 1.0.3 |
| ADR-CPM-001 | Architecture Decision Records | 1.0.3 |
| SUB-ARCH-ACC | Participant Access Architecture | 1.0.3 |
| SUB-ARCH-CAT | Market Catalog Architecture | 1.0.3 |
| SUB-ARCH-TRD | Trading Architecture | 1.0.3 |
| SUB-ARCH-RSK | Risk Capital Architecture | 1.0.3 |
| SUB-ARCH-CUS | Custody Architecture | 1.0.3 |
| SUB-ARCH-RES | Resolution Architecture | 1.0.3 |
| SUB-ARCH-READ | Market Read Model Architecture | 1.0.3 |
| SUB-ARCH-NTF | Notification Architecture | 1.0.3 |

The 1.0.3 documents are Baselined. Approver rows are Approved. The approval annotation does not change requirement or decision text and does not open a new document version. ADR-001 through ADR-008 move from Proposed to Accepted. SYS-ARCH §10 records that acceptance.

# 1. Decision

| Item | Result |
|---|---|
| System Requirements review (templates §26.2 and §26.1) | **Approved** |
| System Architecture review (templates §26.2 and §26.1) | **Approved** |
| Subsystem Architecture review (templates §26.2 and §26.1) | **Approved** |
| Gate P2 System Requirements Approval | **PASS** |
| Gate P3 System Architecture Approval | **PASS** |
| Gate P5 Subsystem Architecture Approval | **PASS** |
| Baseline G2 | **Established** |

Review 1.7.0 found no blocking defect. The user then directed approval. That direction closes Gates P2, P3, and P5. It is not a new document review.

Baseline G2 is the set named in Related Documents. Those headers stay at 1.0.3. The fifteen Phase 2 documents are **Baselined**.

# 2. What was reviewed

Baseline G1 is established: PRD 1.0.2, BR 1.0.2, UC 1.0.2, UJ 1.0.1, and PAC 1.0.2. This review judged the 1.0.3 headers named above. It did not execute PAC scenarios. Implementation evidence belongs to Gates G6 and G7. The notify crate was read only to test whether the heartbeat record in the documents matches the record the build already stores.

Review 1.7.0 judged the correction recorded in version 1.6.0 and signed as Architecture Reviewer only. Workflow §5.4: a role change inside the authoring session is not that review. That review did not sign as System Engineering Lead, Chief Architect, or System Architect. Version 1.8.0 records the approval the user gave afterward.

Phase 2 required documents (methodology §4.7) are present, and the eight subsystem architectures Gate P5 delivers are present. Network and deployment specifications are Phase 3 and were not required.

Related-document tables in the 1.0.3 set cite Phase 2 documents at 1.0.3 and the G1 product documents at the baselined versions. User Journey remains 1.0.1, which is the G1 header. Technology versions named in TECH-ARCH-CPM-001 still match the manifests inspected for this review: Anchor 0.32.1, ephemeral-rollups-sdk 0.17.3, session-keys 3.1.1, Axum 0.8, sqlx 0.8 with `runtime-tokio`, `postgres`, `json`, and `tls-rustls-ring`, solana-client and solana-sdk 2.2, Next.js 15.5, React 19.1, TypeScript 5.9, Tailwind CSS 3.4, and `@solana/web3.js` 1.98. No Cargo manifest names NATS, Redis, yellowstone-grpc, or OpenTelemetry. That part of ADR-006 stands.

# 3. Closure of the 1.5.0 comment

| ID | Required correction | Result in the 1.0.3 set |
|---|---|---|
| A-G2-011 | State the heartbeat as slot, time, last action, market, and ok in SYS-REQ §4.3, in SYS-ARCH §5.5 CMP-NTF, and in SYS-CTX §3.1. Keep `{ts, kind, market}` for the inbox only. | Closed. SYS-REQ §4.3 has two rows. CMP-NTF's output column names both records. SYS-CTX §3.1 names both records. IX-024, SYS-ARCH §4.6, R-ARCH-002, and SUB-ARCH-NTF §3.2 and §5.1 already used the five-field heartbeat. They still do. |

The three statements that review 1.5.0 charged as B-008 now read:

| Location | Statement in the 1.0.3 set |
|---|---|
| SYS-REQ §4.3 | Heartbeat is "slot, time, last action, market, and ok". Inbox is `{ts, kind, market}`. |
| SYS-ARCH §5.5 CMP-NTF | Output is "Heartbeat: slot, time, last action, market, and ok. Inbox: `{ts, kind, market}`". |
| SYS-CTX §3.1 | "Heartbeat record of slot, time, last action, market, and ok. Inbox records of `{ts, kind, market}`." |

`crates/notify` stores the two records separately. `Heartbeat` is `slot`, `ts`, `last`, `market`, and `ok`. `Event` is `ts`, `kind`, and `market`. The words "time" and "last action" name `ts` and `last`. The module comment now names both records. SYS-DEC §5 still says "Append `{ts, kind, market}`. Record the keeper heartbeat." That sentence does not give the heartbeat the inbox shape.

# 4. Blocking comments

None. §26.3 withholds approval while a blocking comment is open. B-008 is closed. No new blocking comment was found.

# 5. System Requirements checklist

Source: templates §26.2. One failed item fails the review.

| Check | Result | Evidence |
|---|---|---|
| In-scope product requirements are addressed | Pass | SYS-FR-001 through SYS-FR-030 and SYS-NFR-001 through SYS-NFR-013. Each PRD-FR and each PRD-NFR is the Source of one system requirement. PRD §3.2 Won't Have items have none. SYS-NFR-004 keeps the full PRD-NFR-004 prohibition. |
| System boundary is defined | Pass | SYS-REQ §2 and SYS-CTX §3. SYS-CTX §3.1 names the heartbeat record and the inbox record separately. |
| External actors and systems are identified | Pass | ACT-001 through ACT-007. EXT-001 through EXT-005. |
| System functional requirements are defined | Pass | Thirty requirements in the template shape, including allocation lines. SYS-FR-030's allocation matches §9. |
| System interfaces are identified | Pass | SYS-IF-001 through SYS-IF-007 are named. SYS-REQ §4.3 identifies the heartbeat and the inbox as two records. |
| System NFRs are measurable where applicable | Pass | 10 ms fill budget, grid sizes 256, 512, 1024, below 32, and the 64-quote cap are measurable. SYS-NFR-004 and SYS-NFR-011 are measurable by inspection because the product decision is the absence of a number. SYS-NFR-013 is failed by a silent healthy status while the heartbeat is absent. |
| Requirements are traceable to the PRD | Pass | §9 maps each SYS-FR and SYS-NFR to one product id. Priorities are Must or Could, one each. |
| Unresolved requirements are documented | Pass | §10 says no system requirement is unresolved. |

# 6. System Architecture checklist

| Check | Result | Evidence |
|---|---|---|
| System boundary is defined | Pass | SYS-ARCH §3.3 points at SYS-CTX. The contexts inside the boundary are listed. |
| Requirements coverage is demonstrated | Pass | §2.2 and §12. Owners are the §9 matrix. SYS-FR-030 is owned by Market Catalog, with SUB-READ supporting display through IX-015. |
| Architecture drivers are documented | Pass | §2.1 through §2.5. |
| Architectural style is justified | Pass | §3.1. Hybrid on-chain ledger and modular off-chain services. ADR-001 and ADR-002. A broker mesh and an off-chain matching engine are rejected with reasons. |
| Logical architecture is complete | Pass | §4, eight bounded contexts, and the component table in §5.5. |
| Subsystem boundaries are explicit | Pass | Eight contexts. Screens, tables, and crates are declared not to be boundaries. |
| Data ownership is defined | Pass | §6.1. Evidence bytes stay with Resolution. The fill journal stays with the read model. The receipt stays with Trading. The heartbeat file stays with Notification. |
| Dependencies are documented | Pass | The dependency matrix and the context map both contain the NTF-to-READ edge as IX-024. |
| Interfaces are identified | Pass | IX-024 and CMP-NTF name the same five-field heartbeat. The inbox payload stays `{ts, kind, market}`. |
| Security boundaries are defined | Pass | §8, including the HTTP review allowlist as R-ARCH-001, a property of the build. |
| Scalability is addressed | Pass | §9. Many markets, isolated pools, query scale separate from the ledger. |
| Reliability is addressed | Pass | §9 and SYS-FR-028. No service-wide recovery-time number was added. |
| Deployment feasibility is addressed | Pass | §13.1 maps each context to a binary or program that exists and is labeled as not the Phase 3 baseline. |
| Operational complexity is addressed | Pass | §9. The operated set is the fast path, the settlement chain, PostgreSQL, and one notification file. |
| Architecture decisions are recorded | Pass | ADR-001 through ADR-008, each with context, decision, alternatives, rationale, consequences, and related requirements. Review 1.7.0 saw status Proposed, which matched In Review. Version 1.8.0 accepts them. |
| Bounded contexts are identified, one logical subsystem each | Pass | §4.5. Eight rows, eight subsystems. |
| A context map names the relationship and translation rule | Pass | §4.6 names each collaboration it draws, including IX-024's direction and the five-field rule. CMP-NTF uses that same rule. |

# 7. Subsystem Architecture checklist

The checklist is applied to the set. A fail on any one subsystem fails the item.

| Check | Result | Evidence |
|---|---|---|
| Major system capabilities are allocated | Pass | SYS-DEC §3. Identity and custody remain split as SYS-FR-001 and SYS-FR-002. |
| Subsystem boundaries are explicit | Pass | Each subsystem §2.3. The keeper and the gateway are not contexts. |
| Responsibilities have no unresolved ownership conflicts | Pass | Comment admission: SUB-CAT owns SYS-FR-026 and SUB-READ supports it through IX-022. Locale and cover: SUB-CAT owns SYS-FR-030 and SUB-READ supports display through IX-015. |
| Internal architecture is documented | Pass | Component inventories in each subsystem §4. |
| Data ownership is defined | Pass | Each subsystem §6. SUB-ARCH-NTF keeps Heartbeat and InboxEvent as separate aggregates. |
| Dependencies are documented | Pass | SYS-DEC §6 names both directions of the heartbeat edge and cites IX-024. |
| Cross-subsystem interactions are defined | Pass | IX-024's contract is complete in SYS-INT and is cited by SUB-ARCH-NTF and SUB-ARCH-READ. SYS-REQ §4.3, SYS-ARCH CMP-NTF, and SYS-CTX §3.1 use that same heartbeat record. |
| Interface ownership is established | Pass | `/v1/notify` is a port of Notification. `/v1/review` is Catalog. Evidence upload is Resolution. IX-024 is an internal file read owned by the notification model. |
| Applicable system requirements are allocated | Pass | SUB-ARCH-READ §1.3 and §12 match the supporting column of SYS-REQ §9 for SUB-READ. SUB-ARCH-NTF supports SYS-FR-029 and SYS-NFR-013 and owns no primary SYS-FR. |
| Security requirements are addressed | Pass | Each subsystem §8. Session limits, the review allowlist, and the read-only operations view stay separate controls. IX-024 grants no spend authority. |
| A test strategy is defined | Pass | Each subsystem §9.1 names later PAC evidence. This gate does not run those tests. |
| The subsystem is exactly one bounded context | Pass | One context id in each document. |
| The ubiquitous language is defined and owned here | Pass | Each §5.1. Product terms point at PRD §4.6. Coverage and recovery rate stay different. Query credential and trading session stay different. Heartbeat and inbox event stay different inside SUB-ARCH-NTF. |
| Aggregates and their consistency boundaries are defined | Pass | Each §5.3. The heartbeat aggregate is one current record. The inbox aggregate is one append. |

# 8. Phase 2 exit criteria

Source: methodology §4.8. These conditions describe the engineering content. They do not by themselves close Gates P2, P3, or P5.

| Criterion | Result | Evidence |
|---|---|---|
| 1. Complete system boundary | Pass | SYS-CTX. The element list names both notification records. |
| 2. Identifiable system requirements | Pass | SYS-REQ §3 and §5. |
| 3. Defined architectural style | Pass | SYS-ARCH §3.1 |
| 4. Logical system architecture | Pass | SYS-ARCH §4 and §5 |
| 5. Defined set of subsystems | Pass | Eight subsystems |
| 6. Clear subsystem responsibilities | Pass | SYS-DEC §5 |
| 7. Allocated system requirements | Pass | SYS-REQ §9, the requirement bodies, SYS-DEC §7, and SUB-ARCH-READ §12 agree on SYS-FR-030. |
| 8. Inter-subsystem dependencies | Pass | The heartbeat edge is in the matrix and on the context map. |
| 9. Preliminary interface contracts | Pass | IX-024, SYS-REQ §4.3, CMP-NTF, and SYS-CTX §3.1 state one heartbeat contract. Field-level JSON schemas remain reserved for Phase 5. |
| 10. Architectural decisions | Pass | ADR-001 through ADR-008 |
| 11. Approved bounded contexts, one per logical subsystem | Pass | Eight contexts, one subsystem each. Gate P5 is PASS. |
| 12. Context map | Pass | SYS-ARCH §4.6 includes the heartbeat collaboration, its direction, and its translation. |

# 9. Quality criteria

Source: templates §26.1.

| Criterion | Result | Note |
|---|---|---|
| Completeness | Pass | Required headings are present. IX-024 has the §4.6 contract fields. |
| Correctness | Pass | IX-007 remains a debit. The inspected build versions match TECH-ARCH. The `Heartbeat` struct matches IX-024, SYS-REQ §4.3, CMP-NTF, and SYS-CTX §3.1. |
| Consistency | Pass | The heartbeat record has one shape across the statements that review 1.5.0 compared. |
| Traceability | Pass | Related-document tables cite G1 at the baselined versions and Phase 2 documents at 1.0.3. SYS-FR-026's product source is PRD-FR-026. SYS-FR-030's product source is PRD-FR-030. |
| Verifiability | Pass | Each system requirement names a PAC scenario or an inspection. A review comment is not a test pass. |
| Clarity | Pass | `{ts, kind, market}` is the inbox record. The heartbeat is slot, time, last action, market, and ok. |
| Maintainability | Pass | ADR-004 keeps one statement of each commercial rule. |
| Reviewability | Pass | R-ARCH-001 through R-ARCH-004 are listed. Open product issues were not reopened. This review has no open blocking comment. |

# 10. What still holds

These statements were checked and are not part of a rework. Closing A-G2-011 did not add an availability percentage, a conformance level, a message broker, a restated recovery-rate formula, or a second pricing engine. It did not merge the heartbeat into the inbox record.

- Sells stay closed. One pool. A missed vote waits. Unclassified region defaults to allow. Fail-closed is the operator switch and applies only when the block list is non-empty.
- The quoted premium is a cap on the no-draw surplus pot. It is not a new ledger.
- Evidence bytes are owned by Resolution even when the Market API stores them. The receipt is owned by Trading. The journal is owned by the read model. The heartbeat file is owned by Notification.
- Query credential and trading session stay apart. ADR-003.
- Redis, NATS JetStream, yellowstone-grpc, and an OpenTelemetry stack are not selected. ADR-006 and TECH-ARCH-CPM-001.
- IX-020 reads `close_ts` and `risk_lock_ts` from the trading market account inside the risk instruction. Risk does not store a second close time.
- IX-023 reads market id, outcome domain, and report window from the trading market account. Density is not copied. SYS-INT §5.3 declares Trading.
- IX-022 returns only whether the projection contains the market id. IX-021 stores the comment. IX-002 does not.
- IX-007 debits the payer for the cost and the fee.
- IX-016 appends `{ts, kind, market}` and does not write the heartbeat. IX-024 reads the heartbeat and writes nothing.

# 11. Observations

These observations do not by themselves fail a checklist item.

| ID | Observation |
|---|---|
| F-002 | Closed in the crate. The module comment in `crates/notify` names the heartbeat fields and the inbox shape separately. The struct fields were not renamed. That comment is not a Phase 2 document and was not a condition of this gate. |
| F-003 | IX-024's words "time" and "last action" are the crate fields `ts` and `last`. The five concepts match. A rename of either side is not required. |
| F-004 | TECH-ARCH §4 says the file log matches `crates/notify` and the inbox payload `{ts, kind, market}`. It does not restate the five heartbeat fields in that rationale cell. R-ARCH-002, CMP-NTF, and SYS-REQ §4.3 do. The cell does not give the heartbeat the inbox shape. Restating the heartbeat fields there is not a condition of this review. |

# 12. Actions

| ID | Action | Status | Owner |
|---|---|---|---|
| A-G2-001 | An independent reviewer issues the §26.3 outcomes. | Closed | Architecture Reviewer. This review is the outcome for the 1.0.3 set. |
| A-G2-002 | The System Engineering Lead approves SYS-REQ-CPM-001. That approval is Gate P2. | Closed | The user approved on 2026-12-03. |
| A-G2-003 | The Chief Architect or the System Architect approves SYS-ARCH-CPM-001 and ADR-CPM-001. That approval is Gate P3. | Closed | The user approved on 2026-12-03. ADR-001 through ADR-008 are Accepted. |
| A-G2-004 | The System Architect approves the eight subsystem architectures and the allocation in SYS-DEC-CPM-001. That approval is Gate P5. | Closed | The user approved on 2026-12-03. |
| A-G2-005 | Close B-001. | Closed | Confirmed in review 1.3.0. IX-020, IX-022, and IX-023. |
| A-G2-006 | Close B-002. | Closed | Confirmed in review 1.3.0. IX-021 and SYS-FR-026. |
| A-G2-007 | Close B-003. | Closed | Confirmed in review 1.3.0. IX-007. |
| A-G2-008 | Close B-004 and B-007. | Closed | Confirmed in review 1.5.0. SYS-FR-030. |
| A-G2-009 | Close B-005. | Closed | Confirmed in review 1.3.0. |
| A-G2-010 | Close B-006. | Closed | Confirmed in review 1.5.0. IX-024 and SYS-ARCH §4.6. |
| A-G2-011 | Close B-008. | Closed | Confirmed in this review. |

R-ARCH-001 and R-ARCH-002 remain inputs to Phase 3. They are not new product requirements. F-003 and F-004 may be corrected in a later pass. They are not conditions of approval.

# 13. Approval decision

Review 1.7.0 found no blocking defect. The user then directed approval. That direction is the decision for the System Engineering Lead, the Chief Architect, and the System Architect. It is not a new document review, and it does not reopen F-003 or F-004.

| Choice | Effect |
|---|---|
| Approve | Selected. Gates P2, P3, and P5 are PASS. Baseline G2 is established at the 1.0.3 set named in Related Documents. |

| Role | Name | Decision | Date |
|---|---|---|---|
| System Engineering Lead | System Engineering Lead | Approve | 2026-12-03 |
| Chief Architect | Chief Architect | Approve | 2026-12-03 |
| System Architect | System Architect | Approve | 2026-12-03 |

# 14. Change History

| Version | Date | Change |
|---|---|---|
| 1.0.0 | 2026-12-03 | Authoring-session inspection. Checklist marked Pass. Formal §26.3 outcome not issued. Checkpoints BLOCKED on signature only. |
| 1.1.0 | 2026-12-03 | Independent review. B-001 through B-005. All three document reviews Rework Required. Gates P2, P3, and P5 FAIL. Baseline G2 not established. |
| 1.2.0 | 2026-12-03 | Author closed A-G2-005 through A-G2-009 in the 1.0.1 set. No new §26.3 outcome. Baseline G2 not established. |
| 1.3.0 | 2026-12-03 | Independent review of the 1.0.1 set. Four of the five corrections confirmed. A-G2-008 reopened. B-006 and B-007. All three document reviews Rework Required. Gates P2, P3, and P5 FAIL. Baseline G2 not established. |
| 1.4.0 | 2026-12-03 | Author closed A-G2-008, A-G2-010, and F-001 in the 1.0.2 set. No new §26.3 outcome. Baseline G2 not established. |
| 1.5.0 | 2026-12-03 | Independent review of the 1.0.2 set. A-G2-008, A-G2-010, and F-001 closed. B-008. All three document reviews Rework Required. Gates P2, P3, and P5 FAIL. Baseline G2 not established. |
| 1.6.0 | 2026-12-03 | Author closed A-G2-011 in the 1.0.3 set. No new §26.3 outcome. Baseline G2 not established. |
| 1.7.0 | 2026-12-03 | Independent review of the 1.0.3 set. A-G2-011 closed. No blocking comment. Three document reviews Approved. Gates P2, P3, and P5 BLOCKED on the named signatures. Baseline G2 not established. |
| 1.8.0 | 2026-12-03 | User approved the passed review. Gates P2, P3, and P5 PASS. Baseline G2 established at the 1.0.3 set. ADR-001 through ADR-008 Accepted. |
