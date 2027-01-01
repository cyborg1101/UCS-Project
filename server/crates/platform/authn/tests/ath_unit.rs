//! Unit-level `PF-T14` acceptance tests for `ums-authn` (plan §5.12; SAD v3.2
//! §15.1, §7.4.3; `DEC-PF-01`, `DEC-PF-06`, `DEC-PF-11`).
//!
//! Covers `ATH-01` (unit part), `ATH-02`, `ATH-04`, `ATH-05`, `ATH-06`,
//! `ATH-07`, `ATH-12.5`, `ATH-14` and `CFG-06` for the authn key types.
//! Container-backed tests live in `ath_01_08.rs` and `ath_12.rs`.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

mod common;

use std::sync::{Arc, Barrier};

use chrono::Duration as ChronoDuration;
use serde_json::json;
use ums_authn::{authenticate, AuthnError, KeySet, NonceVerdict, TokenSigner, VerificationKeys};
use ums_config::{assert_zeroize_on_drop, Secret};
use ums_problem::CorrelationId;
use ums_test_kit::issuer::TestIssuer;
use uuid::Uuid;

use common::*;

// trace: PF-T14, ATH-01, SAD-7.4.3, SAD-15.1, K-03
#[tokio::test]
async fn ath_01_valid_token_and_proof_build_complete_request_context() {
    let bed = TestBed::new("2026-12-27T12:00:00Z");
    let req = bed.valid_request("tok-01", "proof-01");

    let ctx = authenticate(&req, &bed.deps)
        .await
        .expect("valid token and proof must authenticate");

    assert_eq!(ctx.correlation_id.as_str(), CORRELATION);
    assert_eq!(ctx.tenant_id, Uuid::parse_str(TENANT_A).unwrap());
    assert_eq!(ctx.user_id, Uuid::parse_str(USER).unwrap());
    assert_eq!(
        ctx.roles,
        vec!["student".to_string(), "exam_proctor".to_string()]
    );
    assert_eq!(ctx.permission_scope, standard_scope());
    assert_eq!(
        ctx.device_id,
        Some(Uuid::parse_str("00000000-0000-7000-8000-0000000000d1").unwrap())
    );
    assert_eq!(ctx.device_kind, ums_authn::DeviceKind::Personal);
    assert_eq!(ctx.loan_session_id, None);
    assert_eq!(ctx.client, ums_authn::ClientKind::Android);
    assert_eq!(ctx.app_version, "1.4.2");
    assert_eq!(
        ctx.idempotency_key,
        Some(Uuid::parse_str(IDEMPOTENCY).unwrap())
    );
    assert_eq!(ctx.request_time_server, bed.now());
}

// trace: PF-T14, ATH-01, OBS-02, K-03
#[tokio::test]
async fn ath_01_invalid_correlation_is_replaced_with_server_ulid() {
    let bed = TestBed::new("2026-12-27T12:00:00Z");
    let claims = bed.claims("tok-correlation");
    let token = bed.token(&claims);
    let nonce = bed.nonces.current_nonce().expect("current nonce");
    let proof = bed.proof(&token, Some(&nonce), "proof-correlation");
    let mut req = bed.request_parts(METHOD, URI, &token, &proof);
    req.correlation_id = Some("not-a-ulid".to_string());

    let ctx = authenticate(&req, &bed.deps)
        .await
        .expect("valid request with an invalid correlation id must authenticate");

    assert_ne!(ctx.correlation_id.as_str(), "not-a-ulid");
    assert!(
        CorrelationId::parse(ctx.correlation_id.as_str()).is_some(),
        "a server-generated correlation id must be a valid ULID, got {}",
        ctx.correlation_id.as_str()
    );
}

