# CI/CD Specification

**Document ID:** CICD-CPM-001
**Version:** 1.0.1
**Status:** In Review
**Owner:** DevOps Engineer
**Author:** Software Engineer
**Reviewers:** Code Reviewer
**Created:** 2026-12-04
**Last Updated:** 2026-12-04

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-04 | Software Engineer | Records the one workflow that exists, and the local build commands. |
| 1.0.1 | 2026-12-04 | Software Engineer | Records that the local fmt and clippy commands exited 0. The workflow still does not run them. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | DevOps Engineer | Draft | 2026-12-04 |
| Technical Reviewer | Code Reviewer | Pending |  |
| Approver | Software Architect | Pending |  |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| DEV-STD-CPM-001 | Development Standards | 1.0.0 |
| REL-CPM-001 | Release Management | 1.0.0 |
| ENV-CPM-001 | Environment Specification | current in `engineering/03-Infrastructure` |

# 1. Introduction

Methodology §8.4 item 5 requires static analysis to pass according to project policy. This document is that policy. The policy and the automation are not the same fact.

# 2. What automation exists

`.github/workflows/pages.yml` is the only workflow.

| Trigger | Push to `main` or `master` when `website/**`, `docs/**`, `README.md`, or the workflow file changes. Also `workflow_dispatch` |
| Runner | `ubuntu-latest` |
| Steps | Checkout, copy selected docs into `website/content`, render HTML, upload the `website` directory, deploy GitHub Pages |
| Permissions | `contents: read`, `pages: write`, `id-token: write` |

This workflow does not compile Rust, does not run tests, and does not lint.

# 3. Project policy for static analysis

The policy for an implementation baseline is:

| Check | Command | Required before G6 |
|---|---|---|
| Rust format | `cargo fmt --all -- --check` | Yes |
| Rust lint | `cargo clippy --workspace --all-targets -- -D warnings` | Yes |
| SDK tests | `npm test` in `packages/sdk` | Yes |
| Pure crate tests | `cargo test -p math -p notify -p journal -p quote@0.1.0` | Yes |
| Program and flow tests | `cargo test -p market -p vault -p resolution -p risk -p settle-flow -- --test-threads=1` | Yes for the integration item |

On 2026-12-04 none of these commands is a GitHub Actions job. A local pass is evidence only when the command output is recorded in the gate review. Absence of a job does not count as a pass.

# 4. Local build

| Unit | Command |
|---|---|
| Market API | `cargo run -p readpath --bin market-api` |
| Web | `npm install` and `npm run dev` in `apps/web` |
| Programs | Anchor build on a host with the Solana toolchain. Staging uses `scripts/deploy-staging.sh --with-programs` when program binaries must be rebuilt |
| Static docs site | `python website/build-docs.py` |

PostgreSQL for local API use is `infra/local-pg.sql` against an existing server on port 5432. `ALLOW_MEMORY_ONLY=1` does not replace that for a deployed API.

# 5. Staging delivery path

`scripts/deploy-staging.sh` syncs source to a Linux host and builds there. `scripts/staging-prep-ubuntu.sh` and `scripts/staging-prep-centos.sh` install OS packages and refuse the other distro family. Runtime configuration is `deploy/runtime.env` on the host, copied from the example.

Logs are `$STAGING_REMOTE_DIR/var/log/{market-api,gateway,web}.log`. Process ids are `$STAGING_REMOTE_DIR/var/run/*.pid`.

This path is a staging procedure. It is not a production release pipeline. Release approval is Gate G7.

# 6. Gap

On 2026-12-04 the local commands `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` exited 0. SDK and Rust unit tests in DEV-STD-CPM-001 §8 were re-run with this correction. No workflow runs those commands. A local pass is the gate evidence. `cargo test -p settle-flow` still needs `cargo-build-sbf` program objects in `target/deploy`. That tool is not on this host.
