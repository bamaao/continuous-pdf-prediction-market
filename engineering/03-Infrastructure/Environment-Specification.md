# Environment Specification

**Document ID:** ENV-SPEC-CPM-001
**Version:** 1.0.2
**Status:** Baselined
**Owner:** Infrastructure Lead
**Author:** Infrastructure Architect
**Reviewers:** Architecture Reviewer
**Created:** 2026-12-03
**Last Updated:** 2026-12-03

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-03 | Infrastructure Architect | Development, test, staging, and production environments for the same deployment units. |
| 1.0.1 | 2026-12-03 | Infrastructure Architect | Closed B-002. The compose database user is `postgres`. The role script user is `cpm`. |
| 1.0.2 | 2026-12-03 | Infrastructure Architect | Closed the text of B-004. The keeper key is `KEEPER_KEYPAIR`. The CLI default `$HOME/.config/solana/id.json` is not this baseline. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Infrastructure Lead | Approved | 2026-12-03 |
| Technical Reviewer | Architecture Reviewer | Complete | 2026-12-03 |
| Approver | Infrastructure Lead | Approved | 2026-12-03 |

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| DEP-ARCH-CPM-001 | Deployment Architecture Specification | 1.0.2 |
| NET-ARCH-CPM-001 | Network Architecture Specification | 1.0.2 |
| INF-SPEC-CPM-001 | Infrastructure Specification | 1.0.2 |
| SEC-ZONE-CPM-001 | Security Zone Specification | 1.0.2 |
| TECH-ARCH-CPM-001 | Technology Architecture Specification | 1.0.3 |

# 1. Introduction

## 1.1 Purpose

Separate development, test, staging, and production so that data, keys, and chain clusters are not shared, and so that local exceptions do not apply outside development.

## 1.2 Scope

Environment identity is `CPM_ENV` plus the chain URLs and the database URL. There is no environment controller in the repository.

## 1.3 Environment identity

| `CPM_ENV` | Restart script | `ALLOW_MEMORY_ONLY=1` | Empty `REVIEWER_PUBKEYS` |
|---|---|---|---|
| `local` | The script rejects it | Allowed by the Market API when the rest of the local rules allow it | Any wallet may review. `.env.example` |
| `staging` | Accepted | The script exits. The Market API also refuses | Fail closed |
| `production` or `prod` | Accepted | The script exits. The Market API also refuses | Fail closed |
| unset or any other value | The script exits | — | — |

# 2. Development

| Topic | Rule |
|---|---|
| Topology | The developer machine. Windows may be this machine. It must not be the staging or production host |
| Configuration | `.env.example`. `CPM_ENV=local`. `RPC_URL` default in that file is `http://127.0.0.1:8899` |
| Database | Compose file `infra/docker-compose.readpath.yml`: `postgres://postgres:cpm@127.0.0.1:5432/cpm`. Role script `infra/local-pg-role.sql`: `postgres://cpm:cpm@127.0.0.1:5432/cpm`. `.env.example` uses the role-script URL. The two users are not the same account |
| Data isolation | Local database and local `tmp/` files. Not the staging host's `/opt/cpm/var` |
| Access | The developer. Empty reviewer allowlist is the local exception |
| Deploy | The developer builds and runs processes. `deploy-staging.sh` is not the development path |
| Secrets | `SIWS_SECRET` may be unset for local query routes. The route then uses the built-in development value. Staging and production reject an unset secret and reject that development value |

`ALLOW_MEMORY_ONLY=1` is an emergency and unit-test switch. Journals then die on process restart. The Market API prints that fact.

# 3. Testing

| Topic | Rule |
|---|---|
| Topology | The host that executes the workspace tests and the scripts under `scripts/phase*`. No standing test cluster is defined |
| Configuration | The test's own environment. Several phase scripts bind gateway and API to `127.0.0.1` and use a temporary receipt directory |
| Data isolation | Temporary directories and the test database or memory store the test selects. Tests do not receive `deploy/runtime.env` |
| Access | The person or job that runs the tests |
| Deploy | Not `staging-on-server.sh` |
| Secrets | Test keypairs stay with the test. They are not `/opt/cpm/keys/deployer.json` unless an operator points a test at that file, which is outside this environment |

Verification of product acceptance is Gates G6 and G7. This environment only names where those runs sit. It does not record their results.

# 4. Staging

