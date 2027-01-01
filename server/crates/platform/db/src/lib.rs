//! `ums-db` — module pools, `tenant_tx()`, P-05 guard, leases and transaction locks.
//!
//! PF-T06/T07/T08 (plan §5.6; SAD v3.2 §11.3, §12.3, §13.1–13.3).
#![forbid(unsafe_code)]
#![allow(unused_crate_dependencies)]

mod error;
mod guard;
pub mod lease;
mod pool;
pub mod tx;

pub use error::DbError;
pub use guard::{
    assert_outside_tx, in_tx_scope, p05_metrics, p05_mode, set_p05_mode, InTxScope, P05Mode,
};
pub use pool::{ModuleName, ModulePool, PoolRegistry, PoolSpec, Tx, TxProfile};
pub use tx::{background_tx, tenant_tx, TenantTx, TxContext};
