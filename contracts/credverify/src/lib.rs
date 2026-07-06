#![no_std]
//! CredVerify: tamper-proof credential attestations issued by registered
//! institutions. Early skeleton — see docs/ARCHITECTURE.md for known
//! gaps before treating this as authoritative for real credentials.

use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env, Symbol};

#[contracttype]
#[derive(Clone)]
pub struct Issuer {
    pub name: Symbol,
    pub active: bool,
}

#[contracttype]
#[derive(Clone)]
pub struct Credential {
    pub issuer: Address,
    pub holder: Address,
    pub credential_type: Symbol,
    pub title: Symbol,
    pub institution: Symbol,
    pub issued_at: u64,
    pub revoked: bool,
}

#[contracttype]
pub enum DataKey {
    Issuer(Address),
    Credential(u32),
    NextCredentialId,
}

#[contracterror]
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Error {
    IssuerNotRegistered = 1,
    CredentialNotFound = 2,
    NotOriginalIssuer = 3,
    AlreadyRevoked = 4,
}

#[contract]
pub struct CredVerifyContract;

#[contractimpl]
impl CredVerifyContract {
    /// Register as a credential issuer.
    ///
    /// KNOWN GAP: open registration, no verification that the caller is
    /// who they claim to be. See docs/adr/001-issuer-trust-registry.md —
    /// this is the top-priority issue before real-world use.
    pub fn register_issuer(env: Env, issuer: Address, name: Symbol) {
        issuer.require_auth();
        let record = Issuer { name, active: true };
        env.storage().instance().set(&DataKey::Issuer(issuer), &record);
    }

    pub fn is_issuer_registered(env: Env, issuer: Address) -> bool {
        env.storage()
            .instance()
            .get::<_, Issuer>(&DataKey::Issuer(issuer))
            .map(|i| i.active)
            .unwrap_or(false)
    }

    /// A registered issuer attests a credential for a holder.
    ///
    /// Deliberately stores only minimal fields — no personal identifiers
    /// beyond the holder's Stellar address. See docs/adr/002-on-chain-data-privacy.md.
    pub fn issue_credential(
        env: Env,
        issuer: Address,
        holder: Address,
        credential_type: Symbol,
        title: Symbol,
        institution: Symbol,
    ) -> Result<u32, Error> {
        issuer.require_auth();

        if !Self::is_issuer_registered(env.clone(), issuer.clone()) {
            return Err(Error::IssuerNotRegistered);
        }

        let credential_id: u32 = env
            .storage()
            .instance()
            .get(&DataKey::NextCredentialId)
            .unwrap_or(0);

        let credential = Credential {
            issuer,
            holder,
            credential_type,
            title,
            institution,
            issued_at: env.ledger().timestamp(),
            revoked: false,
        };

        env.storage()
            .instance()
            .set(&DataKey::Credential(credential_id), &credential);
        env.storage()
            .instance()
            .set(&DataKey::NextCredentialId, &(credential_id + 1));

        Ok(credential_id)
    }

    /// The original issuer can revoke a credential they issued (e.g.
    /// found fraudulent or issued in error).
    pub fn revoke_credential(env: Env, issuer: Address, credential_id: u32) -> Result<(), Error> {
        issuer.require_auth();

        let mut credential: Credential = env
            .storage()
            .instance()
            .get(&DataKey::Credential(credential_id))
            .ok_or(Error::CredentialNotFound)?;

        if credential.issuer != issuer {
            return Err(Error::NotOriginalIssuer);
        }
        if credential.revoked {
            return Err(Error::AlreadyRevoked);
        }

        credential.revoked = true;
        env.storage()
            .instance()
            .set(&DataKey::Credential(credential_id), &credential);

        Ok(())
    }

    /// Fetch a credential's full details, including whether its issuer
    /// is (still) registered and whether it's been revoked — everything
    /// a verifier needs in one call.
    pub fn verify_credential(env: Env, credential_id: u32) -> Result<Credential, Error> {
        env.storage()
            .instance()
            .get(&DataKey::Credential(credential_id))
            .ok_or(Error::CredentialNotFound)
    }
}

mod test;
