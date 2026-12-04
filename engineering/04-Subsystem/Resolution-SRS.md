# Resolution Software Requirements Specification

**Document ID:** SUB-SRS-RES
**Version:** 1.0.2
**Status:** Baselined
**Owner:** Requirements Lead
**Author:** Requirements Engineer
**Reviewers:** Requirements Reviewer
**Created:** 2026-12-03
**Last Updated:** 2026-12-04

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-03 | Requirements Engineer | Initial SRS for the Resolution bounded context. The recovery-rate formula is cited as BR-008 and is not copied. |
| 1.0.1 | 2026-12-03 | Requirements Engineer | Closed the Resolution part of B-G4-001. This context does not accept a keeper checkpoint. |
| 1.0.2 | 2026-12-03 | Requirements Engineer | The keeper checkpoint this context refuses is IX-025 on Trading. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Requirements Lead | Approved | 2026-12-04 |
| Technical Reviewer | Requirements Reviewer | Complete | 2026-12-04 |
| Approver | Requirements Lead | Approved | 2026-12-04 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| SUB-ARCH-RES | Resolution Architecture Specification | 1.0.3 |
| SYS-REQ-CPM-001 | System Requirements Specification | 1.0.3 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |
| PAC-CPM-001 | Product Acceptance Criteria | 1.0.2 |
| G2-CPM-001 | Gate G2 — System Architecture Baseline Review | 1.8.0 |

The glossary is SUB-ARCH-RES §5.1. Bond slash and void conditions stay in BR-015 and BR-014.

---

# 1. Introduction

## 1.1 Purpose

Specify the software behavior of Resolution: who may write the realized outcome, how a dispute waits, and when one recovery rate is published.

## 1.2 Scope

In scope: submission, challenge, vote, waiting, platform timeout, publication of one rate, void, and explicit failure.

Out of scope: moving USDC, including bonds, payouts, and refunds. Custody performs those movements when this context publishes the decision. Density and the trading close are Trading's. This SRS does not define an account layout.

## 1.3 Definitions

Authoritative glossary: SUB-ARCH-RES §5.1.

| Term | Authoritative definition |
|---|---|
| Resolution case | SUB-ARCH-RES §5.1 |
| Waiting | SUB-ARCH-RES §5.1 |
| Explicit failure | SUB-ARCH-RES §5.1 |
| Void | SUB-ARCH-RES §5.1 |
| Platform timeout | SUB-ARCH-RES §5.1 |

Report window, realized outcome, hit, recovery rate, and cost paid keep the product definitions. This SRS does not redefine them.

## 1.4 References

SYS-FR-016, SYS-FR-017, SYS-FR-018, SYS-FR-019, SYS-FR-020. Supporting SYS-FR-013 by using realized liability. SYS-NFR-002, SYS-NFR-005 for platform timeout, SYS-NFR-009. BR-007, BR-008, BR-009, BR-013, BR-014, BR-015.

# 2. Software Overview

## 2.1 Product Perspective

Resolution is the only writer of the realized outcome and of the recovery rate. An oracle is not a writer. A missed vote is waiting, not an explicit failure.

## 2.2 Software Functions

Accept a committee submission inside the report window. Accept challenge and vote. Wait when neither threshold is met. Let only the platform finish after the deadline. Publish one rate before any winner claim, or void or explicitly fail without that rate.

## 2.3 User Classes

A committee member. A challenger and a voter as the product's dispute allows. The protocol platform, for timeout only.

## 2.4 Operating Environment

These actions are settlement-chain actions. They are not required to meet the 10 millisecond fill budget. The report window and the outcome domain are read from the trading market. Density is not an input.

## 2.5 Constraints

No monthly availability percentage (SYS-NFR-004). No accessibility conformance level (SYS-NFR-011). BR-008, BR-014, and BR-015 are cited and not copied (SYS-NFR-008). Comments and country headers do not change the case.

## 2.6 Assumptions

