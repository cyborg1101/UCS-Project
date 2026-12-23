//! `CRY-05`: HKDF and HMAC match the RFC 5869 and RFC 4231 vectors.
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;

use common::{hex_decode, hex_encode};
use ums_config::Secret;
use ums_crypto::{
    hkdf_sha256, hkdf_sha256_expand, hkdf_sha256_extract, hmac_sha256, hmac_sha256_verify,
};

fn secret(bytes: Vec<u8>) -> Secret<Vec<u8>> {
    Secret::new(bytes)
}

fn check_hmac(key: Vec<u8>, data: &[u8], expected_hex: &str) {
    let expected = hex_decode(expected_hex);
    let actual = hmac_sha256(&secret(key.clone()), data);
    assert_eq!(
        &actual[..expected.len()],
        expected.as_slice(),
        "HMAC-SHA256 mismatch for key length {} and data length {}",
        key.len(),
        data.len()
    );
    assert!(
        hmac_sha256_verify(&secret(key), data, &expected),
        "verification must accept the RFC tag/prefix"
    );
}

// trace: PF-T04, CRY-05, RFC-4231
#[test]
fn cry_05_hmac_sha256_rfc4231_test_cases() {
    // Test Case 1
    check_hmac(
        vec![0x0b; 20],
        b"Hi There",
        "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7",
    );
    // Test Case 2
    check_hmac(
        b"Jefe".to_vec(),
        b"what do ya want for nothing?",
        "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843",
    );
    // Test Case 3
    check_hmac(
        vec![0xaa; 20],
        &[0xdd; 50],
        "773ea91e36800e46854db8ebd09181a72959098b3ef8c122d9635514ced565fe",
    );
    // Test Case 4: key 0x01..0x19 (25 bytes), data 50 x 0xcd
    check_hmac(
        (1_u8..=25).collect(),
        &[0xcd; 50],
        "82558a389a443c0ea4cc819899f2083a85f0faa3e578f8077a2e3ff46729665b",
    );
    // Test Case 5: output truncated to 128 bits by the RFC (left 16 bytes)
    check_hmac(
        vec![0x0c; 20],
        b"Test With Truncation",
        "a3b6167473100ee06e0c796c2955552b",
    );
    // Test Case 6: key 131 bytes
    check_hmac(
        vec![0xaa; 131],
        b"Test Using Larger Than Block-Size Key - Hash Key First",
        "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54",
    );
    // Test Case 7: key and data larger than block size
    check_hmac(
        vec![0xaa; 131],
        b"This is a test using a larger than block-size key and a larger than block-size data. The key needs to be hashed before being used by the HMAC algorithm.",
        "9b09ffa71b942fcb27635fbcd5b0e944bfdc63644f0713938a7f51535c3a35e2",
    );
}

// trace: PF-T04, CRY-05, RFC-4231
#[test]
fn cry_05_hmac_verify_rejects_wrong_and_invalid_tags() {
    let key = secret(vec![0x0b; 20]);
    let data = b"Hi There";
    let valid = hex_decode("b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7");
    assert!(hmac_sha256_verify(&key, data, &valid));

    let mut tampered = valid.clone();
    tampered[0] ^= 0x01;
    assert!(!hmac_sha256_verify(&key, data, &tampered));
    assert!(!hmac_sha256_verify(&key, data, &[]));
    assert!(!hmac_sha256_verify(&key, data, &[0_u8; 33]));
    assert!(!hmac_sha256_verify(&key, b"Hi There!", &valid));
}

struct HkdfCase {
    ikm: Vec<u8>,
    salt: Vec<u8>,
    info: Vec<u8>,
    prk_hex: &'static str,
    okm_hex: &'static str,
}

fn check_hkdf(case: &HkdfCase) {
    let ikm = secret(case.ikm.clone());
    let prk = hkdf_sha256_extract(&case.salt, &ikm);
    assert_eq!(hex_encode(prk.expose()), case.prk_hex, "PRK mismatch");

    let okm_len = case.okm_hex.len() / 2;
    let mut okm = vec![0_u8; okm_len];
    hkdf_sha256_expand(&prk, &case.info, &mut okm).expect("expand OKM");
    assert_eq!(hex_encode(&okm), case.okm_hex, "OKM mismatch");

    let key = hkdf_sha256(&ikm, &case.salt, &case.info).expect("derive 32-byte key");
    assert_eq!(
        &key.expose()[..],
        &okm[..32],
        "32-byte convenience mismatch"
    );
}

// trace: PF-T04, CRY-05, RFC-5869
#[test]
fn cry_05_hkdf_sha256_rfc5869_appendix_a_sha256_cases() {
    // A.1: basic test case with SHA-256
    check_hkdf(&HkdfCase {
        ikm: vec![0x0b; 22],
        salt: (0_u8..=0x0c).collect(),
        info: vec![0xf0, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9],
        prk_hex: "077709362c2e32df0ddc3f0dc47bba6390b6c73bb50f9c3122ec844ad7c2b3e5",
        okm_hex:
            "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865",
    });

    // A.2: longer inputs/outputs (L = 82)
    check_hkdf(&HkdfCase {
        ikm: (0_u8..80).collect(),
        salt: (0x60_u8..=0xaf).collect(),
        info: (0xb0_u8..=0xff).collect(),
        prk_hex: "06a6b88c5853361a06104c9ceb35b45cef760014904671014a193f40c15fc244",
        okm_hex: "b11e398dc80327a1c8e7f78c596a49344f012eda2d4efad8a050cc4c19afa97c59045a99cac7827271cb41c65e590e09da3275600c2f09b8367793a9aca3db71cc30c58179ec3e87c14c01d5c1f3434f1d87",
    });

    // A.3: zero-length salt and info
    check_hkdf(&HkdfCase {
        ikm: vec![0x0b; 22],
        salt: Vec::new(),
        info: Vec::new(),
        prk_hex: "19ef24a32c717b167f33a91d6f648bdf96596776afdb6377ac434c1c293ccb04",
        okm_hex:
            "8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d9d201395faa4b61a96c8",
    });
}

// trace: PF-T04, CRY-05, RFC-5869
#[test]
fn cry_05_hkdf_rejects_oversized_output() {
    let ikm = secret(vec![0x0b; 22]);
    let prk = hkdf_sha256_extract(&[], &ikm);
    let mut too_long = vec![0_u8; 255 * 32 + 1];
    assert_eq!(
        hkdf_sha256_expand(&prk, &[], &mut too_long),
        Err(ums_crypto::CryptoError::InvalidKey)
    );
}
