//! `ums-tenancy-api` — public interface of the tenancy module (SAD v3.2 §10.3).
//!
//! Phase 0 scope: the trait and DTO placeholders only. Interface crates never
//! depend on sqlx/axum/Tokio IO and never on another interface crate (DR-A4).
//!
//! `PF-T16` adds the tenant-directory trait consumed by the Technical Kernel
//! timer (`SAD §7.6`, plan §5.14): the list of tenants a cross-tenant
//! scheduler iterates, read outside any transaction.
#![forbid(unsafe_code)]
// Phase 0 crates encode SAD §10.3/§10.5 dependency edges with no logic (plan
// RST-02/RST-03, NI-05); the edges are real and are enforced by `xtask
// check-arch`, so declared-but-unreferenced dependencies are intentional.
#![allow(unused_crate_dependencies)]

use std::fmt;
use std::future::Future;
use std::pin::Pin;

use uuid::Uuid;

/// Public interface implemented by `ums-tenancy` (no methods in Phase 0, NI-01).
pub trait TenancyApi: Send + Sync + 'static {}

/// Marker DTO namespace for the tenancy module's generated event payload types.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TenancyDtoNamespace;

/// Schema owned by this module per SAD §6.1.
pub const SCHEMA: &str = "tenancy";

/// Failure while reading the tenant directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TenantDirectoryError(String);

impl TenantDirectoryError {
    /// Build an error with a stable detail message.
    #[must_use]
    pub fn new(detail: impl Into<String>) -> Self {
        Self(detail.into())
    }

    /// The detail message.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TenantDirectoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "tenant directory unavailable: {}", self.0)
    }
}

impl std::error::Error for TenantDirectoryError {}

/// The list of tenants a cross-tenant scheduler iterates (`PF-T16`, plan §5.14;
/// `DEC-05`).
///
/// The list is read outside any transaction. In PF the implementation reads
/// the technical `tenancy.tenant` table (`DEC-05`) and is replaced by the real
/// module interface in P1.
pub trait TenantDirectory: Send + Sync + 'static {
    /// Every tenant that must be considered, ordered by tenant id.
    fn tenant_ids(
        &self,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<Uuid>, TenantDirectoryError>> + Send + '_>>;
}