Trading has closed and has supplied the market id, the outcome domain, and the report window. Custody will lock, slash, release, pay, or refund only after this context publishes the decision.

# 3. Functional Requirements

## 3.1 Functional Requirement Inventory

| ID | Name | Source | Priority |
|---|---|---|---|
| RES-SRS-FR-001 | Committee submission | SYS-FR-016 | Must |
| RES-SRS-FR-002 | Challenge, vote, and wait | SYS-FR-017 | Must |
| RES-SRS-FR-003 | Platform timeout | SYS-FR-017, SYS-NFR-005 | Must |
| RES-SRS-FR-004 | One rate before payout | SYS-FR-018 | Must |
| RES-SRS-FR-005 | Same rate for every winner | SYS-FR-019 | Must |
| RES-SRS-FR-006 | Void and explicit failure | SYS-FR-020 | Must |
| RES-SRS-FR-007 | Realized liability | SYS-FR-013 | Must |
| RES-SRS-FR-008 | External facts do not write the case | SYS-NFR-009 | Must |

## 3.2 Detailed Functional Requirements

### RES-SRS-FR-001: Committee submission

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-016
**Related Business Rule:** BR-013
**Verification Method:** Test

**Requirement Statement:**

Inside the report window, Resolution MUST let a committee member submit the realized outcome with evidence. It MUST NOT accept an oracle update as that outcome.

**Description:**

The outcome is submitted and may still be challenged. Evidence is part of the submission. This requirement does not choose where the bytes are stored. SUB-ARCH-RES owns that boundary.

**Preconditions:**

Trading is closed. The report window is open. The signer is a committee member.

**Input:**

The realized outcome and an evidence reference, signed by the member.

**Processing Requirements:**

1. Record the outcome and the evidence reference.
2. Reject a submission outside the window.
3. Reject a signer who is not a committee member.
4. Reject an oracle update.

**Output:**

A submitted outcome, or no change.

**Postconditions:**

The case may still be challenged under RES-SRS-FR-002.

**Failure Conditions:**

A submission outside the window, or from a non-member, fails and does not write the outcome.

**Acceptance Criteria:**

- [ ] AC-RES-001: A committee member can submit inside the window with evidence. PAC-FR-016.
- [ ] AC-RES-002: An oracle update does not become the outcome. PAC-FR-016.

**Related Interfaces:**

RES-SRS-IF-001.

**Related Components:**

SUB-ARCH-RES §4.

### RES-SRS-FR-002: Challenge, vote, and wait

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-017
**Related Business Rule:** BR-015
**Verification Method:** Test

**Requirement Statement:**

Resolution MUST support challenge and vote on a submitted outcome. If the vote reaches neither side's threshold, the case MUST wait for the platform. Resolution MUST NOT automatically mark that case an explicit failure.

**Description:**

Waiting is not explicit failure. The thresholds are the ones BR-015 already states. This SRS does not copy them.

**Preconditions:**

An outcome was submitted.

**Input:**

A challenge or a vote from an allowed signer.

**Processing Requirements:**

1. Record the challenge or the vote.
2. If neither threshold is met, mark the case waiting.
3. Do not mark waiting as explicit failure.

**Output:**

An updated case: still disputed, agreed, or waiting.

**Postconditions:**

The case is not silently failed.

**Failure Conditions:**

A vote that misses both thresholds and is then treated as explicit failure is the defect.

**Acceptance Criteria:**

- [ ] AC-RES-003: A missed threshold waits and is not an explicit failure. PAC-FR-017.

**Related Interfaces:**

RES-SRS-IF-002.

**Related Components:**

SUB-ARCH-RES §4.

### RES-SRS-FR-003: Platform timeout

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-017, SYS-NFR-005
**Related Business Rule:** BR-015
**Verification Method:** Test

**Requirement Statement:**

After the report deadline with no agreed result, only the platform MUST write the outcome, which slashes the bond, or void, which does not slash the bond. A committee key MUST NOT execute that timeout.

