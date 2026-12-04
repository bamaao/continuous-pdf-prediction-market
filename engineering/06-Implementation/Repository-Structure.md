# Repository Structure

**Document ID:** REPO-CPM-001
**Version:** 1.0.0
**Status:** In Review
**Owner:** Software Engineer
**Author:** Software Engineer
**Reviewers:** Code Reviewer
**Created:** 2026-12-04
**Last Updated:** 2026-12-04

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-04 | Software Engineer | Tree mapped to the eight bounded contexts. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Software Engineer | Draft | 2026-12-04 |
| Technical Reviewer | Code Reviewer | Pending |  |
| Approver | Software Architect | Pending |  |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| DEV-STD-CPM-001 | Development Standards | 1.0.0 |
| G5-CPM-001 | Gate G5 — Design Baseline Review | 1.8.0 |

# 1. Introduction

This is the source layout the SDS package tables name. The methodology template uses `07-Implementation`. This project numbers folders by phase, so Phase 6 documents are `engineering/06-Implementation/`.

# 2. Workspace

`Cargo.toml` members:

| Path | Role |
|---|---|
| `crates/math` | Shared pricing and settlement arithmetic |
| `crates/math-wasm` | WASM export of that math for the web client |
| `crates/client` | Instruction builders |
| `crates/cli` | Keeper and operator commands, including `commit_book` |
| `crates/journal` | Append-only replay log |
| `crates/notify` | Heartbeat and event files |
| `crates/services/quote` | Preview quotes. Package `quote` 0.1.0 |
| `crates/services/readpath` | Market API, catalog domain, projections |
| `crates/services/gateway` | Signed buy forwarder |
| `programs/vault` | Custody program |
| `programs/market` | Trading program |
| `programs/resolution` | Resolution program |
| `programs/risk` | Risk-capital program |
| `tests/settle-flow` | Program-test flows |

`Anchor.toml` program ids for localnet are the placeholder ids `VaULt111…`, `Market111…`, `Rso111…`, and `Rsk111…`.

# 3. Context map to directories

| Context | Paths |
|---|---|
| Participant Access | `packages/sdk/src/siws.ts`, `apps/web/src/app/api/siws/`, `apps/web/src/app/api/me/`, `apps/web/src/lib/siws-store.ts` |
| Market Catalog | `crates/services/readpath/src/domain/review.rs`, `listing.rs`, `comment.rs`, `locale.rs`, `api.rs`, `infrastructure/pg.rs` |
| Trading | `programs/market/src/lib.rs`, `state.rs`, `session.rs`, `mask.rs`, `crates/math`, `crates/services/gateway`, `crates/cli` |
| Risk Capital | `programs/risk/src/lib.rs`, `matching.rs` |
| Custody | `programs/vault/src/lib.rs`, `settle.rs`, `mint.rs`, `views.rs` |
| Resolution | `programs/resolution/src/machine.rs`, `lib.rs`, evidence routes in `readpath` `api.rs` |
| Market Read Model | `indexer.rs`, `store.rs`, `api.rs`, `crates/services/quote`, `crates/journal`, gateway receipt append |
| Notification | `crates/notify/src/lib.rs` |

# 4. Other trees

| Path | Role |
|---|---|
| `apps/web` | Next.js client and SIWS issuer |
| `apps/mobile`, `apps/android-twa` | Additional clients. Not the Phase 6 product lock |
| `packages/sdk` | Shared TypeScript used by the web app |
| `infra/local-pg*.sql` | Local role, database, and grant scripts |
| `deploy/` | Staging env examples and the staging procedure |
| `scripts/` | Staging, keeper, and local exercise scripts |
| `.github/workflows/pages.yml` | Static site deploy only |
| `engineering/` | Phase 1 through Phase 6 engineering records |
| `docs/` | Product and earlier technical narrative |

# 5. Build outputs that are not source

`target/`, `node_modules/`, `apps/web/.next/`, `receipts/`, `journal-replica/`, and `journal-object/` are gitignored. They are not baseline artifacts. A baseline is the source, the migration functions, the test source, and the engineering documents.

# 6. Database objects in code

Two functions apply the schema:

| Function | File | Objects |
|---|---|---|
| `migrate_journals` | `crates/services/readpath/src/infrastructure/pg.rs` | `listing`, `catalog_tag`, `fill_journal`, `market_comment`, `listing_application`, `review_log`, and `ADD COLUMN IF NOT EXISTS` alters |
| `migrate_projections` | `crates/services/readpath/src/store.rs` | `market_proj`, `position_proj`, `quote_proj`, `layer_proj`, `resolution_proj`, `pool_proj`, `ledger_proj`, and column alters |

Both use `CREATE TABLE IF NOT EXISTS` and `ADD COLUMN IF NOT EXISTS`, which is DB-CPM-001 §13. `infra/local-pg.sql` prepares the local role and database. It is not a second schema.