// trace: PF-T14, ATH-01, SAD-7.4.3, K-03
#[tokio::test]
async fn ath_01_absent_empty_and_uuid_correlation_are_replaced_with_server_ulid() {
    let bed = TestBed::new("2026-12-27T12:00:00Z");
    for (index, incoming) in [
        None,
        Some(String::new()),
        Some("0190b3c4-5d6e-7f80-9a1b-2c3d4e5f6071".to_string()),
    ]
    .into_iter()
    .enumerate()
    {
        let claims = bed.claims(&format!("tok-correlation-{index}"));
        let token = bed.token(&claims);
        let nonce = bed.nonces.current_nonce().expect("current nonce");
        let proof = bed.proof(&token, Some(&nonce), &format!("proof-correlation-{index}"));
        let mut req = bed.request_parts(METHOD, URI, &token, &proof);
        req.correlation_id = incoming.clone();

        let ctx = authenticate(&req, &bed.deps)
            .await
            .expect("valid request must authenticate");

        if let Some(incoming) = incoming {
            assert_ne!(ctx.correlation_id.as_str(), incoming);
        }
        assert!(
            CorrelationId::parse(ctx.correlation_id.as_str()).is_some(),
            "a server-generated correlation id must be a valid ULID, got {}",
            ctx.correlation_id.as_str()
        );
    }
}

// trace: PF-T14, ATH-01, SAD-15.1, K-03
#[tokio::test]
async fn ath_01_missing_credentials_are_401() {
    let bed = TestBed::new("2026-12-27T12:00:00Z");
    let req = bed.valid_request("tok-missing", "proof-missing");

    let mut no_token = req.clone();
    no_token.authorization = None;
    let err = authenticate(&no_token, &bed.deps)
        .await
        .expect_err("missing access token must be rejected");
    assert!(matches!(err, AuthnError::MissingCredentials));
    assert_eq!(err.status(), 401);

    let mut no_proof = req;
    no_proof.dpop = None;
    let err = authenticate(&no_proof, &bed.deps)
        .await
        .expect_err("missing DPoP proof must be rejected");
    assert!(matches!(err, AuthnError::MissingCredentials));
    assert_eq!(err.status(), 401);
}

// trace: PF-T14, ATH-02, SAD-15.1, K-03
#[tokio::test]
async fn ath_02_expired_token_is_401() {
    let bed = TestBed::new("2026-12-27T12:00:00Z");
    let mut claims = bed.claims("tok-expired");
    claims.exp = bed.now().timestamp() - 1;
    claims.iat = claims.exp - 900;
    let token = bed.token(&claims);
    let nonce = bed.nonces.current_nonce().expect("current nonce");
    let proof = bed.proof(&token, Some(&nonce), "proof-expired");
    let req = bed.request_parts(METHOD, URI, &token, &proof);

    let err = authenticate(&req, &bed.deps)
        .await
        .expect_err("expired access token must be rejected");
    assert!(matches!(err, AuthnError::InvalidToken(_)), "got {err:?}");
    assert_eq!(err.status(), 401);
}

// trace: PF-T14, ATH-02, SAD-15.1, K-03
#[tokio::test]
async fn ath_02_wrong_signature_is_401() {
    let bed = TestBed::new("2026-12-27T12:00:00Z");
    let claims = bed.claims("tok-tampered");
    let token = bed.token(&claims);
    let tampered = TestIssuer::tamper_signature(&token).expect("tamper signature");
    let nonce = bed.nonces.current_nonce().expect("current nonce");
    let proof = bed.proof(&tampered, Some(&nonce), "proof-tampered");
    let req = bed.request_parts(METHOD, URI, &tampered, &proof);

    let err = authenticate(&req, &bed.deps)
        .await
        .expect_err("token with a corrupted signature must be rejected");
    assert!(matches!(err, AuthnError::InvalidToken(_)), "got {err:?}");
    assert_eq!(err.status(), 401);
}

// trace: PF-T14, ATH-02, SAD-15.1, K-03
#[tokio::test]
async fn ath_02_alg_none_is_401() {
    let bed = TestBed::new("2026-12-27T12:00:00Z");
    let claims = serde_json::to_value(bed.claims("tok-none")).expect("claims json");
    let header = json!({
        "alg": "none",
        "typ": "JWT",
        "kid": "k1",
    });
    let token = raw_jws(&header, &claims, &[]);
    let nonce = bed.nonces.current_nonce().expect("current nonce");
    let proof = bed.proof(&token, Some(&nonce), "proof-none");
    let req = bed.request_parts(METHOD, URI, &token, &proof);

    let err = authenticate(&req, &bed.deps)
        .await
        .expect_err("alg=none must be rejected");
    assert!(matches!(err, AuthnError::InvalidToken(_)), "got {err:?}");
    assert_eq!(err.status(), 401);
}

