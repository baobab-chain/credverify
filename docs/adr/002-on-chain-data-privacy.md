# ADR 002: Minimal on-chain data, no personal identifiers

## Status
Accepted

## Context
A credential record could naturally include a holder's full name, date
of birth, or other personal details. Anything written to a public
blockchain is permanent and globally readable — there's no way to later
delete or restrict it.

## Decision
Store only: credential type (e.g. `DEGREE`), title (e.g. `BSC_CS`),
issuing institution, and the holder's Stellar address. No name, no date
of birth, no other personal identifiers go on-chain. Any richer
supporting document (a full transcript, a photo of the physical
certificate) should live off-chain, with at most a hash of it referenced
on-chain if verification of that specific document is needed later.

## Consequences
- A verifier checking a credential learns "this Stellar address holds a
  BSC_CS-type credential from this institution" — they still need an
  out-of-band way to confirm the address belongs to the specific person
  they're evaluating (e.g. the holder signs a message with their key
  during a job application).
- This is a deliberate tradeoff: less automatically self-contained
  verification, in exchange for not permanently publishing personal data.
- Open question, not yet resolved: how should a holder prove *they* are
  the person behind a given address to a third party, without a
  centralized identity layer? This is a good discussion issue for anyone
  interested in decentralized identity design.
