# Architecture Decision Records

**Document ID:** ADR-CPM-001
**Version:** 1.0.3
**Status:** Baselined
**Owner:** System Architect
**Author:** System Architect
**Reviewers:** Architecture Reviewer
**Created:** 2026-12-03
**Last Updated:** 2026-12-03

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-03 | System Architect | Decisions required to turn baseline G1 into a system structure that matches the workspace. |
| 1.0.1 | 2026-12-03 | System Architect | Related-document pins follow the 1.0.1 correction set. ADR-001 through ADR-008 are unchanged. |
| 1.0.2 | 2026-12-03 | System Architect | Related-document pins follow the 1.0.2 correction set. ADR-001 through ADR-008 are unchanged. |
| 1.0.3 | 2026-12-03 | System Architect | Related-document pins follow the 1.0.3 correction set. No other statement changed. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | System Architect | Approved | 2026-12-03 |
| Technical Reviewer | Architecture Reviewer | Complete | 2026-12-03 |
| Approver | Chief Architect | Approved | 2026-12-03 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| PRD-CPM-001 | Product Requirements Document | 1.0.2 |
| BR-CPM-001 | Business Rules Specification | 1.0.2 |
| SYS-ARCH-CPM-001 | System Architecture Specification | 1.0.3 |
| TECH-ARCH-CPM-001 | Technology Architecture Specification | 1.0.3 |
| SYS-DEC-CPM-001 | System Decomposition Specification | 1.0.3 |

The record format follows methodology §12.3.

# ADR-001

**Title:** Hybrid ledger and read model
**Status:** Accepted
**Date:** 2026-12-03

**Context:**

Traders need a receipted fill that is not defined by a slow settlement checkpoint, and the product also needs USDC custody and resolution on Solana.

**Decision:**

The trading book, risk pool, vault, and resolution case are on-chain aggregates. Catalog text, comments, projections, and the notification log are off-chain. The off-chain quote is a preview. It does not accept a fill.

**Alternatives:**

A single off-chain matching engine. A design in which PostgreSQL is the fill ledger.

**Rationale:**

C-002, C-007, and PRD-NFR-002 require both paths. An off-chain fill would contradict C-007.

**Consequences:**

Operators run a chain and a database. Projection lag is visible and is not a missing fill.

**Related Requirements:** SYS-FR-009, SYS-FR-028, SYS-NFR-001, SYS-NFR-002
**Related Architecture Documents:** SYS-ARCH-CPM-001 §3.1, §6

# ADR-002

**Title:** Bounded contexts follow domain ownership
**Status:** Accepted
**Date:** 2026-12-03

**Context:**

The workspace is organized as crates and programs. Screens and crates are poor subsystem boundaries.

**Decision:**

Eight logical subsystems, one bounded context each: Participant Access, Market Catalog, Trading, Risk Capital, Custody, Resolution, Market Read Model, and Notification. A crate may host ports of more than one context. A screen is not a context.

**Alternatives:**

One subsystem per crate. One subsystem per Next.js route. One subsystem for the whole chain.

**Rationale:**

Methodology §4.5. Data ownership and consistency split cleanly along the eight contexts in SYS-DEC-CPM-001. The Market API process hosts catalog, read-model, and notification ports without merging their models.

**Consequences:**

Phase 3 may colocate deployment units. Colocation does not merge aggregates.

**Related Requirements:** All SYS-FR allocations in SYS-DEC-CPM-001 §7
**Related Architecture Documents:** SYS-DEC-CPM-001, SYS-ARCH-CPM-001 §4

# ADR-003

**Title:** Trading owns the trading session; Access owns the query credential
**Status:** Accepted
**Date:** 2026-12-03

**Context:**

The product has a SIWS query session and an on-chain trading session. Disconnect does not revoke the trading session.

**Decision:**

Participant Access owns the query credential. Trading owns the trading-session account: remaining budget, allowed instructions, expiry, and revocation. There is no shared-kernel session model.

**Alternatives:**

One shared session aggregate owned by both contexts.

**Rationale:**

PRD-FR-001 and PRD-FR-003 are different lifecycles. PRD-NFR-005 limits the trading session to bounded buys. A shared kernel would couple a browser credential to spend authority.

**Consequences:**

Two user-visible "sessions" remain. Documents must keep both names.

**Related Requirements:** SYS-FR-001, SYS-FR-003, SYS-NFR-005
**Related Architecture Documents:** SUB-ARCH-ACC, SUB-ARCH-TRD

# ADR-004

**Title:** Commercial amounts stay in the business-rules authority
**Status:** Accepted
**Date:** 2026-12-03

**Context:**

Recovery rate, surplus, fees, and the premium cap are easy to restate incorrectly.