// trace: PF-T14, ATH-02, SAD-15.1, K-03
#[tokio::test]
async fn ath_02_alg_hs256_confusion_is_401() {
    let bed = TestBed::new("2026-12-27T12:00:00Z");
    let claims = serde_json::to_value(bed.claims("tok-hs256")).expect("claims json");
    let header = json!({
        "alg": "HS256",
        "typ": "JWT",
        "kid": "k1",
    });
    // A symmetric MAC presented where ES256 is required: the algorithm must be
    // pinned before any signature work.
    let token = raw_jws(&header, &claims, &[0x5au8; 32]);
    let nonce = bed.nonces.current_nonce().expect("current nonce");
    let proof = bed.proof(&token, Some(&nonce), "proof-hs256");
    let req = bed.request_parts(METHOD, URI, &token, &proof);

    let err = authenticate(&req, &bed.deps)
        .await
        .expect_err("alg=HS256 must be rejected");
    assert!(matches!(err, AuthnError::InvalidToken(_)), "got {err:?}");
    assert_eq!(err.status(), 401);
}

// trace: PF-T14, ATH-04, SAD-15.1, K-03
#[tokio::test]
async fn ath_04_cnf_jkt_mismatch_is_401() {
    let bed = TestBed::new("2026-12-27T12:00:00Z");
    let claims = bed.claims("tok-stolen");
    let token = bed.token(&claims);
    let other_dpop_key = TestIssuer::with_seed("attacker", 2);
    let nonce = bed.nonces.current_nonce().expect("current nonce");
    let proof = other_dpop_key
        .sign_dpop_proof(
            METHOD,
            URI,
            bed.now().timestamp(),
            "proof-stolen",
            Some(&nonce),
            Some(&TestIssuer::ath(&token)),
        )
        .expect("sign attacker proof");
    let req = bed.request_parts(METHOD, URI, &token, &proof);

    let err = authenticate(&req, &bed.deps)
        .await
        .expect_err("stolen token bound to another DPoP key must be rejected");
    assert!(matches!(err, AuthnError::ThumbprintMismatch), "got {err:?}");
    assert_eq!(err.status(), 401);
}

// trace: PF-T14, ATH-05, SAD-15.1, K-03
#[tokio::test]
async fn ath_05_proof_iat_skew_boundaries_are_exact() {
    let bed = TestBed::new("2026-12-27T12:00:00Z");
    let nonce = bed.nonces.current_nonce().expect("current nonce");

    let cases: [(i64, bool); 4] = [(-300, true), (300, true), (-301, false), (301, false)];
    for (offset, accepted) in cases {
        let token = bed.token(&bed.claims(&format!("tok-iat-{offset}")));
        let proof = bed
            .issuer
            .sign_dpop_proof(
                METHOD,
                URI,
                bed.now().timestamp() + offset,
                &format!("proof-iat-{offset}"),
                Some(&nonce),
                Some(&TestIssuer::ath(&token)),
            )
            .expect("sign proof");
        let req = bed.request_parts(METHOD, URI, &token, &proof);
        let result = authenticate(&req, &bed.deps).await;
        match (result, accepted) {
            (Ok(_), true) => {}
            (Err(err), false) => {
                assert!(
                    matches!(err, AuthnError::InvalidProof(_)),
                    "offset {offset}: got {err:?}"
                );
                assert_eq!(err.status(), 401, "offset {offset}");
            }
            (other, _) => panic!("offset {offset}: expected accepted={accepted}, got {other:?}"),
        }
    }
}

