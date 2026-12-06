# Test Specification

**Document ID:** TEST-CPM-001
**Version:** 1.0.4
**Status:** Baselined
**Owner:** Test Designer
**Author:** Test Designer
**Reviewers:** Design Reviewer
**Created:** 2026-12-04
**Last Updated:** 2026-12-06

---

## Document Control

| Version | Date | Author | Description |
|---|---|---|---|
| 1.0.0 | 2026-12-04 | Test Designer | One case for each baselined subsystem requirement. None of these cases was executed in this gate. |
| 1.0.1 | 2026-12-04 | Test Designer | TC-TRD-FR-015 expects the keeper signature and refuses a non-keeper creator. |
| 1.0.2 | 2026-12-04 | Test Designer | Each case names concrete fixtures. A-G5-005. |
| 1.0.3 | 2026-12-04 | Test Designer | Related-document pins updated. A-G5-008. |
| 1.0.4 | 2026-12-06 | QA Engineer | Records actual results for TC-TRD-FR-002, TC-TRD-IF-002, and TC-RES-FR-007. Steps and expected results are unchanged. |

## Approval

| Role | Name | Status | Date |
|---|---|---|---|
| Document Owner | Test Designer | Approved | 2026-12-04 |
| Technical Reviewer | Design Reviewer | Complete | 2026-12-04 |
| Approver | Software Architect | Approved | 2026-12-04 |

G5-CPM-001 1.8.0 approves this text. The approval does not change the body and does not open a new version.

## Related Documents

| Document ID | Document Title | Version |
|---|---|---|
| RTM-DES-CPM-001 | Design Traceability Matrix | 1.0.4 |
| SUB-SDS-ACC | Participant Access SDS | 1.0.2 |
| SUB-SDS-CAT | Market Catalog SDS | 1.0.2 |
| SUB-SDS-TRD | Trading SDS | 1.0.3 |
| SUB-SDS-RSK | Risk Capital SDS | 1.0.1 |
| SUB-SDS-CUS | Custody SDS | 1.0.2 |
| SUB-SDS-RES | Resolution SDS | 1.0.2 |
| SUB-SDS-READ | Market Read Model SDS | 1.0.2 |
| SUB-SDS-NTF | Notification SDS | 1.0.2 |
| PAC-CPM-001 | Product Acceptance Criteria | 1.0.2 |

# 1. Introduction

This specification defines how each baselined subsystem requirement is verified. Execution is a later gate. Every case below is Not Executed.

# 2. Test Objectives

Show that the design in the SDS set satisfies the subsystem SRS, including the failure cases the SRS names.

# 3. Test Scope

## 3.1 In Scope

The 108 requirements in the eight subsystem SRS documents at the versions baselined by G4-CPM-001 1.6.0, including Trading SRS 1.0.2, Resolution SRS 1.0.2, Market Read Model SRS 1.0.1, and Notification SRS 1.0.1.

## 3.2 Out of Scope

Product scenarios that are not allocated to a subsystem requirement. Performance numbers other than the fill budget and the grid rule already in the SRS. A penetration test beyond the cases tied to SEC-CPM-001.

# 4. Test Strategy

## 4.1 Unit Testing

Domain functions: `require_buy`, `machine::apply`, `region_blocked`, `jwtCannotSpend`, `recovery_rate` only on the publication path, journal append.

## 4.2 Component Testing

One instruction or one HTTP route with its accounts or tables.

## 4.3 Subsystem Testing

A subsystem SRS requirement against its SDS algorithm, with neighboring subsystems stubbed at the ICD boundary.

## 4.4 Integration Testing

IX-006 with IX-007, IX-008 with IX-009, IX-021 with IX-022, IX-025 with no vault movement.

## 4.5 System Testing

A path that crosses the gateway, the chain, and the projection, and checks that a projection is not a receipt.

## 4.6 Acceptance Testing

Where a requirement names a PAC scenario, that scenario is the acceptance evidence. This document does not execute it.

# 5. Test Environment

Local or devnet chain, PostgreSQL for catalog and projections, the web issuer, the gateway, and a shared notification directory. `CPM_ENV` is set per case when the case names production or local. The USDC mint is the mint the build under test uses.

# 6. Test Data

Each case in §7 names its own values. Shared identities, when a case uses them, are: wallet public key 32 bytes of 0x01, reviewer public key 32 bytes of 0x09 on REVIEWER_PUBKEYS, deployed keeper public key 32 bytes of 0x07 stored as Protocol.keeper, and one market id hash of 32 bytes of 0x03. A refund position uses cost_paid 100. The underfunded revenue figure in that case is 50. Secrets are not committed in the case results.

# 7. Test Cases

### TC-ACC-FR-001: ACC-SRS-FR-001

**Related Requirement:** ACC-SRS-FR-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A wallet that can sign is available.

**Test Data:**

Wallet public key is 32 bytes of 0x01. Nonce text is nonce-ACC-SRS-FR-001. Cookie name is cpm_jwt and purpose is query.

**Execution Steps:**

1. Connect the wallet.
2. Inspect issuer storage for a username or password row.

**Expected Results:**

The identity is that public key. No password account exists.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-ACC-FR-002: ACC-SRS-FR-002

**Related Requirement:** ACC-SRS-FR-002

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A challenge nonce exists for the address.

**Test Data:**

Wallet public key is 32 bytes of 0x02. Nonce text is nonce-ACC-SRS-FR-002. Cookie name is cpm_jwt and purpose is query.

**Execution Steps:**

1. Submit a valid SIWS signature.
2. Submit an invalid signature on a fresh nonce.

**Expected Results:**

The valid signature sets cpm_jwt with purpose query. The invalid signature sets no cookie.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-ACC-FR-003: ACC-SRS-FR-003

**Related Requirement:** ACC-SRS-FR-003

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A query cookie is set and a trading session exists on chain.

**Test Data:**

Wallet public key is 32 bytes of 0x03. Nonce text is nonce-ACC-SRS-FR-003. Cookie name is cpm_jwt and purpose is query.

**Execution Steps:**

1. POST /api/siws/logout.
2. Read the session account.

**Expected Results:**

The cookie is gone. The session account is unchanged.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-ACC-FR-004: ACC-SRS-FR-004

**Related Requirement:** ACC-SRS-FR-004

**Test Type:** Functional

**Priority:** High

**Preconditions:**

An application body is ready.

**Test Data:**

Wallet public key is 32 bytes of 0x04. Nonce text is nonce-ACC-SRS-FR-004. Cookie name is cpm_jwt and purpose is query.

**Execution Steps:**

1. Submit the application with the wallet public key.
2. Inspect the stored row.

**Expected Results:**

The row stores the public key. It does not store the JWT.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-ACC-IF-001: ACC-SRS-IF-001

**Related Requirement:** ACC-SRS-IF-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

The web issuer is running.

**Test Data:**

Wallet public key is 32 bytes of 0x01. Nonce text is nonce-ACC-SRS-IF-001. Cookie name is cpm_jwt and purpose is query.

**Execution Steps:**

1. POST /api/siws/challenge.
2. POST /api/siws/verify with the signed message.

**Expected Results:**

A nonce is issued and a valid signature returns the query cookie.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-ACC-IF-002: ACC-SRS-IF-002

**Related Requirement:** ACC-SRS-IF-002

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A query cookie is set.

**Test Data:**

Wallet public key is 32 bytes of 0x02. Nonce text is nonce-ACC-SRS-IF-002. Cookie name is cpm_jwt and purpose is query.

**Execution Steps:**

1. POST /api/siws/logout.

**Expected Results:**

The cookie is cleared and no chain transaction is submitted.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-ACC-NFR-001: ACC-SRS-NFR-001

**Related Requirement:** ACC-SRS-NFR-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A query cookie exists.

**Test Data:**

Wallet public key is 32 bytes of 0x01. Nonce text is nonce-ACC-SRS-NFR-001. Cookie name is cpm_jwt and purpose is query.

**Execution Steps:**

1. Call a vault or market instruction with the cookie and without a chain signature.
2. POST /v1/submit with the cookie and no signed transaction.

