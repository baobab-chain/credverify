# Initial issues (paste each of these as a separate GitHub issue)

---

## 1. Verified issuer registry (top priority)

**Labels:** `complexity: high`, `contract-logic`, `help wanted`, `priority: high`

Per `docs/adr/001-issuer-trust-registry.md`, issuer registration is
currently open — the single most important gap before this protocol
could be trusted for real credentials.

**Acceptance criteria:**
- Design proposal posted as a comment on this issue before implementation
- Some verification gate on `register_issuer` (options discussed in the ADR: curated allowlist, domain verification, staking/bonding)
- Tests covering both verified and rejected registration attempts

---

## 2. Credential expiry support

**Labels:** `complexity: medium`, `contract-logic`

Some credentials (professional certifications, licenses) have expiry dates.

**Acceptance criteria:**
- Add an optional `expires_at` field to `Credential`
- `verify_credential` reflects expired status alongside revoked status
- Tests covering expired vs. active vs. revoked states

---

## 3. Batch issuance for graduating classes

**Labels:** `complexity: medium`, `contract-logic`

An institution issuing credentials for an entire cohort shouldn't need
one transaction per student.

**Acceptance criteria:**
- New `issue_credentials_batch` function accepting a list of holders with shared type/title/institution
- Returns the list of assigned `credential_id`s
- Tests covering a multi-holder batch

---

## 4. Tests for rejected paths

**Labels:** `good-first-issue`, `complexity: trivial`, `tests`

**Acceptance criteria:**
- Test `issue_credential` fails with `IssuerNotRegistered` for an unregistered address
- Test `revoke_credential` fails with `NotOriginalIssuer` if called by a different address
- Test `revoke_credential` fails with `AlreadyRevoked` on a second revoke attempt

---

## 5. Decentralized proof-of-holder design (discussion)

**Labels:** `complexity: high`, `discussion`

Per `docs/adr/002-on-chain-data-privacy.md`: a verifier can confirm an
address holds a credential, but not that a specific person controls that
address, without some out-of-band step. This is an open design question
worth a real discussion before building anything.

**Acceptance criteria:**
- A written proposal (comment on this issue, or a new ADR) covering at least one workable approach — e.g. the holder signing a challenge message with their key during a verification flow
- No implementation required until a design is agreed

---

## 6. Minimal CLI/script for a full testnet credential cycle

**Labels:** `good-first-issue`, `complexity: trivial`, `tooling`

**Acceptance criteria:**
- Script in `scripts/` that registers a test issuer, issues a credential, verifies it, and revokes it on testnet
- Documented in `docs/` with exact commands
- README updated to link to it under "Getting started"