// trace: PF-T14, ATH-05, SAD-15.1, K-03
#[tokio::test]
async fn ath_05_htm_and_htu_mismatch_are_401() {
    let bed = TestBed::new("2026-12-27T12:00:00Z");
    let token = bed.token(&bed.claims("tok-binding"));
    let nonce = bed.nonces.current_nonce().expect("current nonce");
    let ath = TestIssuer::ath(&token);

    let wrong_htm = bed
        .issuer
        .sign_dpop_proof(
            "POST",
            URI,
            bed.now().timestamp(),
            "proof-wrong-htm",
            Some(&nonce),
            Some(&ath),
        )
        .expect("sign proof");
    let req = bed.request_parts(METHOD, URI, &token, &wrong_htm);
    let err = authenticate(&req, &bed.deps)
        .await
        .expect_err("htm mismatch must be rejected");
    assert!(matches!(err, AuthnError::InvalidProof(_)), "got {err:?}");
    assert_eq!(err.status(), 401);

    let wrong_htu = bed
        .issuer
        .sign_dpop_proof(
            METHOD,
            "https://api.example.test/v1/other",
            bed.now().timestamp(),
            "proof-wrong-htu",
            Some(&nonce),
            Some(&ath),
        )
        .expect("sign proof");
    let req = bed.request_parts(METHOD, URI, &token, &wrong_htu);
    let err = authenticate(&req, &bed.deps)
        .await
        .expect_err("htu mismatch must be rejected");
    assert!(matches!(err, AuthnError::InvalidProof(_)), "got {err:?}");
    assert_eq!(err.status(), 401);
}

// trace: PF-T14, ATH-06, DEC-PF-06, SAD-15.1, K-03
#[tokio::test]
async fn ath_06_previous_window_nonce_is_rejected_with_fresh_challenge() {
    let bed = TestBed::new("2026-12-27T12:02:00Z");
    let old_nonce = bed.nonces.current_nonce().expect("current nonce");
    assert!(
        !old_nonce.is_empty(),
        "the Nonce issuer must produce a value"
    );

    let token = bed.token(&bed.claims("tok-nonce"));
    let proof_old = bed.proof(&token, Some(&old_nonce), "proof-old-window");

    // 300 s later the old Nonce is the previous window: DEC-PF-06 (a) current
    // window only, so it must be challenged with a fresh Nonce.
    bed.clock.advance(ChronoDuration::seconds(300));
    assert_eq!(
        bed.nonces.verify(&old_nonce).expect("nonce verdict"),
        NonceVerdict::PreviousWindow
    );
    assert!(!bed.nonces.is_valid(&old_nonce).expect("nonce validity"));

    let req = bed.request_parts(METHOD, URI, &token, &proof_old);
    let err = authenticate(&req, &bed.deps)
        .await
        .expect_err("previous-window Nonce must be challenged");
    assert_eq!(err.status(), 401);
    let fresh = err
        .challenge_nonce()
        .expect("the 401 must carry a fresh DPoP-Nonce")
        .to_string();
    assert_ne!(fresh, old_nonce);
    assert_eq!(fresh, bed.nonces.current_nonce().expect("current nonce"));

    // Automatic retry with the fresh Nonce succeeds.
    let proof_retry = bed.proof(&token, Some(&fresh), "proof-fresh-window");
    let retry = bed.request_parts(METHOD, URI, &token, &proof_retry);
    authenticate(&retry, &bed.deps)
        .await
        .expect("retry with the fresh Nonce must authenticate");

    // A proof without a Nonce is challenged the same way.
    let proof_missing = bed.proof(&token, None, "proof-missing-nonce");
    let missing = bed.request_parts(METHOD, URI, &token, &proof_missing);
    let err = authenticate(&missing, &bed.deps)
        .await
        .expect_err("proof without Nonce must be challenged");
    assert_eq!(err.status(), 401);
    let expected_nonce = bed.nonces.current_nonce().expect("current nonce");
    assert_eq!(err.challenge_nonce(), Some(expected_nonce.as_str()));
}