**Expected Results:**

No balance and no book changes. The gateway rejects the unsigned body.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CAT-FR-001: CAT-SRS-FR-001

**Related Requirement:** CAT-SRS-FR-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

No matching event key is pending.

**Test Data:**

Application id is 1. Canonical title is Event CAT-SRS-FR-001. Reviewer public key is 32 bytes of 0x09 and is on REVIEWER_PUBKEYS. Country header is US. Comment body is note-CAT-SRS-FR-001.

**Execution Steps:**

1. POST an application.
2. Read markets.

**Expected Results:**

Status is pending. No market account exists.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CAT-FR-002: CAT-SRS-FR-002

**Related Requirement:** CAT-SRS-FR-002

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A pending application and an allowlisted reviewer.

**Test Data:**

Application id is 2. Canonical title is Event CAT-SRS-FR-002. Reviewer public key is 32 bytes of 0x09 and is on REVIEWER_PUBKEYS. Country header is US. Comment body is note-CAT-SRS-FR-002.

**Execution Steps:**

1. POST approve.
2. Inspect chain accounts.

**Expected Results:**

Status is approved and a review log row exists. No market account is created by this call.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CAT-FR-003: CAT-SRS-FR-003

**Related Requirement:** CAT-SRS-FR-003

**Test Type:** Functional

**Priority:** High

**Preconditions:**

An application is pending.

**Test Data:**

Application id is 3. Canonical title is Event CAT-SRS-FR-003. Reviewer public key is 32 bytes of 0x09 and is on REVIEWER_PUBKEYS. Country header is US. Comment body is note-CAT-SRS-FR-003.

**Execution Steps:**

1. POST the same family, title, and event again.

**Expected Results:**

No second pending row. The response is the duplicate outcome.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CAT-FR-004: CAT-SRS-FR-004

**Related Requirement:** CAT-SRS-FR-004

**Test Type:** Functional

**Priority:** High

**Preconditions:**

An approved application carries family and grid.

**Test Data:**

Application id is 4. Canonical title is Event CAT-SRS-FR-004. Reviewer public key is 32 bytes of 0x09 and is on REVIEWER_PUBKEYS. Country header is US. Comment body is note-CAT-SRS-FR-004.

**Execution Steps:**

1. Read compose_json.
2. Compare with the later signed create.

**Expected Results:**

Family and grid stay on the application until IX-004. The catalog row does not open the book.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CAT-FR-005: CAT-SRS-FR-005

**Related Requirement:** CAT-SRS-FR-005

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A listing has a non-empty block list.

**Test Data:**

Application id is 5. Canonical title is Event CAT-SRS-FR-005. Reviewer public key is 32 bytes of 0x09 and is on REVIEWER_PUBKEYS. Country header is US. Comment body is note-CAT-SRS-FR-005.

**Execution Steps:**

1. Read with an empty block list.
2. Read with a listed country.
3. Read with no country and GEOIP_FAIL_CLOSED=1.
4. Read with no country and the switch off.

**Expected Results:**

Empty list hides nobody. A listed country is hidden. Unknown with the switch on is hidden. Unknown with the switch off is shown.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CAT-FR-006: CAT-SRS-FR-006

**Related Requirement:** CAT-SRS-FR-006

**Test Type:** Functional

**Priority:** High

**Preconditions:**

The market id is in the projection.

**Test Data:**

Application id is 6. Canonical title is Event CAT-SRS-FR-006. Reviewer public key is 32 bytes of 0x09 and is on REVIEWER_PUBKEYS. Country header is US. Comment body is note-CAT-SRS-FR-006.

**Execution Steps:**

1. POST two comments.
2. Read the rows.

**Expected Results:**

Two comment rows. Neither has a balance.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CAT-FR-007: CAT-SRS-FR-007

**Related Requirement:** CAT-SRS-FR-007

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A listing is stored after open.

**Test Data:**

Application id is 7. Canonical title is Event CAT-SRS-FR-007. Reviewer public key is 32 bytes of 0x09 and is on REVIEWER_PUBKEYS. Country header is US. Comment body is note-CAT-SRS-FR-007.

**Execution Steps:**

1. Read title, event, and description.
2. Attempt to change English.

**Expected Results:**

The stored English is the identity. It is not replaced.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CAT-FR-008: CAT-SRS-FR-008

**Related Requirement:** CAT-SRS-FR-008

**Test Type:** Functional

**Priority:** High

**Preconditions:**

Staging environment. The application is not approved.

**Test Data:**

Application id is 8. Canonical title is Event CAT-SRS-FR-008. Reviewer public key is 32 bytes of 0x09 and is on REVIEWER_PUBKEYS. Country header is US. Comment body is note-CAT-SRS-FR-008.

**Execution Steps:**

1. POST /v1/compose for a create op.
2. Repeat after approval, still unsigned.

**Expected Results:**

The unapproved create is refused. The approved compose returns bytes and does not itself open the market.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CAT-FR-009: CAT-SRS-FR-009

**Related Requirement:** CAT-SRS-FR-009

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A description names an external fact.

**Test Data:**

Application id is 9. Canonical title is Event CAT-SRS-FR-009. Reviewer public key is 32 bytes of 0x09 and is on REVIEWER_PUBKEYS. Country header is US. Comment body is note-CAT-SRS-FR-009.

**Execution Steps:**

1. Open a resolution case for that market.
2. Read the case fields.

**Expected Results:**

The description is not a case field and does not set the outcome.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CAT-FR-010: CAT-SRS-FR-010

**Related Requirement:** CAT-SRS-FR-010

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A listing has i18n_json and image_id.

**Test Data:**

Application id is 10. Canonical title is Event CAT-SRS-FR-010. Reviewer public key is 32 bytes of 0x09 and is on REVIEWER_PUBKEYS. Country header is US. Comment body is note-CAT-SRS-FR-010.

**Execution Steps:**

1. Read the card.
2. Read the market account.

**Expected Results:**

Locale and cover appear only as display. They are not on the market account.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CAT-IF-001: CAT-SRS-IF-001

**Related Requirement:** CAT-SRS-IF-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

Catalog HTTP is up.

**Test Data:**

Application id is 1. Canonical title is Event CAT-SRS-IF-001. Reviewer public key is 32 bytes of 0x09 and is on REVIEWER_PUBKEYS. Country header is US. Comment body is note-CAT-SRS-IF-001.

**Execution Steps:**

1. POST /v1/listings/applications.

**Expected Results:**

A pending application is stored.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CAT-IF-002: CAT-SRS-IF-002

**Related Requirement:** CAT-SRS-IF-002

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A pending application and an allowlisted reviewer.

**Test Data:**

Application id is 2. Canonical title is Event CAT-SRS-IF-002. Reviewer public key is 32 bytes of 0x09 and is on REVIEWER_PUBKEYS. Country header is US. Comment body is note-CAT-SRS-IF-002.

**Execution Steps:**

1. POST /v1/review.

**Expected Results:**

The status and the log row update. No chain transaction is sent.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CAT-IF-003: CAT-SRS-IF-003

**Related Requirement:** CAT-SRS-IF-003

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A listing with a block list.

**Test Data:**

Application id is 3. Canonical title is Event CAT-SRS-IF-003. Reviewer public key is 32 bytes of 0x09 and is on REVIEWER_PUBKEYS. Country header is US. Comment body is note-CAT-SRS-IF-003.

**Execution Steps:**

1. GET the listing with a country header.

**Expected Results:**

The hide decision follows ALG-CAT-003.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CAT-IF-004: CAT-SRS-IF-004

**Related Requirement:** CAT-SRS-IF-004

**Test Type:** Functional

**Priority:** High

**Preconditions:**

The market id is indexed.

**Test Data:**

Application id is 4. Canonical title is Event CAT-SRS-IF-004. Reviewer public key is 32 bytes of 0x09 and is on REVIEWER_PUBKEYS. Country header is US. Comment body is note-CAT-SRS-IF-004.

**Execution Steps:**

1. POST /v1/markets/{market}/comments.

**Expected Results:**

