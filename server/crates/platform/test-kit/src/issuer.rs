//! `TestIssuer` — signs valid or malformed ES256 tokens and DPoP proofs
//! (PF-T02, `TK-04`, `DEC-PF-01`).

use base64::Engine as _;
use p256::ecdsa::signature::Signer as _;
use p256::ecdsa::{Signature, SigningKey};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::TestKitResult;

/// Signs ES256 JWTs and RFC 9449 DPoP proofs for tests.
#[derive(Debug)]
pub struct TestIssuer {
    kid: String,
    signing_key: SigningKey,
}

impl TestIssuer {
    /// A test issuer with the key id `kid`.
    ///
    /// The signing key is a fixed, public test scalar from a tiny deterministic
    /// candidate list; it must never be used outside tests.
    #[must_use]
    pub fn new(kid: impl Into<String>) -> Self {
        Self {
            kid: kid.into(),
            signing_key: default_signing_key(),
        }
    }

    /// A second deterministic test issuer keyed by `seed` (e.g. for rotation
    /// or thumbprint-mismatch tests). Seed `1` equals [`TestIssuer::new`].
    #[must_use]
    pub fn with_seed(kid: impl Into<String>, seed: u8) -> Self {
        Self {
            kid: kid.into(),
            signing_key: signing_key_from_seed(seed),
        }
    }

    /// The key id written into the JWS header.
    #[must_use]
    pub fn kid(&self) -> &str {
        &self.kid
    }

    /// The public JWK of the signing key.
    #[must_use]
    pub fn public_jwk(&self) -> Value {
        let (x, y) = self.coordinates();
        json!({
            "kty": "EC",
            "crv": "P-256",
            "x": x,
            "y": y,
            "kid": self.kid,
            "alg": "ES256",
            "use": "sig",
        })
    }

    /// The public JWK embedded in a DPoP proof header (`kty`, `crv`, `x`, `y`).
    #[must_use]
    pub fn dpop_jwk(&self) -> Value {
        let (x, y) = self.coordinates();
        json!({
            "kty": "EC",
            "crv": "P-256",
            "x": x,
            "y": y,
        })
    }

    /// RFC 9449 `ath`: base64url(SHA-256(access token)).
    #[must_use]
    pub fn ath(access_token: &str) -> String {
        b64(&Sha256::digest(access_token.as_bytes()))
    }

    /// The RFC 7638 JWK thumbprint (`cnf.jkt`).
    #[must_use]
    pub fn jkt(&self) -> String {
        let (x, y) = self.coordinates();
        // RFC 7638: required members only, lexicographically ordered, no spaces.
        let canonical = format!("{{\"crv\":\"P-256\",\"kty\":\"EC\",\"x\":\"{x}\",\"y\":\"{y}\"}}");
        let digest = Sha256::digest(canonical.as_bytes());
        b64(&digest)
    }

    /// Sign `claims` as an ES256 JWT with the issuer's key id.
    pub fn sign_jwt(&self, claims: &Value) -> TestKitResult<String> {
        let header = json!({
            "alg": "ES256",
            "typ": "JWT",
            "kid": self.kid,
        });
        self.sign_parts(&header, claims)
    }

    /// Sign a DPoP proof with the issuer's key, embedding the public JWK.
    pub fn sign_dpop(
        &self,
        htm: &str,
        htu: &str,
        iat: i64,
        jti: &str,
        nonce: Option<&str>,
    ) -> TestKitResult<String> {
        self.sign_dpop_proof(htm, htu, iat, jti, nonce, None)
    }

    /// Sign a full DPoP proof, optionally binding the access token with `ath`
    /// (RFC 9449 §4.2) and a Nonce.
    pub fn sign_dpop_proof(
        &self,
        htm: &str,
        htu: &str,
        iat: i64,
        jti: &str,
        nonce: Option<&str>,
        ath: Option<&str>,
    ) -> TestKitResult<String> {
        let header = json!({
            "typ": "dpop+jwt",
            "alg": "ES256",
            "jwk": self.dpop_jwk(),
        });
        let mut claims = json!({
            "htm": htm,
            "htu": htu,
            "iat": iat,
            "jti": jti,
        });
        if let Some(nonce) = nonce {
            claims["nonce"] = json!(nonce);
        }
        if let Some(ath) = ath {
            claims["ath"] = json!(ath);
        }
        self.sign_jws(&header, &claims)
    }

    /// Sign an arbitrary JWS header and claims with the issuer's key.
    pub fn sign_jws(&self, header: &Value, claims: &Value) -> TestKitResult<String> {
        self.sign_parts(header, claims)
    }

    /// Return `token` with a corrupted JWS signature.
    pub fn tamper_signature(token: &str) -> TestKitResult<String> {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 {
            return Err("token must have three JWS parts".into());
        }
        if parts[2].is_empty() {
            return Err("token has an empty signature".into());
        }
        let mut bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(parts[2])?;
        if let Some(first) = bytes.first_mut() {
            *first ^= 0x01;
        }
        Ok(format!("{}.{}.{}", parts[0], parts[1], b64(&bytes)))
    }

    /// Return `token` with a mutated payload and the original signature.
    pub fn tamper_payload(token: &str, mutate: impl FnOnce(&mut Value)) -> TestKitResult<String> {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 {
            return Err("token must have three JWS parts".into());
        }
        let payload_bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(parts[1])?;
        let mut payload: Value = serde_json::from_slice(&payload_bytes)?;
        mutate(&mut payload);
        let new_payload = b64(&serde_json::to_vec(&payload)?);
        Ok(format!("{}.{}.{}", parts[0], new_payload, parts[2]))
    }

    fn coordinates(&self) -> (String, String) {
        let point = self.signing_key.verifying_key().to_encoded_point(false);
        let bytes = point.as_bytes();
        let x = b64(bytes.get(1..33).unwrap_or(&[]));
        let y = b64(bytes.get(33..65).unwrap_or(&[]));
        (x, y)
    }

    fn sign_parts(&self, header: &Value, payload: &Value) -> TestKitResult<String> {
        let header_b64 = b64(&serde_json::to_vec(header)?);
        let payload_b64 = b64(&serde_json::to_vec(payload)?);
        let signing_input = format!("{header_b64}.{payload_b64}");
        let signature: Signature = self.signing_key.sign(signing_input.as_bytes());
        let signature = signature.normalize_s().unwrap_or(signature);
        let signature_bytes = signature.to_bytes();
        Ok(format!(
            "{signing_input}.{}",
            b64(signature_bytes.as_slice())
        ))
    }
}

/// A fixed, public test signing key (scalar 0x0101..01 is a valid P-256 scalar).
fn default_signing_key() -> SigningKey {
    signing_key_from_seed(1)
}

/// The first valid P-256 scalar of the form `[seed; 32]` starting at `seed`.
fn signing_key_from_seed(seed: u8) -> SigningKey {
    let mut candidate = if seed == 0 { 1 } else { seed };
    loop {
        if let Ok(key) = SigningKey::from_slice(&[candidate; 32]) {
            return key;
        }
        candidate = candidate.wrapping_add(1);
        if candidate == 0 {
            candidate = 1;
        }
    }
}

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}
