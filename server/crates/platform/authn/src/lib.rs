//! `ums-authn` — ES256 verification, DPoP, Nonce, revocation and
//! `RequestContext` (PF-T14, plan §5.12; SAD v3.2 §15.1, §7.4.1, §7.4.3).
//!
//! RED phase: public contracts and compiling stubs only
//! (`// TODO(PF-T14 green)`); no behaviour is implemented yet.
#![forbid(unsafe_code)]
// Phase 0 crates encode SAD §10.3/§10.5 dependency edges; declared-but-unused
// dependencies remain intentional for the platform edges.
#![allow(unused_crate_dependencies)]

mod authenticate;
mod clock;
mod error;
mod jti;
mod keys;
mod nonce;
mod purge;
mod revocation;
mod scope;
mod signer;

pub use authenticate::{
    authenticate, AuthnDeps, RequestContext, RequestParts, ACCESS_TOKEN_LIFETIME_SECS,
    MAX_IAT_SKEW_SECS,
};
pub use clock::{AuthnClock, SystemClock};
pub use error::{AuthnError, JtiError, KeyError, ScopeError, SignError};
pub use jti::{DpopJtiStore, JtiStore, DPOP_JTI_TTL};
pub use keys::{
    KeySet, OpenBaoSigningKeySource, RotationOutcome, SigningKeySource, VerificationKeys,
    PREVIOUS_KEY_VALIDITY,
};
pub use nonce::{NonceIssuer, NonceVerdict, NONCE_WINDOW};
pub use purge::{purge_security_tables, PurgeReport, JTI_PURGE_AFTER, REVOCATION_PURGE_AFTER};
pub use revocation::{RevocationList, REVOCATION_RETENTION, TOKENS_REVOKED_CHANNEL};
pub use scope::{
    CachedPermissionScopeSource, IdentityScopeBackend, PermissionLevel, PermissionScope,
    PermissionScopeSource, PERMISSION_CHANGED_CHANNEL, PERMISSION_SCOPE_TTL as SCOPE_LRU_TTL,
};
pub use signer::{AccessClaims, ClientKind, Confirmation, DeviceKind, TokenSigner};

/// Structural marker for a capability owned by `ums-authn`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AuthnCapability;

/// Capability marker used by `xtask check-arch` to prove the crate is a real unit.
pub const CAPABILITY: &str = "authn";
