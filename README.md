# CredVerify

**Tamper-proof academic and professional credential attestations, verifiable instantly by anyone.**

Part of [Baobab Labs](https://github.com/baobab-labs) — built on [Stellar](https://stellar.org).

---

## The problem

Certificate fraud — forged degrees, fake WAEC results, counterfeit NYSC
discharge certificates — is a large and recurring problem in Nigeria, and
credential fraud in hiring is a real cost everywhere. The usual fix
(calling the institution to confirm) doesn't scale: it's slow, it
requires the institution to still exist and respond, and it puts the
burden on every single verifier, forever, for every single credential
ever issued.

## What this is

A Soroban protocol where:

1. **A registered issuer** (a university, exam body, or employer) issues
   a credential attestation on-chain, tied to the holder's Stellar
   address.
2. **Anyone can verify it instantly** — an employer in Lagos or Berlin
   checks the chain directly, with no need to contact the institution.
3. **The issuer can revoke it** if it's later found to be fraudulent or
   issued in error, and that revocation is immediately visible to anyone
   checking.

## Why Stellar / Soroban

- **Verification doesn't depend on the institution still existing or responding** — the record persists on-chain
- **Global reach** — a hiring manager anywhere can verify a Nigerian credential as easily as a local one
- **Low cost** makes it viable to attest even routine certificates, not just high-value diplomas

## A privacy note

Credentials on this contract intentionally store only minimal fields
(credential type, title, issuing institution) tied to a Stellar address
— not a holder's name or other personal data. See
[`docs/adr/002-on-chain-data-privacy.md`](docs/adr/002-on-chain-data-privacy.md)
for the reasoning and what's still an open question.

## Status

Early-stage / MVP skeleton. Not audited. See
[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) and
[`docs/adr/001-issuer-trust-registry.md`](docs/adr/001-issuer-trust-registry.md)
for the current design and the **top open gap: issuer registration is
currently open, meaning anyone can claim to be a university.** See
[`ISSUES.md`](ISSUES.md).

## Repo layout

- **`contracts/credverify/`** — the Soroban smart contract (Rust)
- **`api/`** — a NestJS REST layer over the contract
- **`web/`** — static landing page explaining the protocol

## Getting started

**Contract:**
```bash
cd contracts/credverify
cargo build --target wasm32-unknown-unknown --release
cargo test
```

**API:**
```bash
cd api
npm install
cp .env.example .env
npm run start:dev
```

**Landing page:**
```bash
cd web
python3 -m http.server 8083
```

See [`CONTRIBUTING.md`](CONTRIBUTING.md) for how to contribute.

## License

MIT — see [`LICENSE`](LICENSE).