**Description:**

Slash and release of the bond are Custody movements requested by this decision. The slash rule's remaining detail is BR-015 and is not copied. Platform void for a missed report does not slash, which SUB-ARCH-RES §5.1 already names as BR-015.

**Preconditions:**

The report deadline has passed without an agreed result.

**Input:**

A platform signature choosing outcome or void.

**Processing Requirements:**

1. Accept the choice only from the platform.
2. An outcome written here is a platform-written outcome and requests the bond slash.
3. A void requests no slash.
4. Reject a committee signer.

**Output:**

A platform-written outcome, or a void.

**Postconditions:**

The case is not left as a silent failure.

**Failure Conditions:**

A non-platform signer cannot execute platform timeout.

**Acceptance Criteria:**

- [ ] AC-RES-004: Only the platform can finish after the deadline. PAC-FR-017.
- [ ] AC-RES-005: Platform void does not request a slash. Platform outcome does. PAC-FR-017.

**Related Interfaces:**

RES-SRS-IF-003.

**Related Components:**

SUB-ARCH-RES §4.

### RES-SRS-FR-004: One rate before payout

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-018
**Related Business Rule:** BR-007, BR-008
**Verification Method:** Test

**Requirement Statement:**

When the outcome is final and is not void or explicit failure, Resolution MUST write liability, payable capital, and one recovery rate before any winner claim. The rate MUST be the rate defined by BR-008. Resolution MUST NOT pay a winner. A claim before the rate exists MUST be refused by the payout context, and this context MUST NOT publish a second rate to satisfy that claim.

**Description:**

This context writes the rate. Custody pays against it. The formula stays in BR-008. Numeric checks that cite BR-008 stay in PAC-NUM.

**Preconditions:**

A final non-void outcome that is not an explicit failure.

**Input:**

The final outcome and the settlement facts BR-008 requires. This SRS does not list a second formula.

**Processing Requirements:**

1. Compute the one rate by BR-008.
2. Store liability, payable capital, and that rate once.
3. Do not accept a winner claim in this context.

**Output:**

One published rate for the market.

**Postconditions:**

Claims may start. The rate is stored once.

**Failure Conditions:**

Publishing two rates, or publishing a rate for a void or an explicit failure, is a defect.

**Acceptance Criteria:**

- [ ] AC-RES-006: One rate exists before claims, and it is the BR-008 rate. PAC-FR-018.

**Related Interfaces:**

RES-SRS-IF-004.

**Related Components:**

SUB-ARCH-RES §4.

### RES-SRS-FR-005: Same rate for every winner

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-019
**Related Business Rule:** BR-009
**Verification Method:** Test

**Requirement Statement:**

Resolution MUST publish a single recovery rate for every hitting share. It MUST NOT write a per-ticket rate or an arrival-order rate.

**Description:**

Custody applies the published rate and does not recompute a different one. This requirement forbids a second rate at the source.

**Preconditions:**

RES-SRS-FR-004 has written the rate.

**Input:**

A request to pay a subset of winners at a different rate.

**Processing Requirements:**

1. Refuse to write a second rate.
2. Leave the published rate unchanged.

**Output:**

The same rate for every winner.

**Postconditions:**

Both of two claims have one rate available.

**Failure Conditions:**

A second rate for a subset of winners is the defect.

**Acceptance Criteria:**

- [ ] AC-RES-007: Two winners have one published rate. PAC-FR-019.

**Related Interfaces:**

RES-SRS-IF-004.

**Related Components:**

SUB-ARCH-RES §5.1.

### RES-SRS-FR-006: Void and explicit failure

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-020
**Related Business Rule:** BR-014
**Verification Method:** Test

**Requirement Statement:**

If the market is void, or if resolution has explicitly failed, Resolution MUST record that decision and MUST NOT publish a recovery rate. A vote that merely missed both thresholds MUST NOT be recorded as explicit failure.

**Description:**

