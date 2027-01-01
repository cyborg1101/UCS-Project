//! `tenancy.tenant` reader for the tenant-directory trait (`PF-T16`, `DEC-05`).
//!
//! The list is read outside any transaction on the Kernel pool (`app_kernel`
//! holds `SELECT` on `tenancy.tenant`). Every tenant is returned regardless of
//! `status` (`ACTIVE`, `SUSPENDED`, `ARCHIVED`): retention and security purges
//! (`IDM-06`, `MSG-T08`, `MSG-T09`, `ATH-13`, `AUD-09`) remain due for
//! suspended and archived tenants as well. PF's implementation reads the
//! technical registry (`DEC-05`) and is replaced by the real module interface
//! in P1.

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
        Box::pin(async move {
            let failure = |error: ums_db::DbError| TenantDirectoryError::new(error.to_string());
            // Read outside any transaction through the platform pool reader
            // (DR-A6; SAD §7.6: the tenant list is read outside any transaction).
            let raw = self
                .pool
                .query_scalar_text(
                    "SELECT coalesce(string_agg(id::text, ',' ORDER BY id), '') \
                     FROM tenancy.tenant",
                )
                .await
                .map_err(failure)?
                .unwrap_or_default();

            let mut tenants = Vec::new();
            for part in raw.split(',') {
                let value = part.trim();
                if value.is_empty() {
                    continue;
                }
                let id = Uuid::parse_str(value)
                    .map_err(|err| TenantDirectoryError::new(err.to_string()))?;
                tenants.push(id);
            }
            Ok(tenants)
        })
    }
}
