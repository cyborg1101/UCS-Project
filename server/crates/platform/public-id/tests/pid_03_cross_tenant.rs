//! `PID-03`: an identifier of another tenant returns `CrossTenant`; the upper
//! layer maps it to 403 and emits `SECURITY.CROSS_TENANT_ACCESS`.
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;

use common::{hex_decode, parse_uuid};
use ums_config::Secret;
use ums_public_id::{
    audit_code, http_status, PublicIdCodec, PublicIdError, TenantRef, AUDIT_CODE, HTTP_STATUS,
};
use uuid::Uuid;

// TEST-ONLY fixture key/value from contracts/test-vectors/public-id/cases.json.
const TEST_ONLY_KEY_HEX: &str = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";
const TENANT_A_CODE: &str = "SD";
const TENANT_A_ID: &str = "019a6f0b-7c31-7d2e-9b41-3f2c8a5d6104";
const TENANT_B_ID: &str = "019a6f0b-7c31-7d2e-9b41-3f2c8a5d6199";
const TENANT_KH_CODE: &str = "KH";
const TENANT_KH_ID: &str = "019a6f0b-7c31-7d2e-9b41-3f2c8a5d6200";
const ENTITY_UUID: &str = "019a6f0b-7c31-7d2e-9b41-3f2c8a5d6104";
const CANONICAL_TENANT_A_ID: &str = "SDAGNG6C34GF6S5G2BH4WIUXLBAQ2MYH5KWB3VVWO";

fn tenant(code: &str, id: &str) -> TenantRef {
    TenantRef::new(code, parse_uuid(id)).expect("valid fixture tenant")
}

// trace: PF-T05, PID-03, SAD-12.3-AC-039
#[test]
fn pid_03_cross_tenant_rejected_and_mapped_to_403() {
    let codec = PublicIdCodec::new(Secret::new(hex_decode(TEST_ONLY_KEY_HEX)));
    let tenant_a = tenant(TENANT_A_CODE, TENANT_A_ID);
    let tenant_b = tenant(TENANT_A_CODE, TENANT_B_ID);
    let tenant_kh = tenant(TENANT_KH_CODE, TENANT_KH_ID);
    let entity = Uuid::parse_str(ENTITY_UUID).expect("uuid");

    // Positive control: a canonical id minted for tenant A decodes for tenant A.
    assert_eq!(
        codec.decode(&tenant_a, CANONICAL_TENANT_A_ID),
        Ok(entity),
        "a canonical id minted for tenant A must decode for tenant A"
    );

    // Same tenant code, different tenant id: the recomputed hmac8 disagrees.
    let id_b = codec.encode(&tenant_b, entity);
    assert_eq!(
        id_b.as_str().len(),
        41,
        "encoder must emit a 41-character id, got {:?}",
        id_b.as_str()
    );
    assert_eq!(
        codec.decode(&tenant_a, id_b.as_str()),
        Err(PublicIdError::CrossTenant),
        "id minted for tenant B must be cross_tenant for tenant A"
    );

    // Different tenant code: a KH id decoded as SD is cross_tenant.
    let id_kh = codec.encode(&tenant_kh, entity);
    assert_eq!(
        id_kh.as_str().len(),
        41,
        "encoder must emit a 41-character id, got {:?}",
        id_kh.as_str()
    );
    assert_eq!(
        codec.decode(&tenant_a, id_kh.as_str()),
        Err(PublicIdError::CrossTenant),
        "id minted for tenant KH must be cross_tenant for tenant SD"
    );

    // Upper-layer mapping helpers (AC-039).
    assert_eq!(http_status(), 403);
    assert_eq!(http_status(), HTTP_STATUS);
    assert_eq!(audit_code(), "SECURITY.CROSS_TENANT_ACCESS");
    assert_eq!(audit_code(), AUDIT_CODE);
}
