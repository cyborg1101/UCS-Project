//! `S-07` platform-part tests for `ums-authn` (`ATH-12.6`, `ATH-12.10`;
//! plan §5.16; SAD v3.2 §15.9, §15.12, §15.1; `DEC-PF-11`, `DEC-PF-15`).
//!
//! `ATH-12.1..12.5`, `ATH-12.7` and `ATH-12.9` run in the Compose suite; the
//! issuance/refresh/write harnesses live in `ums-system-tests`.
//! `ATH-12.8` is BLOCKED on `PF-T18` (`ums-realtime` `TicketSigner`) and is
//! recorded in `docs/where_we_are/in_building/ums-authn/Issues.md`.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

mod common;

use std::sync::Arc;
use std::time::Duration;

use ums_authn::{
    authenticate, KeyError, OpenBaoSigningKeySource, RotationOutcome, TokenSigner, VerificationKeys,
};
use ums_config::{OpenBaoSource, Secret};
use ums_observability::metrics::Metrics;
use ums_test_kit::issuer::TestIssuer;

use common::*;

const OPENBAO_REJECTED_METRIC: &str = "ucs_openbao_rejected_operations_total";

fn unreachable_openbao_source() -> Arc<OpenBaoSource> {
    Arc::new(
        OpenBaoSource::new(
            "http://127.0.0.1:1",
            Secret::new(b"test-openbao-token".to_vec()),
            "secret",
        )
        .with_timeout(Duration::from_millis(500)),
    )
}

fn metric_value(rendered: &str, name: &str) -> f64 {
    rendered
        .lines()
        .find_map(|line| {
            line.strip_prefix(name)
                .and_then(|rest| rest.trim().parse::<f64>().ok())
        })
        .unwrap_or(0.0)
}

// trace: PF-T14, ATH-12.6, S-07, SAD-15.9, SAD-15.12, DEC-PF-11, K-03
#[tokio::test]
async fn ath_12_6_rotation_deferred_during_outage_and_metric_raised() {
    let clock = FixedClock::new("2026-12-27T12:00:00Z");
    let keys = VerificationKeys::new(key_set("k1", 1), clock.clone());
    keys.replace(key_set("k2", 2));
    assert_eq!(keys.current_kid(), "k2");
    assert_eq!(keys.previous_kid().as_deref(), Some("k1"));

    let issuer = TestIssuer::with_seed("k1", 1);
    let claims1 = standard_claims(&issuer, clock.now(), "tok-rot-k1");
    let claims2 = standard_claims(&issuer, clock.now(), "tok-rot-k2");
    let token1 = TokenSigner::new(key_set("k1", 1))
        .sign_access(&claims1)
        .expect("sign k1 token");
    let token2 = TokenSigner::new(key_set("k2", 2))
        .sign_access(&claims2)
        .expect("sign k2 token");
    let (input1, sig1) = signing_input_and_signature(&token1);
    let (input2, sig2) = signing_input_and_signature(&token2);
    assert!(keys.verify_jws("k1", &input1, &sig1).is_ok());
    assert!(keys.verify_jws("k2", &input2, &sig2).is_ok());

    let source = OpenBaoSigningKeySource::new(
        unreachable_openbao_source(),
        "ucs-signing-key",
        "k3",
        "vault:v1:not-a-real-ciphertext",
    );
    let metrics = Metrics::new();

    let reason = match keys.rotate_from(&source, &metrics).await {
        RotationOutcome::Deferred { reason } => reason,
        RotationOutcome::Replaced { kid } => {
            panic!("rotation must be deferred while OpenBao is down, but replaced with {kid}")
        }
    };
    assert!(
        matches!(reason, KeyError::Unavailable(_) | KeyError::Rejected { .. }),
        "an outage is classified as unavailable/rejected, got {reason:?}"
    );

    // Nothing was applied partially: current and previous keys keep verifying.
    assert_eq!(keys.current_kid(), "k2");
    assert_eq!(keys.previous_kid().as_deref(), Some("k1"));
    assert!(
        keys.verify_jws("k1", &input1, &sig1).is_ok(),
        "the previous key still verifies after a deferred rotation"
    );
    assert!(
        keys.verify_jws("k2", &input2, &sig2).is_ok(),
        "the current key still verifies after a deferred rotation"
    );

    let rendered = metrics.render_prometheus();
    assert!(
        metric_value(&rendered, OPENBAO_REJECTED_METRIC) >= 1.0,
        "a deferred rotation must raise {OPENBAO_REJECTED_METRIC}: {rendered}"
    );
}

// trace: PF-T14, ATH-12.10, S-07, SAD-15.9, SAD-15.12, DEC-PF-15, K-03
#[tokio::test]
async fn ath_12_10_authentication_and_signing_unaffected_during_openbao_outage() {
    let bed = TestBed::new("2026-12-27T12:00:00Z");

    // The OpenBao outage is real: a key load from it fails.
    let source = OpenBaoSigningKeySource::new(
        unreachable_openbao_source(),
        "ucs-signing-key",
        "k9",
        "vault:v1:not-a-real-ciphertext",
    );
    let metrics = Metrics::new();
    let deferred = matches!(
        bed.deps.keys.rotate_from(&source, &metrics).await,
        RotationOutcome::Deferred { .. }
    );
    assert!(
        deferred,
        "OpenBao is unreachable during the simulated outage"
    );

    // Authentication needs only in-memory keys, Nonce, revocation and jti.
    let req = bed.valid_request("tok-outage", "proof-outage");
    let ctx = authenticate(&req, &bed.deps)
        .await
        .expect("authentication must not depend on OpenBao");
    assert_eq!(ctx.user_id, uuid::Uuid::parse_str(USER).unwrap());

    // Token signing is in-memory too.
    let claims = bed.claims("tok-sign-outage");
    let token = bed
        .signer()
        .sign_access(&claims)
        .expect("TokenSigner signs without OpenBao");
    let (input, signature) = signing_input_and_signature(&token);
    bed.deps
        .keys
        .verify_jws("k1", &input, &signature)
        .expect("the token signed during the outage verifies on in-memory keys");
}