A comment row is stored.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CAT-NFR-001: CAT-SRS-NFR-001

**Related Requirement:** CAT-SRS-NFR-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

CPM_ENV=production and REVIEWER_PUBKEYS is empty.

**Test Data:**

Application id is 1. Canonical title is Event CAT-SRS-NFR-001. Reviewer public key is 32 bytes of 0x09 and is on REVIEWER_PUBKEYS. Country header is US. Comment body is note-CAT-SRS-NFR-001.

**Execution Steps:**

1. POST /v1/review with any public key.

**Expected Results:**

The review is refused.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-TRD-FR-001: TRD-SRS-FR-001

**Related Requirement:** TRD-SRS-FR-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A wallet and a market in trading.

**Test Data:**

Market id hash is 32 bytes of 0x03. Owner public key is 32 bytes of 0x01. Share quantity is 1. Nonce is 1. close_ts is 1900000000. Family byte is 1.

**Execution Steps:**

1. Open a session.
2. Submit a buy within budget.
3. Submit a withdraw with the session.
4. Revoke.
5. Submit another session buy.

**Expected Results:**

The in-budget buy can receipt. Withdraw, create, and checkpoint with the session fail. After revoke, session buys fail. Disconnect of the query cookie does not revoke the session.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-TRD-FR-002: TRD-SRS-FR-002

**Related Requirement:** TRD-SRS-FR-002

**Test Type:** Functional

**Priority:** High

**Preconditions:**

An approved application.

**Test Data:**

Market id hash is 32 bytes of 0x03. Owner public key is 32 bytes of 0x01. Share quantity is 1. Nonce is 2. close_ts is 1900000000. Family byte is 1.

**Execution Steps:**

1. Sign the family create.

**Expected Results:**

A market account exists with that family and prior.

**Actual Results:**

On 2026-12-06, `g7_tc_trd_fr_002_and_if_002_reviewer_signs_family_create` signed one transaction that submitted `CreateGaussianMarket` and `OpenBook`. The market account existed. Family was Gaussian, status was Trading, and a prior shard was non-zero. `fee_bps` on the account was 30 and `committee_bond` was 1. The account id was `ids::interval` for the submitted topic and tag. A raw id of 32 bytes of `0x03` was refused with IdMismatch 6000 and left no account.

**Status:** Passed

**Evidence:**

`cargo test -p settle-flow --offline --test g7_family_create`, exit 0, 2026-12-06. Log: `CreateGaussianMarket` success, `OpenBook` success, then IdMismatch 6000.

**Notes:**

The case fixture of 32 bytes of `0x03` is not a legal interval id. The instruction refused it. The account that was created uses `ids::interval`.

### TC-TRD-FR-003: TRD-SRS-FR-003

**Related Requirement:** TRD-SRS-FR-003

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A live market.

**Test Data:**

Market id hash is 32 bytes of 0x03. Owner public key is 32 bytes of 0x01. Share quantity is 1. Nonce is 3. close_ts is 1900000000. Family byte is 1.

**Execution Steps:**

1. Submit a buy that names a different family.
2. Read family before and after commit_book.

**Expected Results:**

Family is unchanged.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-TRD-FR-004: TRD-SRS-FR-004

**Related Requirement:** TRD-SRS-FR-004

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A market with a known density.

**Test Data:**

Market id hash is 32 bytes of 0x03. Owner public key is 32 bytes of 0x01. Share quantity is 1. Nonce is 4. close_ts is 1900000000. Family byte is 1.

**Execution Steps:**

1. Buy a set.
2. Read the density.

**Expected Results:**

The density includes the fill. The rule used is the baselined business rule, not a second formula in this test.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-TRD-FR-005: TRD-SRS-FR-005

**Related Requirement:** TRD-SRS-FR-005

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A market in trading before close.

**Test Data:**

Market id hash is 32 bytes of 0x03. Owner public key is 32 bytes of 0x01. Share quantity is 1. Nonce is 5. close_ts is 1900000000. Family byte is 1.

**Execution Steps:**

1. Buy one whole share of a named set.

**Expected Results:**

The position records that set and the cost paid. Face of an ordinary hitting share stays the baselined face rule.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-TRD-FR-006: TRD-SRS-FR-006

**Related Requirement:** TRD-SRS-FR-006

**Test Type:** Functional

**Priority:** High

**Preconditions:**

One fill of a set has already receipted.

**Test Data:**

Market id hash is 32 bytes of 0x03. Owner public key is 32 bytes of 0x01. Share quantity is 1. Nonce is 6. close_ts is 1900000000. Family byte is 1.

**Execution Steps:**

1. Buy the same set again and compare the cost.

**Expected Results:**

The second cost is at least the first.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-TRD-FR-007: TRD-SRS-FR-007

**Related Requirement:** TRD-SRS-FR-007

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A position exists.

**Test Data:**

Market id hash is 32 bytes of 0x03. Owner public key is 32 bytes of 0x01. Share quantity is 1. Nonce is 7. close_ts is 1900000000. Family byte is 1.

**Execution Steps:**

1. Submit sell_set.
2. Read the position, the nonce, and the vault.

**Expected Results:**

The error is SellsClosed. Position, nonce, and vault are unchanged.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-TRD-FR-008: TRD-SRS-FR-008

**Related Requirement:** TRD-SRS-FR-008

**Test Type:** Functional

**Priority:** High

**Preconditions:**

Now is at or after close_ts.

**Test Data:**

Market id hash is 32 bytes of 0x03. Owner public key is 32 bytes of 0x01. Share quantity is 1. Nonce is 8. close_ts is 1900000000. Family byte is 1.

**Execution Steps:**

1. Submit a buy.
2. Record whether a keeper transaction succeeded.

**Expected Results:**

The buy fails and density is unchanged. Keeper success is not required for the rejection.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-TRD-FR-009: TRD-SRS-FR-009

**Related Requirement:** TRD-SRS-FR-009

**Test Type:** Functional

**Priority:** High

**Preconditions:**

Theoretical maximum liability is large and the payer can pay.

**Test Data:**

Market id hash is 32 bytes of 0x03. Owner public key is 32 bytes of 0x01. Share quantity is 1. Nonce is 9. close_ts is 1900000000. Family byte is 1.

**Execution Steps:**

1. Submit the buy.

**Expected Results:**

The buy is not rejected for that liability.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-TRD-FR-010: TRD-SRS-FR-010

**Related Requirement:** TRD-SRS-FR-010

**Test Type:** Functional

**Priority:** High

**Preconditions:**

The gateway has no key file.

**Test Data:**

Market id hash is 32 bytes of 0x03. Owner public key is 32 bytes of 0x01. Share quantity is 1. Nonce is 10. close_ts is 1900000000. Family byte is 1.

**Execution Steps:**

1. Submit a signed buy.
2. Crash one trading node after the receipt.
3. Read the receipt and commit_ts.

**Expected Results:**

A confirmed receipt exists. The fill does not wait for commit_ts. Health reports holds_keys false.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-TRD-FR-011: TRD-SRS-FR-011

**Related Requirement:** TRD-SRS-FR-011

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A confirmed receipt exists.

**Test Data:**

Market id hash is 32 bytes of 0x03. Owner public key is 32 bytes of 0x01. Share quantity is 1. Nonce is 11. close_ts is 1900000000. Family byte is 1.

**Execution Steps:**

1. GET /v1/receipt without a query cookie.

**Expected Results:**

The receipt is returned.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-TRD-FR-012: TRD-SRS-FR-012

**Related Requirement:** TRD-SRS-FR-012

**Test Type:** Functional

**Priority:** High

**Preconditions:**

One market.

**Test Data:**

Market id hash is 32 bytes of 0x03. Owner public key is 32 bytes of 0x01. Share quantity is 1. Nonce is 12. close_ts is 1900000000. Family byte is 1.

**Execution Steps:**

1. Read the market account and its grid.

**Expected Results:**

One density is stored for that market.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-TRD-FR-013: TRD-SRS-FR-013

**Related Requirement:** TRD-SRS-FR-013

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A buy names a mask or a Skellam ticket.

