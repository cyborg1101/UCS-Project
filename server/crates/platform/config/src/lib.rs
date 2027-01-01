//! `ums-config` — loading the configuration and OpenBao secrets at startup
//! (SAD v3.2 §12.2, §15.9; plan PF-T03 §5.2).
#![forbid(unsafe_code)]
#![allow(unused_crate_dependencies)]

pub mod middleware;
pub mod openbao;
pub mod routes;
pub mod secret;
pub mod settings;

pub use middleware::MiddlewareSettings;
pub use openbao::OpenBaoSource;
pub use routes::RouteGroups;
pub use secret::Secret;
pub use settings::{
    assert_zeroize_on_drop, load, load_with, ConfigError, DbSettings, Role, SecretSource, Settings,
};

/// Structural marker for a capability owned by `ums-config`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConfigCapability;

/// Capability marker used by `xtask check-arch` to prove the crate is a real unit.
pub const CAPABILITY: &str = "config";
