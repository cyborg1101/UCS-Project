//! `tenancy.tenant` reader for the tenant-directory trait (`PF-T16`, `DEC-05`).
//!
//! The list is read outside any transaction on the Kernel pool (`app_kernel`
//! holds `SELECT` on `tenancy.tenant`). PF's implementation reads the technical
//! registry (`DEC-05`) and is replaced by the real module interface in P1.

use std::future::Future;
use std::pin::Pin;

use ums_db::ModulePool;
use ums_tenancy_api::{TenantDirectory, TenantDirectoryError};
use uuid::Uuid;

/// PF tenant directory backed by the technical `tenancy.tenant` table.
#[derive(Debug, Clone)]
pub struct PgTenantDirectory {
    pool: ModulePool,
}

impl PgTenantDirectory {
    /// Build the directory reader over the Kernel pool (`app_kernel`).
    #[must_use]
    pub fn new(pool: ModulePool) -> Self {
        Self { pool }
    }

    /// The pool the directory reads through.
    #[must_use]
    pub fn pool(&self) -> &ModulePool {
        &self.pool
    }
}

impl TenantDirectory for PgTenantDirectory {
    fn tenant_ids(
        &self,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<Uuid>, TenantDirectoryError>> + Send + '_>> {
        Box::pin(async { Err(TenantDirectoryError::new("not implemented")) })
    }
}
