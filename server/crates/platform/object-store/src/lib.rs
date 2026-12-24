//! `ums-object-store` — S3 interface and end-to-end encryption.
//!
//! PF-T15 scope (plan §5.8, SAD v3.2 §15.4, §18.7, §25.2; ADR-32, ADR-45,
//! ADR-51; `DEC-PF-15`, `DEC-PF-17`): the S3 interface in code, presigned URLs
//! for buckets explicitly marked unencrypted, and DEK/KEK encryption with a
//! per-tenant KEK in OpenBao Transit.
//!
//! RED phase: public contracts and compiling stubs only
//! (`// TODO(PF-T15 green)`); no S3 or Transit behaviour is implemented yet.
#![forbid(unsafe_code)]
// Phase 0 crates encode SAD §10.3/§10.5 dependency edges; declared-but-unused
// dependencies remain intentional for the platform edges.
#![allow(unused_crate_dependencies)]

mod bucket;
mod error;
mod key;
mod sealed;
mod store;
mod wrapper;

pub use bucket::Bucket;
pub use error::{StoreError, WrapError, WRAP_RETRY_AFTER_SECONDS};
pub use key::{Key, MAX_KEY_BYTES};
pub use sealed::{
    open_object, seal_object, Sealed, Url, Wrapped, ENVELOPE_ALG, ENVELOPE_SCHEMA_VERSION,
};
pub use store::{ObjectStore, S3ObjectStore, PRESIGN_MAX_TTL};
pub use wrapper::{KeyWrapper, OpenBaoKeyWrapper};

/// Structural marker for a capability owned by `ums-object-store`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ObjectStoreCapability;

/// Capability marker used by `xtask check-arch` to prove the crate is a real unit.
pub const CAPABILITY: &str = "object-store";
