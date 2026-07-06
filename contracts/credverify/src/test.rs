#![cfg(test)]

use super::*;
use soroban_sdk::{symbol_short, testutils::Address as _, Env};

#[test]
fn test_full_credential_lifecycle() {
    let env = Env::default();
    env.mock_all_auths();

    let issuer = Address::generate(&env);
    let holder = Address::generate(&env);

    let contract_id = env.register_contract(None, CredVerifyContract);
    let client = CredVerifyContractClient::new(&env, &contract_id);

    client.register_issuer(&issuer, &symbol_short!("UniLagos"));
    assert!(client.is_issuer_registered(&issuer));

    let credential_id = client.issue_credential(
        &issuer,
        &holder,
        &symbol_short!("DEGREE"),
        &symbol_short!("BSC_CS"),
        &symbol_short!("UniLagos"),
    );

    let credential = client.verify_credential(&credential_id);
    assert_eq!(credential.holder, holder);
    assert!(!credential.revoked);

    client.revoke_credential(&issuer, &credential_id);
    let revoked_credential = client.verify_credential(&credential_id);
    assert!(revoked_credential.revoked);
}

// TODO: test issue_credential fails with IssuerNotRegistered for an unregistered address
// TODO: test revoke_credential fails with NotOriginalIssuer if called by a different address
// TODO: test revoke_credential fails with AlreadyRevoked on double-revoke