**Test Data:**

Market id hash is 32 bytes of 0x03. Owner public key is 32 bytes of 0x01. Share quantity is 1. Nonce is 13. close_ts is 1900000000. Family byte is 1.

**Execution Steps:**

1. Read the position.

**Expected Results:**

The position stores that set and not a different one.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-TRD-FR-014: TRD-SRS-FR-014

**Related Requirement:** TRD-SRS-FR-014

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A coverage figure is on the projection.

**Test Data:**

Market id hash is 32 bytes of 0x03. Owner public key is 32 bytes of 0x01. Share quantity is 1. Nonce is 14. close_ts is 1900000000. Family byte is 1.

**Execution Steps:**

1. Inspect buy accounts.

**Expected Results:**

Coverage is not an input account of the buy.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-TRD-FR-015: TRD-SRS-FR-015

**Related Requirement:** TRD-SRS-FR-015

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A delegated book and the deployed keeper key. A second key that is the market creator or a committee member and is not the keeper.

**Test Data:**

Market.delegated is true. Protocol.keeper is 32 bytes of 0x07. The market creator is 32 bytes of 0x01. A live committee member is 32 bytes of 0x02. trades_root is 32 bytes of 0x09. No session account is on the instruction.

**Execution Steps:**

1. Submit commit_book with the keeper key.
2. Submit it for a book that is not delegated.
3. Submit it with a session.
4. Submit it with the creator or member key that is not the keeper.
5. Read positions and the vault.

**Expected Results:**

The keeper signature records trades_root and commit_ts. The other three submissions fail and record nothing. Positions and USDC are unchanged in all four.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case. The instruction accepts Protocol.keeper and refuses the creator and the committee member.

### TC-TRD-IF-001: TRD-SRS-IF-001

**Related Requirement:** TRD-SRS-IF-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A wallet.

**Test Data:**

Market id hash is 32 bytes of 0x03. Owner public key is 32 bytes of 0x01. Share quantity is 1. Nonce is 1. close_ts is 1900000000. Family byte is 1.

**Execution Steps:**

1. Open, renew, and revoke a session.

**Expected Results:**

The session account follows those commands and allows buys only.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-TRD-IF-002: TRD-SRS-IF-002

**Related Requirement:** TRD-SRS-IF-002

**Test Type:** Functional

**Priority:** High

**Preconditions:**

Approved parameters.

**Test Data:**

Market id hash is 32 bytes of 0x03. Owner public key is 32 bytes of 0x01. Share quantity is 1. Nonce is 2. close_ts is 1900000000. Family byte is 1.

**Execution Steps:**

1. Submit the family create instruction.

**Expected Results:**

The market account matches the translated parameters. Application status names are absent.

**Actual Results:**

The same signed transaction as TC-TRD-FR-002 submitted `CreateGaussianMarket`. The stored `fee_bps` was 30 and `committee_bond` was 1, which are the protocol values, not the applicant values 999 and 9. The account bytes did not contain `approved`, `rejected`, `pending_review`, or `duplicate`.

**Status:** Passed

**Evidence:**

`cargo test -p settle-flow --offline --test g7_family_create`, exit 0, 2026-12-06. Same log as TC-TRD-FR-002.

**Notes:**

Application status names were checked on the market account bytes after the instruction returned success.

### TC-TRD-IF-003: TRD-SRS-IF-003

**Related Requirement:** TRD-SRS-IF-003

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A signed buy.

**Test Data:**

Market id hash is 32 bytes of 0x03. Owner public key is 32 bytes of 0x01. Share quantity is 1. Nonce is 3. close_ts is 1900000000. Family byte is 1.

**Execution Steps:**

1. POST /v1/submit.

**Expected Results:**

The gateway forwards the bytes and stores a receipt or an error. It does not reprice.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-TRD-IF-004: TRD-SRS-IF-004

**Related Requirement:** TRD-SRS-IF-004

**Test Type:** Functional

**Priority:** High

**Preconditions:**

Any market.

**Test Data:**

Market id hash is 32 bytes of 0x03. Owner public key is 32 bytes of 0x01. Share quantity is 1. Nonce is 4. close_ts is 1900000000. Family byte is 1.

**Execution Steps:**

1. Submit sell_set and sell_skellam_set.

**Expected Results:**

Both return SellsClosed and write nothing.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-TRD-IF-005: TRD-SRS-IF-005

**Related Requirement:** TRD-SRS-IF-005

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A stored receipt.

**Test Data:**

Market id hash is 32 bytes of 0x03. Owner public key is 32 bytes of 0x01. Share quantity is 1. Nonce is 5. close_ts is 1900000000. Family byte is 1.

**Execution Steps:**

1. GET /v1/receipt.

**Expected Results:**

The stored receipt is returned and is not a checkpoint.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-TRD-IF-006: TRD-SRS-IF-006

**Related Requirement:** TRD-SRS-IF-006

**Test Type:** Functional

**Priority:** High

**Preconditions:**

Keeper CLI and a delegated market.

**Test Data:**

Same accounts as TC-TRD-FR-015. The signer under test is Protocol.keeper, then the creator, then the committee member.

**Execution Steps:**

1. Run the keeper checkpoint.
2. Inspect the operations HTTP routes.

**Expected Results:**

commit_book is submitted by the CLI. No operations route submits it.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-TRD-NFR-001: TRD-SRS-NFR-001

**Related Requirement:** TRD-SRS-NFR-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A fast-path buy, excluding the person's network outside the path.

**Test Data:**

Market id hash is 32 bytes of 0x03. Owner public key is 32 bytes of 0x01. Share quantity is 1. Nonce is 1. close_ts is 1900000000. Family byte is 1.

**Execution Steps:**

1. Measure the fill path.
2. Measure commit_book separately.

**Expected Results:**

The fill class is the 10 ms budget. The checkpoint is outside that budget.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-TRD-NFR-002: TRD-SRS-NFR-002

**Related Requirement:** TRD-SRS-NFR-002

**Test Type:** Functional

**Priority:** High

**Preconditions:**

Interval create with n omitted, and with n of 8, 256, 512, and 1024.

**Test Data:**

create_gaussian and create_lognormal. milli is false. One call omits n. One call sets n to 8. One call sets n to 31. One call sets n to 256. One call sets n to 512. One call sets n to 1024. interval_bounds uses the same n values.

**Execution Steps:**

1. Build each create.
2. Inspect the transaction.

**Expected Results:**

Omitted n builds 256. n below 32 is rejected. 512 and 1024 are accepted. 8 is not produced as a default.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case. The builder defaults an omitted n to 256 and rejects n below 32.

### TC-RSK-FR-001: RSK-SRS-FR-001

**Related Requirement:** RSK-SRS-FR-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A trading market exists.

**Test Data:**

Market id hash is 32 bytes of 0x03. LP public key is 32 bytes of 0x04. Quote capacity is 40 minor units. Premium is 4. close_ts is 1900000000.

**Execution Steps:**

1. Submit open_book with that market account.

**Expected Results:**

One pool is bound to that market. Listing text is not stored.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-RSK-FR-002: RSK-SRS-FR-002

**Related Requirement:** RSK-SRS-FR-002

**Test Type:** Functional

**Priority:** High

**Preconditions:**

The pool is open and the clock is before close.

**Test Data:**

Market id hash is 32 bytes of 0x03. LP public key is 32 bytes of 0x04. Quote capacity is 40 minor units. Premium is 4. close_ts is 1900000000.

**Execution Steps:**

1. Submit a quote with valid size and premium.

**Expected Results:**

The quote is stored and collateral is locked.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-RSK-FR-003: RSK-SRS-FR-003

**Related Requirement:** RSK-SRS-FR-003

**Test Type:** Functional

**Priority:** High

**Preconditions:**

Several quotes have different premiums.

**Test Data:**

Market id hash is 32 bytes of 0x03. LP public key is 32 bytes of 0x04. Quote capacity is 40 minor units. Premium is 4. close_ts is 1900000000.

**Execution Steps:**

1. Read rank order.
2. Submit a valid quote that would rank last.

