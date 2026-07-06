# ADR 001: Open issuer registration for now, verified registry planned as v2

## Status
Accepted (temporary — revisit before any real-world use)

## Context
`register_issuer` currently lets any address register as an issuer with
no verification of who they actually are. This means the contract
currently provides **no actual guarantee** that a credential attributed
to "University of Lagos" was issued by the real institution.

## Decision
Ship the MVP with open registration for development and demoing, but
treat a verified issuer registry as the top-priority pre-production
issue. Options to evaluate (not yet decided):
- A curated allowlist maintained by a multi-sig of known, verifiable institutions
- Domain-based verification (institution proves control of their official domain, similar to DNS-based verification patterns) attested on-chain
- A staking/bonding model similar to `remit-last-mile`'s agent trust approach, where false issuance can be penalized

## Consequences
- Anyone testing/contributing right now can register as an issuer — expected and fine for testnet
- This contract must not be treated as authoritative proof of any credential until a verified registry exists
- Every README/API doc references this limitation explicitly