// trace: PF-T14, ATH-07, DEC-PF-11, SAD-15.1, K-03
#[test]
fn ath_07_previous_key_verifies_for_24h_then_is_rejected() {
    let clock = FixedClock::new("2026-12-27T12:00:00Z");
    let keys = VerificationKeys::new(key_set("k1", 1), clock.clone());
    let issuer1 = TestIssuer::with_seed("k1", 1);
    let signer1 = TokenSigner::new(key_set("k1", 1));
    let signer2 = TokenSigner::new(key_set("k2", 2));
    let claims1 = standard_claims(&issuer1, clock.now(), "tok-k1");
    let claims2 = standard_claims(&issuer1, clock.now(), "tok-k2");
    let token1 = signer1.sign_access(&claims1).expect("sign k1 token");
    let token2 = signer2.sign_access(&claims2).expect("sign k2 token");
    let (input1, sig1) = signing_input_and_signature(&token1);
    let (input2, sig2) = signing_input_and_signature(&token2);

    assert!(keys.verify_jws("k1", &input1, &sig1).is_ok());
    assert_eq!(keys.current_kid(), "k1");
    assert_eq!(keys.previous_kid(), None);

    keys.replace(key_set("k2", 2));
    assert_eq!(keys.current_kid(), "k2");
    assert_eq!(keys.previous_kid().as_deref(), Some("k1"));
    assert!(keys.verify_jws("k1", &input1, &sig1).is_ok());
    assert!(keys.verify_jws("k2", &input2, &sig2).is_ok());

    clock.advance(ChronoDuration::hours(24) - ChronoDuration::seconds(1));
    assert!(
        keys.verify_jws("k1", &input1, &sig1).is_ok(),
        "the previous key must keep verifying for 24 hours"
    );

    clock.advance(ChronoDuration::seconds(1));
    let err = keys
        .verify_jws("k1", &input1, &sig1)
        .expect_err("the previous key must be rejected after 24 hours");
    assert_eq!(err.status(), 401);
    assert_eq!(keys.previous_kid(), None);
    assert!(
        keys.verify_jws("k2", &input2, &sig2).is_ok(),
        "the current key keeps verifying"
    );
}

// trace: PF-T14, ATH-07, DEC-PF-11, SAD-15.1, K-03
#[test]
fn ath_07_replace_is_atomic_under_concurrent_verification() {
    let clock = FixedClock::new("2026-12-27T12:00:00Z");
    let keys = Arc::new(VerificationKeys::new(key_set("k1", 1), clock.clone()));
    let issuer1 = TestIssuer::with_seed("k1", 1);
    let signer1 = TokenSigner::new(key_set("k1", 1));
    let claims = standard_claims(&issuer1, clock.now(), "tok-concurrent");
    let token = signer1.sign_access(&claims).expect("sign token");
    let (input, signature) = signing_input_and_signature(&token);

    let barrier = Arc::new(Barrier::new(5));
    let mut verifiers = Vec::new();
    for _ in 0..4 {
        let keys = Arc::clone(&keys);
        let input = input.clone();
        let signature = signature.clone();
        let barrier = Arc::clone(&barrier);
        verifiers.push(std::thread::spawn(move || {
            barrier.wait();
            for _ in 0..2_000 {
                assert!(
                    keys.verify_jws("k1", &input, &signature).is_ok(),
                    "atomic replace must never leave a verification gap for the previous key"
                );
            }
        }));
    }
    let replacer = {
        let keys = Arc::clone(&keys);
        let barrier = Arc::clone(&barrier);
        std::thread::spawn(move || {
            barrier.wait();
            keys.replace(key_set("k2", 2));
        })
    };
    for verifier in verifiers {
        verifier.join().expect("verifier thread");
    }
    replacer.join().expect("replacer thread");
    assert_eq!(keys.current_kid(), "k2");
    assert_eq!(keys.previous_kid().as_deref(), Some("k1"));
}

// trace: PF-T14, ATH-12.5, DEC-PF-06, SAD-15.1, K-03
#[tokio::test]
async fn ath_12_5_nonce_rolls_over_window_boundary_without_openbao() {
    let bed = TestBed::new("2026-12-27T12:02:00Z");
    let first = bed.nonces.current_nonce().expect("current nonce");
    bed.clock.advance(ChronoDuration::seconds(300));
    let second = bed.nonces.current_nonce().expect("current nonce");

    assert_ne!(first, second, "a new window derives a new Nonce");
    assert_eq!(
        bed.nonces.verify(&first).expect("nonce verdict"),
        NonceVerdict::PreviousWindow
    );
    assert_eq!(
        bed.nonces.verify(&second).expect("nonce verdict"),
        NonceVerdict::Valid
    );

    let req = bed.valid_request("tok-roll", "proof-roll");
    authenticate(&req, &bed.deps)
        .await
        .expect("a fresh Nonce after rollover authenticates");
}