**Expected Results:**

The new quote still joins.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-RSK-FR-004: RSK-SRS-FR-004

**Related Requirement:** RSK-SRS-FR-004

**Test Type:** Functional

**Priority:** High

**Preconditions:**

64 live quotes.

**Test Data:**

Market id hash is 32 bytes of 0x03. LP public key is 32 bytes of 0x04. Quote capacity is 40 minor units. Premium is 4. close_ts is 1900000000.

**Execution Steps:**

1. Submit another quote.

**Expected Results:**

BookFull. No new lock.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-RSK-FR-005: RSK-SRS-FR-005

**Related Requirement:** RSK-SRS-FR-005

**Test Type:** Functional

**Priority:** High

**Preconditions:**

Two markets.

**Test Data:**

Market id hash is 32 bytes of 0x03. LP public key is 32 bytes of 0x04. Quote capacity is 40 minor units. Premium is 4. close_ts is 1900000000.

**Execution Steps:**

1. Lock a quote on market A.
2. Read the vault and market B.

**Expected Results:**

The lock is not available as collateral for market B.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-RSK-FR-006: RSK-SRS-FR-006

**Related Requirement:** RSK-SRS-FR-006

**Test Type:** Functional

**Priority:** High

**Preconditions:**

now is at or after close_ts or risk_lock_ts.

**Test Data:**

Market id hash is 32 bytes of 0x03. LP public key is 32 bytes of 0x04. Quote capacity is 40 minor units. Premium is 4. close_ts is 1900000000.

**Execution Steps:**

1. Submit a quote.

**Expected Results:**

Locked. No reserve.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-RSK-FR-007: RSK-SRS-FR-007

**Related Requirement:** RSK-SRS-FR-007

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A coverage figure is displayed.

**Test Data:**

Market id hash is 32 bytes of 0x03. LP public key is 32 bytes of 0x04. Quote capacity is 40 minor units. Premium is 4. close_ts is 1900000000.

**Execution Steps:**

1. Inspect quote accounts.

**Expected Results:**

Coverage is not an input.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-RSK-IF-001: RSK-SRS-IF-001

**Related Requirement:** RSK-SRS-IF-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A trading market.

**Test Data:**

Market id hash is 32 bytes of 0x03. LP public key is 32 bytes of 0x04. Quote capacity is 40 minor units. Premium is 4. close_ts is 1900000000.

**Execution Steps:**

1. Call open_book.

**Expected Results:**

The book opens or the instruction errors. No second book is created.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-RSK-IF-002: RSK-SRS-IF-002

**Related Requirement:** RSK-SRS-IF-002

**Test Type:** Functional

**Priority:** High

**Preconditions:**

An open pool.

**Test Data:**

Market id hash is 32 bytes of 0x03. LP public key is 32 bytes of 0x04. Quote capacity is 40 minor units. Premium is 4. close_ts is 1900000000.

**Execution Steps:**

1. Call quote.

**Expected Results:**

One signature creates at most one quote.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-RSK-NFR-001: RSK-SRS-NFR-001

**Related Requirement:** RSK-SRS-NFR-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A quote transaction.

**Test Data:**

Market id hash is 32 bytes of 0x03. LP public key is 32 bytes of 0x04. Quote capacity is 40 minor units. Premium is 4. close_ts is 1900000000.

**Execution Steps:**

1. Confirm it is a settlement-chain transaction.
2. Compare with the fill budget.

**Expected Results:**

The quote is outside the 10 ms fill budget.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CUS-FR-001: CUS-SRS-FR-001

**Related Requirement:** CUS-SRS-FR-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

USDC and an owner signature.

**Test Data:**

Owner public key is 32 bytes of 0x01. Mint is the build USDC mint. Deposit amount is 50 minor units. Position cost_paid is 12.

**Execution Steps:**

1. Deposit.
2. Withdraw available.
3. Withdraw more than available.

**Expected Results:**

Available moves by the deposit and the withdraw. The excess withdraw fails.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CUS-FR-002: CUS-SRS-FR-002

**Related Requirement:** CUS-SRS-FR-002

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A payable buy.

**Test Data:**

Owner public key is 32 bytes of 0x01. Mint is the build USDC mint. Deposit amount is 50 minor units. Position cost_paid is 12.

**Execution Steps:**

1. Complete the buy.
2. Read the payer vault.

**Expected Results:**

Available or trade-pending decreases by the cost and the fee. Custody does not reprice.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CUS-FR-003: CUS-SRS-FR-003

**Related Requirement:** CUS-SRS-FR-003

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A valid quote.

**Test Data:**

Owner public key is 32 bytes of 0x01. Mint is the build USDC mint. Deposit amount is 50 minor units. Position cost_paid is 12.

**Execution Steps:**

1. Lock capacity.
2. Read reserved.

**Expected Results:**

Reserved increases by the capacity for that market.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CUS-FR-004: CUS-SRS-FR-004

**Related Requirement:** CUS-SRS-FR-004

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A committee member and a bond amount from the protocol.

**Test Data:**

Owner public key is 32 bytes of 0x01. Mint is the build USDC mint. Deposit amount is 50 minor units. Position cost_paid is 12.

**Execution Steps:**

1. Lock a bond.
2. Read the bond bucket.

**Expected Results:**

The bond is locked on that member. Slash and release follow the baselined bond rule.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CUS-FR-005: CUS-SRS-FR-005

**Related Requirement:** CUS-SRS-FR-005

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A finalized case that is not a refund, and an idle synced board.

**Test Data:**

Owner public key is 32 bytes of 0x01. Mint is the build USDC mint. Deposit amount is 50 minor units. Position cost_paid is 12.

**Execution Steps:**

1. Call begin_settle.
2. Pay two winning positions.

**Expected Results:**

One rho_raw is stored. Both payouts use that stored field. Neither payout calls recovery_rate again.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CUS-FR-006: CUS-SRS-FR-006

**Related Requirement:** CUS-SRS-FR-006

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A void or explicit-failure case and a position with cost paid.

**Test Data:**

Voided case, refunds_due true, market status void, board idle and synced. Position cost_paid is 100 minor units. Trading revenue is 50. Cost basis is 100. rho_raw starts at 0. The credit is 100. recovery_rate is not called.

**Execution Steps:**

1. Run the refund path.
2. Read rho_raw and the payer available.

**Expected Results:**

Available increases by cost paid. recovery_rate is not called. rho_raw is not written as a winner rate.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case. compute_refund does not write rho_raw. refund_position credits cost_paid.

### TC-CUS-FR-007: CUS-SRS-FR-007

**Related Requirement:** CUS-SRS-FR-007

**Test Type:** Functional

**Priority:** High

**Preconditions:**

Fees have accrued and the board is in the refund phase after a void.

**Test Data:**

Owner public key is 32 bytes of 0x01. Mint is the build USDC mint. Deposit amount is 50 minor units. Position cost_paid is 12.

**Execution Steps:**

1. Claim as the platform.
2. Claim as another signer.
3. Read the tap and the cover pool.

**Expected Results:**

The platform receives the fees. The other signer is rejected. The tap and the cover pool are unchanged.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CUS-FR-008: CUS-SRS-FR-008

**Related Requirement:** CUS-SRS-FR-008

**Test Type:** Functional

**Priority:** High

**Preconditions:**

The published rate is 1 and the baselined surplus rule says surplus exists.

**Test Data:**

Owner public key is 32 bytes of 0x01. Mint is the build USDC mint. Deposit amount is 50 minor units. Position cost_paid is 12.

**Execution Steps:**

1. Run the surplus instructions.
2. Repeat for the same quote slot.

**Expected Results:**

Surplus moves only as that rule states. The same slot does not pay twice.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CUS-FR-009: CUS-SRS-FR-009

**Related Requirement:** CUS-SRS-FR-009

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A protocol tap maximum.

**Test Data:**

Owner public key is 32 bytes of 0x01. Mint is the build USDC mint. Deposit amount is 50 minor units. Position cost_paid is 12.

**Execution Steps:**

1. Set a cap above the maximum.
2. Set a cap within it.

