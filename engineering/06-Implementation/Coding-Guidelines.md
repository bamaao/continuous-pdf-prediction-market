# Coding Guidelines

**Document ID:** CODE-CPM-001
**Version:** 1.0.1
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
| 1.0.0 | 2026-12-04 | Software Engineer | Conventions observed in the working tree. |
| 1.0.1 | 2026-12-04 | Software Engineer | Points the format and lint check at the commands that now pass locally. |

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
| SEC-CPM-001 | Security Specification | 1.0.4 |

# 1. Introduction

These rules are the conventions the current source follows. A new module uses the same split. The repository has no `rustfmt.toml` and no `clippy.toml`. The local commands in CICD-CPM-001 §3 are the check. `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` pass on this tree. The GitHub workflow still does not run them.

# 2. Module boundaries

A domain module does not import Axum, sqlx, a chain client, or Anchor account macros.

Application handlers call domain functions and then adapters. HTTP status codes are chosen in the handler, not in the domain enum.

Chain instructions live in the program `lib.rs`. Settlement arithmetic that the SDS names as a domain service lives in `programs/vault/src/settle.rs` and `crates/math`. The resolution state machine lives in `programs/resolution/src/machine.rs` and returns a phase. The program writes the account.

Shared pricing stays in `crates/math`. TypeScript does not reimplement LMSR. The web app calls the Market API or the WASM crate.

# 3. Names

Rust modules and functions use `snake_case`. Types use `PascalCase`. Instruction names match the SDS and the ICD (`commit_book`, `refund_position`, `submit_result`).

HTTP paths stay `/v1/...` or `/api/...`. A new path is an API-CPM-001 change before it is registered.

Subsystem identifiers in comments may cite an SRS or SDS id. They do not replace the code.

# 4. Error handling

| Layer | Type | Rule |
|---|---|---|
| Catalog and listing domain | `DomainError` in `crates/services/readpath/src/domain/error.rs` | `Invalid`, `Conflict`, or `Storage`. No partial write after `Err` |
| Chain programs | `MarketError`, `VaultError`, `ResError`, `RiskError` | `require!` rejects the instruction. A failed instruction does not leave a half-applied account in that instruction's body |
| HTTP | Status code | 400 for a bad body, 401 for a bad SIWS signature, 409 for a duplicate application, 500 when storage or a required secret fails |
| Journal | Fork error | A `prev_root` mismatch is returned. It is not overwritten |

`compute_refund` sets the refund phase and stores the cost basis as the liability. It does not call `recovery_rate`. `refund_position_inner` credits `cost_paid`.

`commit_book` calls `require_keeper` and accepts only the protocol keeper. `require_book_keys` remains the check for halt, wide cancel before close, and undelegate.

`interval_n` in `crates/services/readpath/src/compose.rs` uses 256 when `n` is omitted and rejects a value outside 32 through 1024. `open_interval` rejects `n` outside 32 through `MAX_N`. `open_board` still allows `n` from 2 through `MAX_N` for families that are not interval creates. That wider check is not the interval rule.

# 5. Logging

Keeper and CLI commands print signatures and public keys with `println!` and `eprintln!`. They do not print secret keys.

SIWS routes return JSON. They do not log the signature or `SIWS_SECRET`.

A log line is not an audit record. Notification heartbeats and the journal file are the operational records the design names.

# 6. Tests in source

Unit tests sit in the same file under `#[cfg(test)]`, or in `crates/services/readpath/tests`, or in `packages/sdk/src/*.test.ts`.

A test name states the rule it locks. An example already in the tree: `previous_ledger_heartbeat_is_ignored` in `api.rs`, and the `region_blocked` cases in `review.rs`.

Flow tests that need a program-test runtime live in `tests/settle-flow` and run one thread at a time.

# 7. What a change does not do

A handler does not accept the query JWT as a transaction signer.

A read-model writer does not submit a chain transaction. Preview does not submit one. An operations read does not sign a withdraw.

Catalog domain code does not read density. Risk does not open a catalog database connection. Notification does not depend on vault, market, or sqlx.
