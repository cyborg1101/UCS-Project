//! `PID-02`: `decode(encode(x)) == x`.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use proptest::prelude::*;
use ums_config::Secret;
use ums_public_id::{PublicIdCodec, TenantRef};
use uuid::Uuid;

proptest! {
    // trace: PF-T05, PID-02, SAD-12.3-AC-039
    #[test]
    fn pid_02_encode_decode_roundtrip(
        code in "[A-Z]{2}",
        tenant_bytes in proptest::array::uniform16(any::<u8>()),
        entity_bytes in proptest::array::uniform16(any::<u8>()),
    ) {
        let key = Secret::new((0_u8..32).collect::<Vec<u8>>());
        let codec = PublicIdCodec::new(key);
        let tenant = TenantRef::new(&code, Uuid::from_bytes(tenant_bytes))
            .expect("valid two-letter tenant code");
        let entity = Uuid::from_bytes(entity_bytes);

        let encoded = codec.encode(&tenant, entity);
        prop_assert_eq!(
            encoded.as_str().len(),
            41,
            "encoded id {:?} must be 41 chars",
            encoded.as_str()
        );
        prop_assert!(
            encoded.as_str().starts_with(&code),
            "encoded id {:?} must start with tenant code {code:?}",
            encoded.as_str()
        );
        prop_assert!(
            encoded
                .as_str()
                .bytes()
                .skip(2)
                .all(|byte| byte.is_ascii_uppercase() || (b'2'..=b'7').contains(&byte)),
            "encoded id {:?} must use only uppercase A-Z2-7 after the tenant code",
            encoded.as_str()
        );

        let decoded = codec.decode(&tenant, encoded.as_str());
        prop_assert_eq!(
            decoded,
            Ok(entity),
            "decode(encode(x)) must return the original UUID; encoded was {:?}",
            encoded.as_str()
        );
    }
}
