//! `CRY-04`: AEAD: a different AAD fails to open (plus round-trip and tamper
//! checks).
#![allow(clippy::expect_used, clippy::unwrap_used)]

use ums_crypto::{aead_open, aead_seal, CryptoError, Dek, Sealed};

// trace: PF-T04, CRY-04, SAD-15.4
#[test]
fn cry_04_aead_round_trip() {
    let dek = Dek::generate().expect("generate DEK");
    let plaintext = b"object bytes from the object store";
    let sealed = aead_seal(&dek, b"object-aad", plaintext).expect("seal");
    let opened = aead_open(&dek, b"object-aad", &sealed).expect("open");
    assert_eq!(opened, plaintext);
}

// trace: PF-T04, CRY-04, SAD-15.4
#[test]
fn cry_04_aead_different_aad_fails() {
    let dek = Dek::from_bytes([7_u8; 32]);
    let sealed = aead_seal(&dek, b"aad-one", b"secret payload").expect("seal");
    assert_eq!(
        aead_open(&dek, b"aad-two", &sealed),
        Err(CryptoError::DecryptionFailed)
    );
}

// trace: PF-T04, CRY-04, SAD-15.4
#[test]
fn cry_04_aead_tamper_wrong_key_and_nonce_freshness() {
    let dek = Dek::from_bytes([7_u8; 32]);
    let sealed = aead_seal(&dek, b"aad", b"secret payload").expect("seal");

    let mut ciphertext = sealed.ciphertext().to_vec();
    ciphertext[0] ^= 0x01;
    let tampered = Sealed::new(*sealed.nonce(), ciphertext);
    assert_eq!(
        aead_open(&dek, b"aad", &tampered),
        Err(CryptoError::DecryptionFailed)
    );

    let mut nonce = *sealed.nonce();
    nonce[0] ^= 0x01;
    let nonce_changed = Sealed::new(nonce, sealed.ciphertext().to_vec());
    assert_eq!(
        aead_open(&dek, b"aad", &nonce_changed),
        Err(CryptoError::DecryptionFailed)
    );

    let other_dek = Dek::from_bytes([8_u8; 32]);
    assert_eq!(
        aead_open(&other_dek, b"aad", &sealed),
        Err(CryptoError::DecryptionFailed)
    );

    let second = aead_seal(&dek, b"aad", b"secret payload").expect("seal again");
    assert_ne!(
        sealed.nonce(),
        second.nonce(),
        "each seal must use a fresh random nonce"
    );
}

// trace: PF-T04, CRY-04, SAD-15.4
#[test]
fn cry_04_aead_empty_plaintext_round_trip() {
    let dek = Dek::from_bytes([9_u8; 32]);
    let sealed = aead_seal(&dek, b"", b"").expect("seal empty");
    let opened = aead_open(&dek, b"", &sealed).expect("open empty");
    assert!(opened.is_empty());
}

// trace: PF-T15, CRY-04, CRY-07, CFG-06, SAD-15.4
#[test]
fn cry_04_dek_secret_bytes_round_trip_and_length_check() {
    use ums_config::Secret;

    let dek = Dek::from_bytes([0x2a_u8; 32]);
    assert_eq!(dek.expose_bytes(), &[0x2a_u8; 32]);

    let rebuilt =
        Dek::from_secret_bytes(Secret::new(vec![0x2a_u8; 32])).expect("32 bytes form a DEK");
    let sealed = aead_seal(&rebuilt, b"aad", b"payload").expect("seal with rebuilt DEK");
    assert_eq!(
        aead_open(&dek, b"aad", &sealed).expect("original DEK opens it"),
        b"payload"
    );

    assert!(matches!(
        Dek::from_secret_bytes(Secret::new(vec![0_u8; 31])),
        Err(CryptoError::InvalidKey)
    ));
    assert!(matches!(
        Dek::from_secret_bytes(Secret::new(vec![0_u8; 33])),
        Err(CryptoError::InvalidKey)
    ));
}
