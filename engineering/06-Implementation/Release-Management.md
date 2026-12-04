# Release Management

**Document ID:** REL-CPM-001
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
| 1.0.0 | 2026-12-04 | Software Engineer | Version identity and the staging path. No production release. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Software Engineer | Draft | 2026-12-04 |
| Technical Reviewer | Code Reviewer | Pending |  |
| Approver | Release Authority | Pending |  |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| DEV-STD-CPM-001 | Development Standards | 1.0.0 |
| CICD-CPM-001 | CI/CD Specification | 1.0.0 |
| G5-CPM-001 | Gate G5 — Design Baseline Review | 1.8.0 |

# 1. Introduction

Phase 6 identifies the implemented software. A release baseline is Phase 7 and Gate G7. This document states how a build is named and how staging is produced. It does not approve a release.

# 2. Version identity

| Item | Value |
|---|---|
| Workspace version | `0.1.0` in `Cargo.toml` `[workspace.package]` |
| Web and SDK | `0.1.0` |
| Git branch | `master` |
| `HEAD` when this text was written | `c33c71b` |
| Git tags | None |

There is no release branch and no tag convention in the tree. Until one is adopted, a candidate build is named by the commit id plus the dirty-tree note if the worktree differs from that commit.

# 3. What is version-controlled

Methodology §8.5 requires source, configuration templates, database migration source, API definitions, infrastructure definitions, test code, and engineering documents to be version-controlled.

Those classes exist in the git repository. On 2026-12-04 the worktree contained uncommitted modifications and an untracked `engineering/` tree. That worktree is not itself a committed revision. OI-IMP-003.

Configuration templates that are committed: `deploy/staging.env.example`, `deploy/runtime.env.example`. Filled env files are not committed.

Migration source that is committed when the worktree is committed: `migrate_journals` and `migrate_projections`.

# 4. Staging build

The procedure is `deploy/README.md`, executed by `scripts/deploy-staging.sh`.

| Step | Action |
|---|---|
| Prep | Ubuntu or CentOS script, once, on the staging host |
| Secrets | `deploy/runtime.env` and `/opt/cpm/keys/deployer.json` on the host, not in git |
| Sync | rsync or git pull of source |
| Build | Cargo and npm on the staging host |
| Programs | Only with `--with-programs`, using keypairs supplied on the host |
| Restart | market-api, gateway, and web |

Default program ids match `Anchor.toml`. A cluster that does not already host them needs the host keypairs and `--with-programs`.

# 5. Rollback

Staging rollback is redeploy of a known commit with the same scripts, then restart. Database columns added with a default remain. A rollback does not drop those columns. Chain program upgrades are not reversed by the staging script. A program rollback needs an explicit deploy of the previous binary and is outside this document until Gate G7.

# 6. What this phase does not release

No production environment is approved here. Monitoring, backup execution, and incident response stay in the infrastructure documents until a release review. TEST-CPM-001 is not a release record while every case is Not Executed.

# 7. Open issues

OI-IMP-003. The implementation described by Phase 6 is the working tree, not `HEAD` alone.