**Expected Results:**

The oversized cap is TapCap. The legal cap is stored.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CUS-FR-010: CUS-SRS-FR-010

**Related Requirement:** CUS-SRS-FR-010

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A non-USDC mint and the USDC mint.

**Test Data:**

Owner public key is 32 bytes of 0x01. Mint is the build USDC mint. Deposit amount is 50 minor units. Position cost_paid is 12.

**Execution Steps:**

1. Deposit each.

**Expected Results:**

The non-USDC mint is WrongMint. USDC deposits.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CUS-FR-011: CUS-SRS-FR-011

**Related Requirement:** CUS-SRS-FR-011

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A published rate and a realized outcome.

**Test Data:**

Owner public key is 32 bytes of 0x01. Mint is the build USDC mint. Deposit amount is 50 minor units. Position cost_paid is 12.

**Execution Steps:**

1. Pay a position.
2. Compare the credit with theoretical maximum liability.

**Expected Results:**

The credit follows the stored rate and the realized face. It is not the theoretical maximum.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CUS-FR-012: CUS-SRS-FR-012

**Related Requirement:** CUS-SRS-FR-012

**Test Type:** Functional

**Priority:** High

**Preconditions:**

Locks on two markets for one wallet.

**Test Data:**

Owner public key is 32 bytes of 0x01. Mint is the build USDC mint. Deposit amount is 50 minor units. Position cost_paid is 12.

**Execution Steps:**

1. Read available and each lock.

**Expected Results:**

Market A's lock is not spendable as market B's balance.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CUS-FR-013: CUS-SRS-FR-013

**Related Requirement:** CUS-SRS-FR-013

**Test Type:** Functional

**Priority:** High

**Preconditions:**

The operations screen and a user vault.

**Test Data:**

Owner public key is 32 bytes of 0x01. Mint is the build USDC mint. Deposit amount is 50 minor units. Position cost_paid is 12.

**Execution Steps:**

1. Inspect operations routes for a withdraw submission.

**Expected Results:**

No operations route submits withdraw.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CUS-IF-001: CUS-SRS-IF-001

**Related Requirement:** CUS-SRS-IF-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

An owner and USDC.

**Test Data:**

Owner public key is 32 bytes of 0x01. Mint is the build USDC mint. Deposit amount is 50 minor units. Position cost_paid is 12.

**Execution Steps:**

1. Call deposit and withdraw.

**Expected Results:**

The owner signature is required and the buckets match ALG-CUS-001.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CUS-IF-002: CUS-SRS-IF-002

**Related Requirement:** CUS-SRS-IF-002

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A published rate or a refund decision.

**Test Data:**

Owner public key is 32 bytes of 0x01. Mint is the build USDC mint. Deposit amount is 50 minor units. Position cost_paid is 12.

**Execution Steps:**

1. Call the settlement instruction that matches the case.

**Expected Results:**

USDC moves only through that instruction. The client does not supply a rate.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CUS-IF-003: CUS-SRS-IF-003

**Related Requirement:** CUS-SRS-IF-003

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A platform key and accrued fees after void.

**Test Data:**

Owner public key is 32 bytes of 0x01. Mint is the build USDC mint. Deposit amount is 50 minor units. Position cost_paid is 12.

**Execution Steps:**

1. Call claim_fees.

**Expected Results:**

Fees move to the platform. The tap and the cover pool do not increase from this call.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CUS-IF-004: CUS-SRS-IF-004

**Related Requirement:** CUS-SRS-IF-004

**Test Type:** Functional

**Priority:** High

**Preconditions:**

Both mints.

**Test Data:**

Owner public key is 32 bytes of 0x01. Mint is the build USDC mint. Deposit amount is 50 minor units. Position cost_paid is 12.

**Execution Steps:**

1. Pass each mint into a funds instruction.

**Expected Results:**

Only USDC_MINT is accepted.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-CUS-NFR-001: CUS-SRS-NFR-001

**Related Requirement:** CUS-SRS-NFR-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A settlement instruction that is not the in-buy debit.

**Test Data:**

Owner public key is 32 bytes of 0x01. Mint is the build USDC mint. Deposit amount is 50 minor units. Position cost_paid is 12.

**Execution Steps:**

1. Classify the instruction against the fill budget.

**Expected Results:**

Publication, payout, refund, and fee claim are outside the 10 ms fill budget.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-RES-FR-001: RES-SRS-FR-001

**Related Requirement:** RES-SRS-FR-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

The report window is open and the signer is a member with a bond.

**Test Data:**

Market id hash is 32 bytes of 0x03. Committee member is 32 bytes of 0x02. Evidence bytes are the UTF-8 text evidence-RES-SRS-FR-001. Proposed outcome cell is 0.

**Execution Steps:**

1. Submit an outcome and an evidence hash.
2. Submit before the window.

**Expected Results:**

The in-window submit stores Proposed. The early submit does not.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-RES-FR-002: RES-SRS-FR-002

**Related Requirement:** RES-SRS-FR-002

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A proposed outcome.

**Test Data:**

Market id hash is 32 bytes of 0x03. Committee member is 32 bytes of 0x02. Evidence bytes are the UTF-8 text evidence-RES-SRS-FR-002. Proposed outcome cell is 0.

**Execution Steps:**

1. Challenge.
2. Vote below both thresholds until vote_end.
3. Finalize.

**Expected Results:**

The case reaches WaitingForPlatform, stored as Open with the deadline set to now. It is not Failed.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-RES-FR-003: RES-SRS-FR-003

**Related Requirement:** RES-SRS-FR-003

**Test Type:** Functional

**Priority:** High

**Preconditions:**

WaitingForPlatform and the platform key, inside the grace.

**Test Data:**

Market id hash is 32 bytes of 0x03. Committee member is 32 bytes of 0x02. Evidence bytes are the UTF-8 text evidence-RES-SRS-FR-003. Proposed outcome cell is 0.

**Execution Steps:**

1. Admin submit.
2. On a fresh case, admin void.
3. Repeat both with a committee key that is not the platform.

**Expected Results:**

The platform can write or void. The other key is NotAdmin. Bond handling follows the baselined bond rule.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-RES-FR-004: RES-SRS-FR-004

**Related Requirement:** RES-SRS-FR-004

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A finalized non-refund case.

**Test Data:**

Market id hash is 32 bytes of 0x03. Committee member is 32 bytes of 0x02. Evidence bytes are the UTF-8 text evidence-RES-SRS-FR-004. Proposed outcome cell is 0.

**Execution Steps:**

1. Run publication.
2. Attempt payout before publication.

**Expected Results:**

One rate is stored before any payout. Payout before that store pays nothing.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-RES-FR-005: RES-SRS-FR-005

**Related Requirement:** RES-SRS-FR-005

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A published rate.

**Test Data:**

Market id hash is 32 bytes of 0x03. Committee member is 32 bytes of 0x02. Evidence bytes are the UTF-8 text evidence-RES-SRS-FR-005. Proposed outcome cell is 0.

**Execution Steps:**

1. Pay two different winning tickets.

**Expected Results:**

Both use the same rho_raw. No per-ticket rate is stored.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-RES-FR-006: RES-SRS-FR-006

**Related Requirement:** RES-SRS-FR-006

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A void and an explicit failure.

**Test Data:**

Market id hash is 32 bytes of 0x03. Committee member is 32 bytes of 0x02. Evidence bytes are the UTF-8 text evidence-RES-SRS-FR-006. Proposed outcome cell is 0.

**Execution Steps:**

1. Read refunds_due and attempt publication.

**Expected Results:**

Publication is refused. The refund path is ALG-CUS-006.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-RES-FR-007: RES-SRS-FR-007

**Related Requirement:** RES-SRS-FR-007

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A finalized outcome.

**Test Data:**

Market id hash is 32 bytes of 0x03. Committee member is 32 bytes of 0x02. Evidence bytes are the UTF-8 text evidence-RES-SRS-FR-007. Proposed outcome cell is 0.

**Execution Steps:**

1. Read the liability input of publication.

**Expected Results:**

