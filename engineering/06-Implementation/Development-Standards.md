# Development Standards

**Document ID:** DEV-STD-CPM-001
**Version:** 1.0.2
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
| 1.0.0 | 2026-12-04 | Software Engineer | Phase 6 standards taken from the working tree and the G5 design set. |
| 1.0.1 | 2026-12-04 | Software Engineer | Records the local fmt and clippy pass and the candidate commit. Does not sign Gate P8. |
| 1.0.2 | 2026-12-04 | Software Engineer | Points OI-IMP-001 at API-CPM-001 1.0.4. Does not sign Gate P8. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Software Engineer | Draft | 2026-12-04 |
| Technical Reviewer | Code Reviewer | Pending |  |
| Approver | Software Architect | Pending |  |

This text is not baselined. Gate G6 has not been established.

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| ENG-METH-STD-001 | Product-to-Engineering Development Methodology & Documentation Standard | 1.1.0 |
| ENG-DOC-STD-001 | Engineering Document Templates & Standards | 1.1.0 |
| ENG-WF-STD-001 | Engineering Workflow & AI Agent Orchestration Standard | current |
| G5-CPM-001 | Gate G5 — Design Baseline Review | 1.8.0 |
| CODE-CPM-001 | Coding Guidelines | 1.0.0 |
| REPO-CPM-001 | Repository Structure | 1.0.0 |
| CICD-CPM-001 | CI/CD Specification | 1.0.0 |
| REL-CPM-001 | Release Management | 1.0.0 |
| RTM-IMP-CPM-001 | Implementation Traceability Matrix | 1.0.0 |

# 1. Introduction

## 1.1 Purpose

Record the development standards the implementation actually uses, and the completion rule for an implementation baseline.

## 1.2 Scope

The working tree of this repository. Baseline G5 is the design the code is judged against. Verification execution of TEST-CPM-001 remains Phase 7.

## 1.3 Definitions

| Term | Meaning |
|---|---|
| Working tree | Files on disk, including changes that are not in `HEAD` |
| `HEAD` | Git commit `c33c71b` on `master` at the time of this record |
| Bounded context | One logical subsystem, as allocated in the G4 baseline |

# 2. Standards required by methodology §8.2

| Standard | Where it is stated | What the tree does |
|---|---|---|
| Programming languages | §3 | Rust 2021, TypeScript on Next.js 15, Dart in `apps/mobile` |
| Coding conventions | CODE-CPM-001 | Observed module and error rules |
| Repository structure | REPO-CPM-001 | Cargo workspace, four programs, web app |
| Branching | §4 | Commits land on `master`. No pull-request rule is enforced in the repository |
| Dependencies | §5 | Workspace `Cargo.toml`, `package.json`, `Anchor.toml` |
| Configuration | §6 | Environment variables and example files |
| Secrets | §7 | Git ignores secret files. The SIWS issuer refuses the development secret outside local |
| Error handling | CODE-CPM-001 §4 | Domain errors, program error enums, HTTP status codes |
| Logging | CODE-CPM-001 §5 | Process stderr and stdout. HTTP routes return JSON |
| Testing | §8 | Unit tests in crates and the SDK. Flow tests in `tests/settle-flow` |
| Documentation | §9 | Engineering documents under `engineering/`. Product specs under `docs/` |
| Bounded-context boundaries | §10 | One context per G4 subsystem. Shared crates are the ones the SDS names |
| Domain isolation | §10 | Pure modules do not import delivery or database crates |

# 3. Programming languages

| Area | Language and toolchain | Pin |
|---|---|---|
| Programs and services | Rust, edition 2021 | `rustc 1.95.0` was present when this record was written. No `rust-toolchain` file is in the repository |
| Chain programs | Anchor 0.32.1 | `Anchor.toml` |
| Web | TypeScript, Next.js 15, React 19 | `apps/web/package.json` |
| SDK | TypeScript, Vitest 3 | `packages/sdk/package.json` |
| Mobile desk | Dart | `apps/mobile`. The product lock in the README names Next.js as the client. The mobile tree is additional source, not a second product baseline |

Workspace package version is `0.1.0`. License is Apache-2.0.

Release profile sets `overflow-checks = true` in the workspace `Cargo.toml`.

# 4. Branching strategy

The repository has one implementation branch, `master`, tracking `github/master`. No git tags are present. Pull requests are not required by a workflow in `.github/workflows`.

A change is not an implementation baseline until it is committed. On 2026-12-04 the working tree differed from `HEAD`. The differing paths include program, client, read-path, notify, and settle-flow files, plus untracked `engineering/`. This document describes that tree. It does not create the commit.

# 5. Dependency management

Rust crates are workspace members. Path dependencies stay inside the repository. Anchor, `anchor-spl`, and Solana crates are version-pinned in program and test manifests. The quote service package name collides with the crates.io crate `quote`; a Cargo command must select `quote@0.1.0`.

Node packages are declared in `apps/web/package.json` and `packages/sdk/package.json`. The SDK is linked with `file:../../packages/sdk`. Lockfiles that exist in the tree are the source of installed versions. Secret values are not dependencies.

# 6. Configuration management