**Decision:**

System and subsystem documents name the rule and the owner. They do not restate the formula. BR-008 is the recovery-rate authority. BR-011 is the surplus authority. BR-010 is the fee authority. BR-012 is the adjustment-pool authority.

**Alternatives:**

Copy the formulas into every architecture document.

**Rationale:**

G1 maintainability. One statement of a locked rule is PRD-NFR-008.

**Consequences:**

A reader of a subsystem document must open BR-CPM-001 for the arithmetic.

**Related Requirements:** SYS-FR-018, SYS-FR-019, SYS-FR-021, SYS-FR-022, SYS-FR-023, SYS-NFR-008
**Related Architecture Documents:** SUB-ARCH-RES, SUB-ARCH-CUS

# ADR-005

**Title:** One math implementation
**Status:** Accepted
**Date:** 2026-12-03

**Context:**

The browser must show a price before the trader signs, and the chain must charge that pricing rule.

**Decision:**

`crates/math` is the pricing implementation. `crates/math-wasm` exposes it to the browser. `crates/services/quote` is an in-memory preview over that math. Neither preview accepts a fill.

**Alternatives:**

A TypeScript reimplementation. A quote service with its own formula.

**Rationale:**

A second formula would make the preview and the fill diverge by construction.

**Consequences:**

Math changes are cross-cutting for Trading and the Read Model.

**Related Requirements:** SYS-FR-009, SYS-FR-010, SYS-FR-014
**Related Architecture Documents:** TECH-ARCH-CPM-001 §6, SUB-ARCH-READ

# ADR-006

**Title:** Do not select the unused narrative middleware
**Status:** Accepted
**Date:** 2026-12-03

**Context:**

`docs/technical-architecture.md` names Redis, NATS JetStream, yellowstone-grpc, OpenTelemetry, Prometheus, Grafana, and Loki. The workspace Cargo manifests do not depend on those crates.

**Decision:**

This baseline does not select them. Notification is the file log in `crates/notify`. Quotes are computed, not cached in Redis. Indexing uses the Solana client libraries already in `readpath`. Operator visibility is `GET /v1/health`, `GET /v1/ops/status`, and the heartbeat file.

**Alternatives:**

Treat the narrative document as the technology baseline and declare the code non-conformant. Add the middleware in Phase 2 documents as if it were present.

**Rationale:**

Phase 2 must describe the system that implements the product. Inventing a broker would fail a correctness review against the build. The product requirements do not name those products.

**Consequences:**

The older technical-architecture document is not the Phase 2 technology authority. A later change that adds a broker requires a new ADR and a Phase 3 placement. Multi-node notification is a deployment constraint, recorded in SUB-ARCH-NTF.

**Related Requirements:** SYS-FR-029, SYS-NFR-004, SYS-NFR-013
**Related Architecture Documents:** TECH-ARCH-CPM-001 §3.4, §3.6, §5

# ADR-007

**Title:** Closed sells stay a rejecting instruction
**Status:** Accepted
**Date:** 2026-12-03

**Context:**

`sell_set` and `sell_skellam_set` remain in the market program and return the closed-sell error. BR-002 forbids sells at the live price.

**Decision:**

The system capability is rejection. The system does not offer a sell. Removing the instruction discriminator is not required for this baseline, because a call does not change density or inventory.

**Alternatives:**

Delete the instruction in this phase. Document a sell path.

**Rationale:**

A-002 and BR-002. Behavior is already rejection. Deletion is an implementation cleanup, not a system requirement.

**Consequences:**

Clients must not present a sell. Tests must show the instruction fails and leaves inventory in place until settlement claim.

**Related Requirements:** SYS-FR-011
**Related Architecture Documents:** SUB-ARCH-TRD

# ADR-008

**Title:** Catalog region policy stays on the listing
**Status:** Accepted
**Date:** 2026-12-03

**Context:**

Region block is an access policy in BR-018, and the block list is stored on the listing. The read path hides a listing when the country header matches. Unclassified country is allow. Fail-closed is `GEOIP_FAIL_CLOSED=1` and applies only when the block list is non-empty.

**Decision:**

Market Catalog owns the block list and the hide decision. Participant Access does not keep a second geo model. No GeoIP database is a system component.

**Alternatives:**

A separate geo subsystem. A default of deny when the header is missing.

**Rationale:**

The G1 decision on BR-018 and the implemented `region_blocked` / `listing_geo_hidden` behavior. A second model would drift.

**Consequences:**

Catalog's read port enforces an access rule. That is explicit in the context map as catalog behavior, not as an Access aggregate.

**Related Requirements:** SYS-FR-025
**Related Architecture Documents:** SUB-ARCH-CAT, SYS-CTX-CPM-001 EXT-005
