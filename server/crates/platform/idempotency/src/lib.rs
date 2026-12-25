//! `ums-idempotency` — idempotent command keys inside the transaction.
//!
//! PF-T10 scope (plan §5.9; SAD v3.2 §11.1, §12.3; `DEC-11` 24 h TTL;
//! `DEC-PF-05` working value (a): one `{schema}.idempotency_key` table per
//! schema, Kernel copy first).
//!
//! `claim`, `complete` and `purge_expired` work on `kernel.idempotency_key`
//! (migration `V202612251000__expand_kernel_idempotency_key.sql`) inside the
//! caller's `tenant_tx`; `purge_expired` calls the SECURITY DEFINER
//! `kernel.purge_expired_idempotency` function with an injected clock.
#![forbid(unsafe_code)]
// Phase 0 crates encode SAD §10.3/§10.5 dependency edges; declared-but-unused
// dependencies remain intentional for the platform edges.
#![allow(unused_crate_dependencies)]

mod error;
mod key;
mod store;
mod types;

pub use error::IdemError;
pub use key::{IdemKey, MAX_KEY_LEN};
pub use store::{claim, complete, purge_expired};
pub use types::{Claim, ClaimToken, StoredResponse};

/// Default idempotency-key retention in hours (`DEC-11`, approved 2026-12-18:
/// 24 h; the legacy oracle used 48 h, intentional difference `D-03`).
pub const DEFAULT_TTL_HOURS: i64 = 24;

/// Structural marker for a capability owned by `ums-idempotency` (no logic in Phase 0).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IdempotencyCapability;

/// Capability marker used by `xtask check-arch` to prove the crate is a real unit.
pub const CAPABILITY: &str = "idempotency";