Custody refunds cost paid on this path. This context decides void or explicit failure. The conditions under which a market may be voided are BR-014 and are not copied.

**Preconditions:**

A void decision or an explicit failed resolution, as BR-014 allows.

**Input:**

The void or explicit-failure decision from an authorized signer.

**Processing Requirements:**

1. Record void or explicit failure.
2. Do not publish a recovery rate.
3. Do not treat waiting as explicit failure.

**Output:**

A refund decision, with no rate.

**Postconditions:**

No winner payout uses a recovery rate from this case.

**Failure Conditions:**

Publishing a rate on a void or an explicit failure is the defect.

**Acceptance Criteria:**

- [ ] AC-RES-008: Void and explicit failure publish no rate. Waiting is neither. PAC-FR-020.

**Related Interfaces:**

RES-SRS-IF-003.

**Related Components:**

SUB-ARCH-RES §4.

### RES-SRS-FR-007: Realized liability

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-FR-013
**Related Business Rule:** BR-004, BR-008
**Verification Method:** Test

**Requirement Statement:**

When Resolution writes liability for the rate, it MUST use realized liability of the final outcome. It MUST NOT use theoretical maximum liability as that input.

**Description:**

Supporting duty. Trading already accepted the payable buy. Settlement uses the realized outcome.

**Preconditions:**

A final non-void outcome.

**Input:**

The realized outcome and the positions that hit it.

**Processing Requirements:**

1. Take liability from the realized outcome.
2. Pass that liability to the BR-008 computation.

**Output:**

Liability of the realized outcome.

**Postconditions:**

The published rate is not a function of theoretical maximum liability.

**Failure Conditions:**

Substituting theoretical maximum liability for realized liability is a defect.

**Acceptance Criteria:**

- [ ] AC-RES-009: The published settlement uses realized liability. PAC-FR-013 and PAC-FR-018.

**Related Interfaces:**

RES-SRS-IF-004.

**Related Components:**

SUB-ARCH-RES §4.

### RES-SRS-FR-008: External facts do not write the case

**Type:** Functional
**Priority:** Must
**Status:** Baselined
**Source System Requirement:** SYS-NFR-009
**Related Business Rule:** BR-013
**Verification Method:** Test

**Requirement Statement:**

A country header and an off-chain comment MUST NOT write the realized outcome or the recovery rate.

**Description:**

This context is the only writer, and those inputs are not writers.

**Preconditions:**

A region hide or a comment exists.

**Input:**

Neither is an input to the case.

**Processing Requirements:**

1. Ignore country and comment when writing the outcome or the rate.

**Output:**

An unchanged case.

**Postconditions:**

The outcome is unchanged by those facts.

**Failure Conditions:**

A comment or header that changes the rate is a defect.

**Acceptance Criteria:**

- [ ] AC-RES-010: Comments and country headers do not change the case. PAC-NFR-009.

**Related Interfaces:**

None. Those interfaces belong to Market Catalog.

**Related Components:**

SUB-ARCH-RES §5.3.

## 3.3 Business Workflows

BP-004. The states the system must distinguish are the ones in SYS-REQ-CPM-001 §3.4 for the resolution case: none, submitted, challenged, voted, waiting for platform, final outcome, void, explicit failure. Waiting is not explicit failure.

## 3.4 State Management

The software must not collapse waiting into explicit failure, and must not treat an application as a resolution case.

## 3.5 Exception Handling

A failed submission writes nothing. See §8.

# 4. External Interface Requirements

## 4.1 User Interfaces

Committee entry is a screen of SYS-IF-006. This SRS requires the submission, challenge, vote, and platform actions, not the layout.

## 4.2 Software Interfaces

### RES-SRS-IF-001: Submit the outcome

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-016
**Verification Method:** Test

**Requirement Statement:**

A committee member MUST be able to submit the realized outcome and an evidence reference inside the report window.

**Input:** Outcome, evidence reference, member signature.

**Output:** A submitted case, or a refusal.

