# Architecture

## Core concepts

**Issuer** — an address registered to issue credentials (intended to be a
university, exam body, or employer). Currently self-registered with no
verification — see ADR 001, the top-priority gap.

**Credential** — an attestation tying a holder's Stellar address to a
credential type, title, and issuing institution. Deliberately minimal —
see ADR 002 on why personal data isn't stored on-chain.

## Contract lifecycle (current skeleton)

1. `register_issuer(issuer, name)` — anyone can register as an issuer.
2. `issue_credential(issuer, holder, credential_type, title, institution)` —
   a registered issuer attests a credential for a holder. Returns a `credential_id`.
3. `revoke_credential(issuer, credential_id)` — the original issuer can
   revoke a credential they issued (e.g. found fraudulent or issued in error).
4. `verify_credential(credential_id)` — anyone can check a credential's
   details, whether its issuer is (still) registered, and whether it's
   been revoked.

## Known gaps (help wanted)

- **No issuer verification.** See `docs/adr/001-issuer-trust-registry.md` —
  this is the single most important gap. Right now nothing stops anyone
  from registering as "University of Lagos" and issuing fake credentials
  that look identical to real ones on-chain.
- **No credential expiry.** Some credentials (e.g. professional
  certifications) expire; the contract has no concept of this yet.
- **No batch issuance.** An institution issuing credentials for an entire
  graduating class currently has to call `issue_credential` once per
  student — no batch operation exists.
- **No holder-side privacy controls.** A holder currently can't choose
  to keep a credential unlisted from casual browsing (though its details
  are always checkable by ID) — there's no selective disclosure.
- **No audit.** Do not treat this as authoritative for real credentials
  until it has had a security review and the issuer registry exists.

## Why store minimal data on-chain

Academic and professional records can include personal information that
shouldn't be permanently public. This contract stores only credential
type, title, and institution — not the holder's name, date of birth, or
other identifying details — tied only to a Stellar address. See ADR 002
for the reasoning and remaining open questions.