The figure is the realized liability used by that publication, not a comment and not a country header.

**Actual Results:**

On 2026-12-06, `g7_tc_res_fr_007_publication_reads_realized_liability_beside_comment_and_country` called `compute_begin`, which `begin_settle` calls. That function read `parse_grid_exposure` for the outcome cell and set `board.liability` to 13. The other cell was 1_000_000. The figure was neither `evidence-RES-SRS-FR-007` nor `cf-ipcountry: DE`.

**Status:** Passed

**Evidence:**

`cargo test -p vault --offline --lib g7_tc_res_fr_007`, exit 0, 2026-12-06.

**Notes:**

The test calls `compute_begin` directly. It does not submit a separate `begin_settle` transaction. `begin_settle` is the instruction that calls this function.

### TC-RES-FR-008: RES-SRS-FR-008

**Related Requirement:** RES-SRS-FR-008

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A comment and a country header exist.

**Test Data:**

Market id hash is 32 bytes of 0x03. Committee member is 32 bytes of 0x02. Evidence bytes are the UTF-8 text evidence-RES-SRS-FR-008. Proposed outcome cell is 0.

**Execution Steps:**

1. Read the case.
2. Upload evidence bytes.

**Expected Results:**

The case has neither the comment nor the country. The bytes are addressable by hash and are not the outcome.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-RES-IF-001: RES-SRS-IF-001

**Related Requirement:** RES-SRS-IF-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A member in the window.

**Test Data:**

Market id hash is 32 bytes of 0x03. Committee member is 32 bytes of 0x02. Evidence bytes are the UTF-8 text evidence-RES-SRS-IF-001. Proposed outcome cell is 0.

**Execution Steps:**

1. Call submit_result.

**Expected Results:**

The case stores the outcome and the hash, or errors with no write.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-RES-IF-002: RES-SRS-IF-002

**Related Requirement:** RES-SRS-IF-002

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A proposed case.

**Test Data:**

Market id hash is 32 bytes of 0x03. Committee member is 32 bytes of 0x02. Evidence bytes are the UTF-8 text evidence-RES-SRS-IF-002. Proposed outcome cell is 0.

**Execution Steps:**

1. Call challenge and vote.

**Expected Results:**

The case moves as ALG-RES-001. A second vote by the same member is rejected.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-RES-IF-003: RES-SRS-IF-003

**Related Requirement:** RES-SRS-IF-003

**Test Type:** Functional

**Priority:** High

**Preconditions:**

The platform key after the deadline.

**Test Data:**

Market id hash is 32 bytes of 0x03. Committee member is 32 bytes of 0x02. Evidence bytes are the UTF-8 text evidence-RES-SRS-IF-003. Proposed outcome cell is 0.

**Execution Steps:**

1. Call admin_submit_result and admin_void_resolution on the paths ALG-RES-001 allows.

**Expected Results:**

Only the platform signer changes the case.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-RES-IF-004: RES-SRS-IF-004

**Related Requirement:** RES-SRS-IF-004

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A finalized case and a voided case.

**Test Data:**

Market id hash is 32 bytes of 0x03. Committee member is 32 bytes of 0x02. Evidence bytes are the UTF-8 text evidence-RES-SRS-IF-004. Proposed outcome cell is 0.

**Execution Steps:**

1. Read the gate begin_settle uses.

**Expected Results:**

Only Finalized with refunds_due false passes.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-RES-NFR-001: RES-SRS-NFR-001

**Related Requirement:** RES-SRS-NFR-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A resolution instruction.

**Test Data:**

Market id hash is 32 bytes of 0x03. Committee member is 32 bytes of 0x02. Evidence bytes are the UTF-8 text evidence-RES-SRS-NFR-001. Proposed outcome cell is 0.

**Execution Steps:**

1. Classify it against the fill budget.

**Expected Results:**

It is outside the 10 ms fill budget.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-READ-FR-001: READ-SRS-FR-001

**Related Requirement:** READ-SRS-FR-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A projection with book and pool figures.

**Test Data:**

Market id is the text market-READ-SRS-FR-001. Projection slot is 1. Journal line seq is 1, nonce is 1, trades root is 32 bytes of 0x0b.

**Execution Steps:**

1. Read the coverage figure.
2. Inspect quote and buy instructions for that figure as an input.

**Expected Results:**

Coverage is displayed. It is not an admission or a fill input.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-READ-FR-002: READ-SRS-FR-002

**Related Requirement:** READ-SRS-FR-002

**Test Type:** Functional

**Priority:** High

**Preconditions:**

Positions and a case projection exist, with lag.

**Test Data:**

Market id is the text market-READ-SRS-FR-002. Projection slot is 2. Journal line seq is 2, nonce is 2, trades root is 32 bytes of 0x0b.

**Execution Steps:**

1. GET the portfolio and the resolution display.

**Expected Results:**

The rows are returned with lag. They are not receipts.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-READ-FR-003: READ-SRS-FR-003

**Related Requirement:** READ-SRS-FR-003

**Test Type:** Functional

**Priority:** High

**Preconditions:**

The operations route is up.

**Test Data:**

Market id is the text market-READ-SRS-FR-003. Projection slot is 3. Journal line seq is 3, nonce is 3, trades root is 32 bytes of 0x0b.

**Execution Steps:**

1. GET /v1/ops/status.
2. Search the response for a submit action.

**Expected Results:**

Figures include lag and the heartbeat. No close, checkpoint, or withdraw action is returned.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-READ-FR-004: READ-SRS-FR-004

**Related Requirement:** READ-SRS-FR-004

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A confirmed receipt and a journal directory.

**Test Data:**

Market id is the text market-READ-SRS-FR-004. Projection slot is 4. Journal line seq is 4, nonce is 4, trades root is 32 bytes of 0x0b.

**Execution Steps:**

1. Append the replay record.
2. Checkpoint the book.
3. Replay without waiting for the checkpoint.

**Expected Results:**

The file journal has the receipted fill. Replay does not require trades_root to match first. fill_journal is not the log that is replayed.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-READ-FR-005: READ-SRS-FR-005

**Related Requirement:** READ-SRS-FR-005

**Test Type:** Functional

**Priority:** High

**Preconditions:**

One indexed market and one unknown id.

**Test Data:**

Market id is the text market-READ-SRS-FR-005. Projection slot is 5. Journal line seq is 5, nonce is 5, trades root is 32 bytes of 0x0b.

**Execution Steps:**

1. Ask IX-022 for each.

**Expected Results:**

The indexed id is present. The unknown id is absent. No density is copied.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-READ-FR-006: READ-SRS-FR-006

**Related Requirement:** READ-SRS-FR-006

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A listing with a non-English locale and a cover.

**Test Data:**

Market id is the text market-READ-SRS-FR-006. Projection slot is 6. Journal line seq is 6, nonce is 6, trades root is 32 bytes of 0x0b.

**Execution Steps:**

1. Read the card.

**Expected Results:**

The locale is labeled as a translation. The cover is display. Canonical English remains the identity.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-READ-FR-007: READ-SRS-FR-007

**Related Requirement:** READ-SRS-FR-007

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A projection exists.

**Test Data:**

Market id is the text market-READ-SRS-FR-007. Projection slot is 7. Journal line seq is 7, nonce is 7, trades root is 32 bytes of 0x0b.

**Execution Steps:**

1. GET the preview.
2. Inspect gateway receipts.

**Expected Results:**

A price is returned. No receipt is written.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-READ-FR-008: READ-SRS-FR-008

**Related Requirement:** READ-SRS-FR-008

**Test Type:** Functional

**Priority:** High

**Preconditions:**

Chain accounts exist.

**Test Data:**

Market id is the text market-READ-SRS-FR-008. Projection slot is 8. Journal line seq is 8, nonce is 8, trades root is 32 bytes of 0x0b.

**Execution Steps:**

1. Run the indexer.
2. GET /v1/markets.

**Expected Results:**

Rows replace the previous slot's projection. They are public reads.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-READ-FR-009: READ-SRS-FR-009

**Related Requirement:** READ-SRS-FR-009

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A listing and a position with an explicit set.