| Topic | Rule |
|---|---|
| Topology | One Linux application host. FIG-DEP-001. Test Solana L1 and MagicBlock test ER |
| Configuration | `deploy/runtime.env` from `deploy/runtime.env.example`. `CPM_ENV=staging`. `VAULT_FEATURES_DEVNET=1` while the test L1 uses Circle devnet USDC. `PUBLIC_CHAIN_ID` example is `devnet` |
| Data isolation | That host's PostgreSQL, `/opt/cpm/var`, and `/opt/cpm/keys`. Not the development database and not a production cluster |
| Access | Deploy user over SSH. Application listeners on loopback. FW-001 through FW-006 |
| Deploy | `scripts/deploy-staging.sh` from a Linux admin host, or `scripts/staging-on-server.sh` on the host. Program deploy and chain bootstrap are off unless flagged |
| Secrets | `SIWS_SECRET` required. `SOLANA_KEYPAIR` required and must exist. `PLATFORM_PUBKEY` required. Filled env files are gitignored |

`deploy/README.md` is the staging procedure. Windows is refused.

# 5. Production

| Topic | Rule |
|---|---|
| Topology | The same units as staging. DEC-DEP-001. The repository has no second production diagram, no production host list, and no production compose file |
| Configuration | `CPM_ENV=production` or `prod`. `VAULT_FEATURES_DEVNET=0` when the cluster uses the mainnet mint. TECH-ARCH-CPM-001 §6. `PUBLIC_CHAIN_ID` is the operator's production cluster name, not the example `devnet` |
| Data isolation | A different `DATABASE_URL`, a different key directory, a different `NOTIFY_DIR`, a different heartbeat path, different journal and receipt directories, and a different L1 and ER than staging. Reusing the staging database, the staging key, or the staging notification files is not production |
| Access | The same zone rules. Empty reviewer and operator allowlists fail closed |
| Deploy | The same `staging-on-server.sh` path. The script name is historical. The environment variable is what the script checks. There is no separate production entrypoint |
| Secrets | Same classes as staging, different values. `genesis-open` remains forbidden. TC-001 |

Production keepers use one shared lease file on that host. `docs/ops-keeper-ha.md` describes two processes. This baseline allows both processes only on the one host, because no shared filesystem is selected. NET-ARCH-CPM-001 §8.

# 6. Separation rules

| Resource | Rule |
|---|---|
| Chain | Development may use a local validator. Staging uses a test cluster. Production uses the production cluster. Program ids in the restart script are the repository defaults until an operator deploys with other keypairs |
| Database | One database per environment. The URL is the boundary |
| Keys | `/opt/cpm/keys` on a staging host is not the production key directory |
| Notification and journals | Paths in the environment file. Two environments must not point at one directory |
| Web public URLs | Baked per build. A staging build's `NEXT_PUBLIC_*` values are not a production client |
| `ALLOW_MEMORY_ONLY` | Development and tests only |

# 7. Secrets management

| Secret | Where it lives | In git |
|---|---|---|
| `SIWS_SECRET` | `runtime.env` on the host, and the web process environment. Staging and production reject an empty value and reject the development sentinel used when local is unset | No |
| Deployer keypair | Path in `SOLANA_KEYPAIR`, example `/opt/cpm/keys/deployer.json` | No |
| Program keypairs | `keys/<program>-keypair.json` when first deploying | No |
| Keeper key | `KEEPER_KEYPAIR`, required when the keeper runs. If unset, `cpm` loads `$HOME/.config/solana/id.json`, which is not this baseline. NET-CON-006 | No |
| PostgreSQL password | `infra/local-pg-role.sql` has `cpm`. INF-CON-004 | Yes, that local password |
| SSH identity | Admin host. `STAGING_SSH_IDENTITY` optional | No |
| Wallet keys | The user's wallet | No |

No HSM and no KMS product is selected. SYS-ARCH-CPM-001 §8.4. The operator key stays out of the browser and out of the gateway.

# 8. Environment constraints

| ID | Constraint |
|---|---|
| ENV-CON-001 | Staging and production are not `CPM_ENV=local`. |
| ENV-CON-002 | Production is the same placement as staging with different data, keys, and chain endpoints. |
| ENV-CON-003 | A web client is production only after a build that baked the production public URLs. |
| ENV-CON-004 | Test runs are not the staging host and their results are not this baseline. |
