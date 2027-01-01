//! Layer 6 — Tenant (SAD v3.2 §7.4.3, §15.1; invariant 3).
//!
//! The tenant scope of a request is the one inside the verified access token
//! (`ums_authn::RequestContext`). No client header, body field or query parameter
//! can set or change it: a client-supplied tenant value is never read.
//!
//! trace: PF-T17, SAD-7.4.3, SAD-15.1

use uuid::Uuid;

/// The tenant scope the server built from the verified access token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TenantContext {
    /// Tenant id from the verified access token.
    pub tenant_id: Uuid,
}