**Failure Conditions:** RES-SRS-FR-001.

**Acceptance Criteria:**

- [ ] AC-RES-001.

### RES-SRS-IF-002: Challenge and vote

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-017
**Verification Method:** Test

**Requirement Statement:**

An allowed signer MUST be able to challenge and to vote. The result of a vote that meets neither threshold MUST be waiting.

**Input:** Challenge or vote.

**Output:** Updated case.

**Failure Conditions:** RES-SRS-FR-002.

**Acceptance Criteria:**

- [ ] AC-RES-003.

### RES-SRS-IF-003: Platform finish

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-017
**Verification Method:** Test

**Requirement Statement:**

Only the platform MUST be able to write the outcome or void after the deadline. The same authority boundary applies to an explicit failure decision that BR-014 reserves to the platform.

**Input:** Platform signature and the choice.

**Output:** Platform-written outcome, void, or explicit failure. No rate on void or explicit failure.

**Failure Conditions:** A non-platform signer is refused.

**Acceptance Criteria:**

- [ ] AC-RES-004.

### RES-SRS-IF-004: Publish the rate

**Type:** Interface
**Priority:** Must
**Source System Requirement:** SYS-FR-018
**Verification Method:** Test

**Requirement Statement:**

Resolution MUST expose the one published rate, the liability, and the payable capital to Custody. It MUST NOT expose a second rate.

**Input:** The final non-void outcome.

**Output:** One rate as defined by BR-008.

**Failure Conditions:** RES-SRS-FR-004.

**Acceptance Criteria:**

- [ ] AC-RES-006.

## 4.3 Communication Interfaces

The market id, outcome domain, and report window are read from Trading. Density is not copied. The published decision is what Custody conforms to. A notification may receive a kind and a market id. That signal carries no rate digits required for settlement.

## 4.4 Protocol Requirements

Submission, challenge, vote, publication, and platform timeout are settlement-chain actions under SYS-IF-002. SYS-NFR-002 applies through RES-SRS-NFR-001.

# 5. Data Requirements

## 5.1 Input Data

Realized outcome, evidence reference, challenge, vote, platform choice, and the market's report window and outcome domain.

## 5.2 Output Data

Case state, one recovery rate when the path is a final non-void outcome, or a void or explicit-failure decision with no rate.

## 5.3 Data Validation

The signer must be allowed for that action. The outcome must be inside the outcome domain. The window must be open for a committee submission. A rate is absent until publication.

## 5.4 Data Integrity

One case per market. One rate, or none. Waiting is not rewritten into explicit failure by the passage of a vote alone.

## 5.5 Data Retention

The published decision remains so that every later claim reads the same rate. A rebuild of a display projection must not be required for the rate to exist.

# 6. Non-Functional Requirements

## 6.1 Performance

### RES-SRS-NFR-001: Outside the fill budget

**Category:** Performance
**Priority:** Must
**Source:** SYS-NFR-002
**Verification Method:** Test

**Requirement Statement:**

Submission, votes, publication, and platform timeout MUST run on the settlement chain and MUST NOT be required to meet the 10 millisecond fill target.

**Measurement Method:**

Judge the action by settlement-chain confirmation.

**Workload Conditions:**

One submission or one vote.

**Acceptance Threshold:**

A test that fails the action for exceeding 10 milliseconds is invalid for this requirement. PAC-NFR-002.

**Verification Environment:**

The settlement-chain acceptance environment.

## 6.2 Availability

N/A — §2.5.

## 6.3 Reliability

A failed submission does not write the outcome. Publication stores the rate once.

## 6.4 Security

Platform timeout is the platform only. RES-SRS-FR-003. Committee authority ends at the actions BR-013 and BR-015 give the committee.

## 6.5 Privacy

The outcome is public once submitted. No private outcome ledger is allocated.

## 6.6 Scalability

N/A — one case per market. No separate capacity number is allocated.

## 6.7 Maintainability

