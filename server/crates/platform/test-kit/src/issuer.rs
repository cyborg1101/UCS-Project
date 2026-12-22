//! `TestIssuer` — signs valid or malformed ES256 tokens and DPoP proofs
//! (PF-T02, `TK-04`, `DEC-PF-01`).
//!
//! RED STUB: the ES256 implementation lands in the green commit.

use serde_json::Value;

use crate::TestKitResult;

/// Signs ES256 JWTs and RFC 9449 DPoP proofs for tests.
#[derive(Debug)]
pub struct TestIssuer {
    kid: String,
}

impl TestIssuer {
    /// A test issuer with the key id `kid`.
    #[must_use]
    pub fn new(kid: impl Into<String>) -> Self {
        Self { kid: kid.into() }
    }

    /// The key id written into the JWS header.
    #[must_use]
    pub fn kid(&self) -> &str {
        &self.kid
    }

    /// The public JWK of the signing key.
    #[must_use]
    pub fn public_jwk(&self) -> Value {
        serde_json::json!({})
    }

    /// The RFC 7638 JWK thumbprint (`cnf.jkt`).
    #[must_use]
    pub fn jkt(&self) -> String {
        String::new()
    }

    /// Sign `claims` as an ES256 JWT with the issuer's key id.
    pub fn sign_jwt(&self, _claims: &Value) -> TestKitResult<String> {
        Err("TestIssuer::sign_jwt is not implemented yet".into())
    }

    /// Sign a DPoP proof with the issuer's key, embedding the public JWK.
    pub fn sign_dpop(
        &self,
        _htm: &str,
        _htu: &str,
        _iat: i64,
        _jti: &str,
        _nonce: Option<&str>,
    ) -> TestKitResult<String> {
        Err("TestIssuer::sign_dpop is not implemented yet".into())
    }

    /// Return `token` with a corrupted JWS signature.
    pub fn tamper_signature(_token: &str) -> TestKitResult<String> {
        Err("TestIssuer::tamper_signature is not implemented yet".into())
    }

    /// Return `token` with a mutated payload and the original signature.
    pub fn tamper_payload(_token: &str, _mutate: impl FnOnce(&mut Value)) -> TestKitResult<String> {
        Err("TestIssuer::tamper_payload is not implemented yet".into())
    }
}