**Test Data:**

Market id is the text market-READ-SRS-FR-009. Projection slot is 9. Journal line seq is 9, nonce is 9, trades root is 32 bytes of 0x0b.

**Execution Steps:**

1. Read the card and the position.

**Expected Results:**

The card uses catalog English. The position shows the set the buyer named.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-READ-FR-010: READ-SRS-FR-010

**Related Requirement:** READ-SRS-FR-010

**Test Type:** Functional

**Priority:** High

**Preconditions:**

The heartbeat file is missing, then present with ok false.

**Test Data:**

Market id is the text market-READ-SRS-FR-010. Projection slot is 10. Journal line seq is 10, nonce is 10, trades root is 32 bytes of 0x0b.

**Execution Steps:**

1. GET health or ops for both.

**Expected Results:**

Absence is not healthy. ok false is not healthy.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-READ-IF-001: READ-SRS-IF-001

**Related Requirement:** READ-SRS-IF-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A projection row.

**Test Data:**

Market id is the text market-READ-SRS-IF-001. Projection slot is 1. Journal line seq is 1, nonce is 1, trades root is 32 bytes of 0x0b.

**Execution Steps:**

1. GET /v1/markets and a single market display.

**Expected Results:**

The display JSON is the projection.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-READ-IF-002: READ-SRS-IF-002

**Related Requirement:** READ-SRS-IF-002

**Test Type:** Functional

**Priority:** High

**Preconditions:**

An owner with a position.

**Test Data:**

Market id is the text market-READ-SRS-IF-002. Projection slot is 2. Journal line seq is 2, nonce is 2, trades root is 32 bytes of 0x0b.

**Execution Steps:**

1. GET /v1/owners/{owner}/positions.

**Expected Results:**

The position view is returned with lag when the slot is behind.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-READ-IF-003: READ-SRS-IF-003

**Related Requirement:** READ-SRS-IF-003

**Test Type:** Functional

**Priority:** High

**Preconditions:**

Ops data and a heartbeat file.

**Test Data:**

Market id is the text market-READ-SRS-IF-003. Projection slot is 3. Journal line seq is 3, nonce is 3, trades root is 32 bytes of 0x0b.

**Execution Steps:**

1. GET /v1/ops/status.

**Expected Results:**

The body includes the heartbeat fields or a null heartbeat. It accepts no transaction.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-READ-IF-004: READ-SRS-IF-004

**Related Requirement:** READ-SRS-IF-004

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A journal file with two receipted fills.

**Test Data:**

Market id is the text market-READ-SRS-IF-004. Projection slot is 4. Journal line seq is 4, nonce is 4, trades root is 32 bytes of 0x0b.

**Execution Steps:**

1. Replay in order.

**Expected Results:**

Density follows the file order. A prev_root fork errors.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-READ-NFR-001: READ-SRS-NFR-001

**Related Requirement:** READ-SRS-NFR-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A projection row newer than the last receipt the tester holds.

**Test Data:**

Market id is the text market-READ-SRS-NFR-001. Projection slot is 1. Journal line seq is 1, nonce is 1, trades root is 32 bytes of 0x0b.

**Execution Steps:**

1. Compare the row with the receipt file.

**Expected Results:**

The row is not treated as a receipt. The receipt file remains the fill evidence.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-NTF-FR-001: NTF-SRS-FR-001

**Related Requirement:** NTF-SRS-FR-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A writable heartbeat path.

**Test Data:**

Heartbeat fields are slot 1, ts 1900000000, last 1900000000, market market-NTF-SRS-FR-001, ok true. Inbox line is ts 1900000000, kind commit, market market-NTF-SRS-FR-001.

**Execution Steps:**

1. Write a heartbeat.
2. Read it.

**Expected Results:**

The file has slot, ts, last, market, and ok.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-NTF-FR-002: NTF-SRS-FR-002

**Related Requirement:** NTF-SRS-FR-002

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A notify directory.

**Test Data:**

Heartbeat fields are slot 2, ts 1900000000, last 1900000000, market market-NTF-SRS-FR-002, ok true. Inbox line is ts 1900000000, kind commit, market market-NTF-SRS-FR-002.

**Execution Steps:**

1. Append an event.
2. Read the line.

**Expected Results:**

The object has only ts, kind, and market.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-NTF-FR-003: NTF-SRS-FR-003

**Related Requirement:** NTF-SRS-FR-003

**Test Type:** Functional

**Priority:** High

**Preconditions:**

The heartbeat path cannot be written.

**Test Data:**

Heartbeat fields are slot 3, ts 1900000000, last 1900000000, market market-NTF-SRS-FR-003, ok true. Inbox line is ts 1900000000, kind commit, market market-NTF-SRS-FR-003.

**Execution Steps:**

1. Attempt the write.
2. Read the previous file or the absence.

**Expected Results:**

The failed attempt is not stored as ok true.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-NTF-FR-004: NTF-SRS-FR-004

**Related Requirement:** NTF-SRS-FR-004

**Test Type:** Functional

**Priority:** High

**Preconditions:**

An inbox line and a user vault.

**Test Data:**

Heartbeat fields are slot 4, ts 1900000000, last 1900000000, market market-NTF-SRS-FR-004, ok true. Inbox line is ts 1900000000, kind commit, market market-NTF-SRS-FR-004.

**Execution Steps:**

1. Append an event.
2. Read the vault.

**Expected Results:**

The vault is unchanged.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-NTF-IF-001: NTF-SRS-IF-001

**Related Requirement:** NTF-SRS-IF-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A heartbeat file.

**Test Data:**

Heartbeat fields are slot 1, ts 1900000000, last 1900000000, market market-NTF-SRS-IF-001, ok true. Inbox line is ts 1900000000, kind commit, market market-NTF-SRS-IF-001.

**Execution Steps:**

1. Call write_heartbeat and read_heartbeat.

**Expected Results:**

The five fields round-trip. A missing path reads as absent.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-NTF-IF-002: NTF-SRS-IF-002

**Related Requirement:** NTF-SRS-IF-002

**Test Type:** Functional

**Priority:** High

**Preconditions:**

A notify directory.

**Test Data:**

Heartbeat fields are slot 2, ts 1900000000, last 1900000000, market market-NTF-SRS-IF-002, ok true. Inbox line is ts 1900000000, kind commit, market market-NTF-SRS-IF-002.

**Execution Steps:**

1. Call append_event.

**Expected Results:**

One JSON line is added. The heartbeat file is not replaced by this call.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

### TC-NTF-NFR-001: NTF-SRS-NFR-001

**Related Requirement:** NTF-SRS-NFR-001

**Test Type:** Functional

**Priority:** High

**Preconditions:**

No heartbeat file.

**Test Data:**

Heartbeat fields are slot 1, ts 1900000000, last 1900000000, market market-NTF-SRS-NFR-001, ok true. Inbox line is ts 1900000000, kind commit, market market-NTF-SRS-NFR-001.

**Execution Steps:**

1. Read through the operations view.

**Expected Results:**

Absence is visible and is not healthy.

**Actual Results:**


**Status:** Not Executed

**Evidence:**


**Notes:**

This gate did not execute the case.

# 8. Test Execution Procedures

Run the case steps against the environment in §5. Record actual results on the case. Do not mark a case Passed from inspection of source text.

# 9. Expected Results

Each case states its expected results. A projection that merely resembles a receipt is not success for a fill case. A cookie that is accepted as a chain signer is a failure of ACC-SRS-NFR-001.

# 10. Defect Management

A failed case is a defect against the named requirement. The expected result is the case text. Execution of these cases is still Not Executed.

# 11. Test Coverage

Every one of the 108 baselined subsystem requirements has one case. The trace is RTM-DES-CPM-001.

# 12. Exit Criteria

Verification exits when every case has been executed, every Must requirement's case is Passed, and no critical defect remains. Version 1.0.4 records Passed for TC-TRD-FR-002, TC-TRD-IF-002, and TC-RES-FR-007. The other case status fields in this file were not rewritten. The full result column is RTM-VER-CPM-001 1.3.0.