A change to the rate formula is a change to BR-008, then to the tests that cite it. This SRS must not grow a second statement of the formula.

## 6.8 Observability

A case change may be signaled as a kind and a market id. The signal is not a substitute for reading the published rate.

# 7. Business Rules

| Rule | How this SRS uses it |
|---|---|
| BR-007 | RES-SRS-FR-004 cites the order: rate before payout. |
| BR-008 | RES-SRS-FR-004 cites the rate. The formula is not copied. |
| BR-009 | RES-SRS-FR-005 cites one rate for every winner. |
| BR-013 | RES-SRS-FR-001 cites the accountable reporter. |
| BR-014 | RES-SRS-FR-006 cites when void or explicit failure applies. |
| BR-015 | RES-SRS-FR-002 and RES-SRS-FR-003 cite waiting and platform timeout. |

# 8. Error and Exception Requirements

| Condition | Required behavior | Requirement |
|---|---|---|
| Submission outside the window or by a non-member | No outcome | RES-SRS-FR-001 |
| Oracle update | Reject | RES-SRS-FR-001 |
| Vote misses both thresholds | Wait; not explicit failure | RES-SRS-FR-002 |
| Non-platform timeout | Refuse | RES-SRS-FR-003 |
| Claim before a rate exists | This context publishes no second rate | RES-SRS-FR-004 |
| Second rate for a subset | Refuse | RES-SRS-FR-005 |
| Void or explicit failure | No rate | RES-SRS-FR-006 |

# 9. Operational Requirements

Resolution does not accept a keeper checkpoint. Trading close is IX-010 on Trading. The keeper checkpoint is IX-025 on Trading under TRD-SRS-FR-015, and it is not a committee submission and not a platform timeout. Platform timeout remains a platform key.

# 10. Acceptance Criteria

PAC-FR-016, PAC-FR-017, PAC-FR-018, PAC-FR-019, PAC-FR-020, the PAC-NUM checks that cite BR-008, PAC-NFR-002, and PAC-NFR-009.

# 11. Requirement Traceability

| SRS ID | System source | Architecture | Acceptance |
|---|---|---|---|
| RES-SRS-FR-001 | SYS-FR-016 | SUB-ARCH-RES §5.1 | PAC-FR-016 |
| RES-SRS-FR-002 | SYS-FR-017 | SUB-ARCH-RES §5.1 | PAC-FR-017 |
| RES-SRS-FR-003 | SYS-FR-017, SYS-NFR-005 | SUB-ARCH-RES §5.1 | PAC-FR-017, PAC-NFR-005 |
| RES-SRS-FR-004 | SYS-FR-018 | SUB-ARCH-RES §5.5 | PAC-FR-018 |
| RES-SRS-FR-005 | SYS-FR-019 | SUB-ARCH-RES §5.1 | PAC-FR-019 |
| RES-SRS-FR-006 | SYS-FR-020 | SUB-ARCH-RES §5.1 | PAC-FR-020 |
| RES-SRS-FR-007 | SYS-FR-013 | SUB-ARCH-RES §2.1 | PAC-FR-013, PAC-FR-018 |
| RES-SRS-FR-008 | SYS-NFR-009 | SUB-ARCH-RES §5.3 | PAC-NFR-009 |
| RES-SRS-IF-001 | SYS-FR-016 | SUB-ARCH-RES §7.1 | PAC-FR-016 |
| RES-SRS-IF-002 | SYS-FR-017 | SUB-ARCH-RES §7.1 | PAC-FR-017 |
| RES-SRS-IF-003 | SYS-FR-017 | SUB-ARCH-RES §7.1 | PAC-FR-017 |
| RES-SRS-IF-004 | SYS-FR-018 | SUB-ARCH-RES §7.1 | PAC-FR-018 |
| RES-SRS-NFR-001 | SYS-NFR-002 | SUB-ARCH-RES §10 | PAC-NFR-002 |

# 12. Open Issues

None.