| Name | Used by | Rule |
|---|---|---|
| `SIWS_SECRET` | Next.js verify and `/api/me` | Required when `CPM_ENV` or `NEXT_PUBLIC_CPM_ENV` is staging or production |
| `CPM_ENV` | SIWS issuer | `local` is the default when unset |
| `REVIEWER_PUBKEYS` | Market API review route | Empty allows any wallet only in the local reading of `api.rs`. Staging and production with an empty list deny review, as SEC zone text already states |
| `DATABASE_URL` | Market API | README default `postgres://cpm:cpm@127.0.0.1:5432/cpm` |
| `ALLOW_MEMORY_ONLY` | Market API | `1` is for unit tests. Listing names and the fill journal are PostgreSQL |
| `RPC_URL`, `ER_RPC`, `PLATFORM_PUBKEY` | Staging runtime | `deploy/runtime.env.example` |
| `VAULT_FEATURES_DEVNET` | Staging | Selects the devnet USDC mint feature when set to `1` |

Templates are `deploy/staging.env.example` and `deploy/runtime.env.example`. Filled copies are gitignored.

# 7. Secrets management

`.gitignore` excludes `.env`, `.env.*` except examples, `deploy/staging.env`, and `deploy/runtime.env`.

`apps/web/src/app/api/siws/verify/route.ts` uses `dev-siws-not-for-prod` only when the environment is not staging or production. Staging and production return HTTP 500 and set no cookie when `SIWS_SECRET` is missing or is that development value.

Chain keypairs are files on the host (`/opt/cpm/keys/deployer.json` in the staging readme). They are not columns and they are not committed by the ignore rules for env files. A keypair placed elsewhere in the tree would still be source. The repository must not add one.

The query JWT is not a transaction signer. `jwtCannotSpend` is `packages/sdk/src/siws.ts`.

# 8. Testing standard

| Level | Location | Command recorded for this tree |
|---|---|---|
| Math, journal, notify, quote unit tests | `crates/math`, `crates/journal`, `crates/notify`, `crates/services/quote` | `cargo test -p math -p notify -p journal -p quote@0.1.0` |
| SDK unit tests | `packages/sdk/src/*.test.ts` | `npm test` in `packages/sdk` |
| Read-path unit tests | `crates/services/readpath` | `cargo test -p readpath` |
| Program unit tests | `programs/*/src` under `#[cfg(test)]` | `cargo test -p market -p vault -p resolution -p risk` when the Anchor feature set builds |
| Flow tests | `tests/settle-flow` | `cargo test -p settle-flow -- --test-threads=1`, also named in `Anchor.toml` |

A test file existing is not a pass. TEST-CPM-001 remains Not Executed. That execution is Phase 7.

# 9. Documentation standard

Formal engineering documents use the header in ENG-DOC-STD-001 §3.1. Phase 6 documents live in `engineering/06-Implementation/`. Product narrative in `docs/` and the README is not the design baseline.

A code change that adds or renames an HTTP path updates API-CPM-001 in the same change. A code change that changes a table updates DB-CPM-001. RTM-IMP-CPM-001 records the module for each subsystem requirement.

# 10. Bounded contexts and domain isolation

Each G4 subsystem remains one bounded context. The SDS package tables are the module map:

| Context | Domain module | Delivery or infrastructure |
|---|---|---|
| Participant Access | `packages/sdk/src/siws.ts` | Next.js routes under `apps/web/src/app/api` |
| Market Catalog | `crates/services/readpath/src/domain` | `api.rs`, `infrastructure/pg.rs` |
| Trading | `programs/market` instructions and `crates/math` | `crates/services/gateway`, `crates/cli` |
| Risk Capital | `programs/risk/src/matching.rs` | `programs/risk/src/lib.rs` |
| Custody | `programs/vault/src/settle.rs` | `programs/vault/src/lib.rs` |
| Resolution | `programs/resolution/src/machine.rs` | `programs/resolution/src/lib.rs`, evidence routes in `api.rs` |
| Market Read Model | indexer and `crates/journal` | `store.rs`, `api.rs`, gateway append |
| Notification | `crates/notify/src/lib.rs` | Filesystem. No sqlx and no chain types |

`crates/services/readpath/src/domain/mod.rs` states that those types do not use sqlx, Axum, or RPC. The imports in that directory are `serde` and `std` plus sibling modules. `programs/resolution/src/machine.rs` has no Anchor import. `crates/notify/src/lib.rs` uses `serde` and `std::fs`.

Catalog, the read model, and the resolution evidence HTTP port share the `readpath` crate because the approved SDS places them there. Sharing that crate is not a second bounded context.

# 11. Definition of done

A change is complete for Gate G6 only when methodology §8.4 holds:

1. The change satisfies its assigned requirements.
2. The change follows the approved design.
3. Unit tests pass.
4. A code review is approved by a reviewer who is not the implementing agent.
5. Static analysis passes under the project policy in CICD-CPM-001.
6. Security requirements are addressed.
7. API and design documents match the code.
8. Required database migrations are validated.
9. Relevant integration tests pass.
10. RTM-IMP-CPM-001 is updated.
11. No unresolved critical defect remains.
12. Bounded-context and aggregate boundaries stay as approved.

# 12. Open issues

| ID | Issue |
|---|---|
| OI-IMP-001 | Closed. `POST /v1/tickets` is API-READ-009 in API-CPM-001 1.0.4. |
| OI-IMP-002 | No workflow runs the commands. The local fmt and clippy commands in CICD-CPM-001 §3 exited 0 on 2026-12-04. |
| OI-IMP-003 | Closed by the commit that contains this correction. That commit is the candidate revision. It is not a Gate P8 signature. |
| OI-IMP-004 | Closed. G6-CPM-001 1.1.0 records the PostgreSQL run. |