// trace: PF-T14, ATH-12.5, DEC-PF-06, SAD-15.1, K-03
#[test]
fn ath_12_5_nonce_crosses_24h_derivation_boundary() {
    let bed = TestBed::new("2026-12-27T12:00:00Z");
    let day_one = bed.nonces.current_nonce().expect("current nonce");
    assert!(!day_one.is_empty());

    bed.clock.advance(ChronoDuration::hours(24));
    let day_two = bed.nonces.current_nonce().expect("current nonce");

    assert_ne!(
        day_one, day_two,
        "the daily derivation boundary yields a new Nonce"
    );
    assert_eq!(
        bed.nonces.verify(&day_two).expect("nonce verdict"),
        NonceVerdict::Valid
    );
    assert!(!bed.nonces.is_valid(&day_one).expect("nonce validity"));
}

// trace: PF-T14, ATH-14, DEC-PF-01, SAD-15.1, K-03
#[test]
fn ath_14_token_signer_verifies_with_verification_keys_and_jose_reference() {
    let bed = TestBed::new("2026-12-27T12:00:00Z");
    // The independent `jose` reference checks `exp` against the real wall
    // clock (`jwtVerify` has no injected date here), so the parity token is
    // issued at the real current instant.
    let claims = standard_claims(&bed.issuer, chrono::Utc::now(), "tok-jose");
    let signer = bed.signer();
    let token = signer
        .sign_access(&claims)
        .expect("TokenSigner signs the access token");

    let header = jws_header(&token);
    assert_eq!(
        header.get("alg").and_then(serde_json::Value::as_str),
        Some("ES256")
    );
    assert_eq!(
        header.get("kid").and_then(serde_json::Value::as_str),
        Some("k1")
    );

    let keys = VerificationKeys::new(key_set("k1", 1), bed.clock.clone());
    let (input, signature) = signing_input_and_signature(&token);
    keys.verify_jws("k1", &input, &signature)
        .expect("VerificationKeys accepts the TokenSigner output");

    let reference = ums_test_kit::jose::verify(&json!({
        "jwk": bed.issuer.public_jwk(),
        "token": token,
    }))
    .expect("independent node jose reference runs");
    assert_eq!(
        reference.pointer("/token/ok"),
        Some(&serde_json::Value::Bool(true)),
        "jose@6.3.1 must verify the TokenSigner output: {reference}"
    );
    assert_eq!(
        reference
            .pointer("/token/payload/sub")
            .and_then(serde_json::Value::as_str),
        Some(USER)
    );
    assert_eq!(
        reference
            .pointer("/token/payload/tid")
            .and_then(serde_json::Value::as_str),
        Some(TENANT_A)
    );
    assert_eq!(
        reference
            .pointer("/token/payload/cnf/jkt")
            .and_then(serde_json::Value::as_str),
        Some(bed.issuer.jkt().as_str())
    );
    assert_eq!(
        reference
            .pointer("/token/protectedHeader/kid")
            .and_then(serde_json::Value::as_str),
        Some("k1")
    );

    // The wrong public key must not verify the same token.
    let wrong = ums_test_kit::jose::verify(&json!({
        "jwk": TestIssuer::with_seed("k1", 2).public_jwk(),
        "token": token,
    }))
    .expect("independent node jose reference runs");
    assert_eq!(
        wrong.pointer("/token/ok"),
        Some(&serde_json::Value::Bool(false)),
        "jose@6.3.1 must reject the token under another key: {wrong}"
    );
}

// trace: PF-T14, CFG-06, SAD-15.1
#[test]
fn cfg_06_authn_key_types_zeroize_on_drop() {
    assert_zeroize_on_drop::<KeySet>();
    assert_zeroize_on_drop::<ums_authn::NonceIssuer>();
    assert_zeroize_on_drop::<Secret<Vec<u8>>>();
}
