# CredVerify API

A NestJS REST layer over the CredVerify Soroban contract.

## ⚠️ Before you use this for anything real

Testnet demo scaffold. Issuer registration has no verification yet (see
`docs/adr/001-issuer-trust-registry.md` in the repo root) — don't treat
any registered issuer as a real institution in this version. Also,
`register_issuer`/`issue_credential`/`revoke_credential` are signed with
this service's shared key rather than the issuer's own institutional
wallet, which only works for demos. Tracked in `ISSUES.md`.

## Setup

```bash
cd api
npm install
cp .env.example .env
npm run start:dev
```

## Endpoints

| Method | Path | Description |
|---|---|---|
| `POST` | `/issuers` | Register as a credential issuer. Body: `{ issuerAddress, name }` |
| `GET` | `/issuers/:address/registered` | Check if an address is a registered issuer |
| `POST` | `/credentials` | Issue a credential. Body: `{ issuerAddress, holderAddress, credentialType, title, institution }` |
| `GET` | `/credentials/:id/verify` | Fetch a credential's full details (for verifiers) |
| `POST` | `/credentials/:id/revoke` | Revoke a credential. Body: `{ issuerAddress }` — must match the original issuer |

## Generating a testnet service account

```bash
node -e "console.log(require('@stellar/stellar-sdk').Keypair.random().secret())"
```

Fund it via [Friendbot](https://friendbot.stellar.org) before use.
