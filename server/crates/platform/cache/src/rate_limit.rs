//! Non-critical rate limits with a local fallback (SAD 11.2, 14.4; plan 5.7).
//!
//! Limits are configurable per tenant (`NFR-SCL-002`). When Valkey fails, a
//! local per-instance limit applies and never becomes unlimited (SAD 11.2,
//! 14.4; `CCH-05`).

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use crate::{Cache, CacheClock};

/// Default per-minute limit for `/sync/v1` per (tenant, device) (SAD 11.2).
pub const SYNC_DEFAULT_PER_MINUTE: u32 = 12;
/// Default per-minute limit for `/bff` and `/api` per (tenant, user) (SAD 11.2).
pub const API_DEFAULT_PER_MINUTE: u32 = 120;
/// Default per-hour limit for payment notification uploads (SAD 11.2).
pub const PAYMENT_UPLOAD_DEFAULT_PER_HOUR: u32 = 10;
/// Default per-minute limit for WS tickets (SAD 11.2).
pub const WS_TICKET_DEFAULT_PER_MINUTE: u32 = 30;
/// Default per-minute limit for hall and closing codes in the portal (SAD 11.2).
pub const PORTAL_CODE_DEFAULT_PER_MINUTE: u32 = 600;
/// Default per-minute limit for login and portal from an allowlisted NAT (SAD 11.2).
pub const LOGIN_ALLOWED_NAT_DEFAULT_PER_MINUTE: u32 = 600;
/// Default per-minute limit for login and portal from other addresses (SAD 11.2).
pub const LOGIN_OTHER_DEFAULT_PER_MINUTE: u32 = 30;

/// The rate-limit classes of SAD 11.2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RateLimitClass {
    /// `/sync/v1` per (tenant, device).
    Sync,
    /// `/bff` and `/api` per (tenant, user).
    Api,
    /// Payment notification uploads per (tenant, user).
    PaymentUpload,
    /// WS tickets per (tenant, user or proctor access).
    WsTicket,
    /// Hall and closing codes in the portal per proctor access.
    PortalCode,
    /// Login and portal from an allowlisted NAT address.
    LoginAllowedNat,
    /// Login and portal from any other address.
    LoginOther,
}

impl RateLimitClass {
    /// The SAD 11.2 default limit for this class (before per-tenant overrides).
    #[must_use]
    pub fn default_limit(self) -> u32 {
        // TODO(PF-T09 green): return the SAD 11.2 constants.
        0
    }

    /// The window length of this class (60 s per minute; 1 h for payment uploads).
    #[must_use]
    pub fn window(self) -> Duration {
        // TODO(PF-T09 green): 60 s per-minute classes, 3600 s for PaymentUpload.
        Duration::ZERO
    }

    /// The stable key entity segment for this class (SAD 14.2).
    #[must_use]
    pub fn entity(self) -> &'static str {
        // TODO(PF-T09 green): "sync", "api", "payment_upload", "ws_ticket",
        // "portal_code", "login_allowed_nat", "login_other".
        ""
    }
}

/// Per-tenant rate-limit overrides (SAD 11.2, NFR-SCL-002).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RateLimitConfig {
    // TODO(PF-T09 green): replace with the per-(tenant, class) override map.
    _overrides: (),
}

impl RateLimitConfig {
    /// An empty configuration using the SAD 11.2 defaults.
    #[must_use]
    pub fn new() -> Self {
        // TODO(PF-T09 green): backing override map.
        Self { _overrides: () }
    }

    /// Override the limit for `(tenant_id, class)`.
    #[must_use]
    pub fn with_override(self, _tenant_id: &str, _class: RateLimitClass, _limit: u32) -> Self {
        // TODO(PF-T09 green): store the per-tenant override.
        self
    }

    /// The effective limit for `(tenant_id, class)`: override, else class default.
    #[must_use]
    pub fn limit_for(&self, _tenant_id: &str, _class: RateLimitClass) -> u32 {
        // TODO(PF-T09 green): override else class.default_limit().
        0
    }
}

/// The outcome of one rate-limit check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateLimitDecision {
    /// Whether the request is allowed.
    pub allowed: bool,
    /// The effective limit of the class for this tenant.
    pub limit: u32,
    /// Remaining requests in the current window.
    pub remaining: u32,
    /// `Retry-After` seconds when denied.
    pub retry_after_seconds: Option<u32>,
}

impl RateLimitDecision {
    /// HTTP status for this decision: `429` when denied (SAD 11.1), `200` when allowed.
    #[must_use]
    pub fn status(&self) -> u16 {
        if self.allowed {
            200
        } else {
            429
        }
    }
}

/// Rate limiter backed by Valkey with a local fallback when Valkey fails
/// (SAD 11.2, 14.4).
pub struct RateLimiter {
    _remote: Option<Arc<dyn Cache>>,
    _config: RateLimitConfig,
    _clock: Arc<dyn CacheClock>,
    _env: String,
}

impl fmt::Debug for RateLimiter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RateLimiter")
            .field("remote", &self._remote.is_some())
            .field("config", &self._config)
            .field("clock", &self._clock)
            .field("env", &self._env)
            .finish()
    }
}

impl RateLimiter {
    /// Build a limiter with an optional remote cache, configuration, clock, and
    /// environment prefix for keys.
    #[must_use]
    pub fn new(
        remote: Option<Arc<dyn Cache>>,
        config: RateLimitConfig,
        clock: Arc<dyn CacheClock>,
        env: &str,
    ) -> Self {
        Self {
            _remote: remote,
            _config: config,
            _clock: clock,
            _env: env.to_string(),
        }
    }

    /// Check one request against `class` for `(tenant_id, subject)` (`CCH-04`).
    pub async fn check(
        &self,
        _class: RateLimitClass,
        _tenant_id: &str,
        _subject: &str,
    ) -> RateLimitDecision {
        // TODO(PF-T09 green): Valkey fixed-window counter; on backend failure
        // fall back to the local per-instance limit (never unlimited, CCH-05).
        RateLimitDecision {
            allowed: false,
            limit: 0,
            remaining: 0,
            retry_after_seconds: Some(1),
        }
    }

    /// Like `check`, with `exempt = true` for the `/sync/v1` delivery and
    /// return-event path, which is always allowed and consumes nothing (SAD 11.2).
    pub async fn check_exempt(
        &self,
        class: RateLimitClass,
        tenant_id: &str,
        subject: &str,
        exempt: bool,
    ) -> RateLimitDecision {
        if exempt {
            RateLimitDecision {
                allowed: true,
                limit: class.default_limit(),
                remaining: 0,
                retry_after_seconds: None,
            }
        } else {
            self.check(class, tenant_id, subject).await
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::{RateLimitClass, RateLimitConfig};
    use std::time::Duration;

    // trace: PF-T09, CCH-04, CCH-05, SAD-11.2
    #[test]
    fn rate_limit_class_defaults_match_sad_11_2() {
        assert_eq!(RateLimitClass::Sync.default_limit(), 12);
        assert_eq!(RateLimitClass::Sync.window(), Duration::from_secs(60));
        assert_eq!(RateLimitClass::Sync.entity(), "sync");

        assert_eq!(RateLimitClass::Api.default_limit(), 120);
        assert_eq!(RateLimitClass::Api.window(), Duration::from_secs(60));
        assert_eq!(RateLimitClass::Api.entity(), "api");

        assert_eq!(RateLimitClass::PaymentUpload.default_limit(), 10);
        assert_eq!(
            RateLimitClass::PaymentUpload.window(),
            Duration::from_secs(3_600)
        );
        assert_eq!(RateLimitClass::PaymentUpload.entity(), "payment_upload");

        assert_eq!(RateLimitClass::WsTicket.default_limit(), 30);
        assert_eq!(RateLimitClass::WsTicket.window(), Duration::from_secs(60));
        assert_eq!(RateLimitClass::WsTicket.entity(), "ws_ticket");

        assert_eq!(RateLimitClass::PortalCode.default_limit(), 600);
        assert_eq!(RateLimitClass::PortalCode.window(), Duration::from_secs(60));
        assert_eq!(RateLimitClass::PortalCode.entity(), "portal_code");

        assert_eq!(RateLimitClass::LoginAllowedNat.default_limit(), 600);
        assert_eq!(
            RateLimitClass::LoginAllowedNat.window(),
            Duration::from_secs(60)
        );
        assert_eq!(
            RateLimitClass::LoginAllowedNat.entity(),
            "login_allowed_nat"
        );

        assert_eq!(RateLimitClass::LoginOther.default_limit(), 30);
        assert_eq!(RateLimitClass::LoginOther.window(), Duration::from_secs(60));
        assert_eq!(RateLimitClass::LoginOther.entity(), "login_other");
    }

    // trace: PF-T09, CCH-04, SAD-11.2, NFR-SCL-002
    #[test]
    fn rate_limit_config_override_applies_per_tenant_and_class() {
        let config = RateLimitConfig::new().with_override("tenant-aa", RateLimitClass::Api, 500);
        assert_eq!(config.limit_for("tenant-aa", RateLimitClass::Api), 500);
        assert_eq!(config.limit_for("tenant-bb", RateLimitClass::Api), 120);
        assert_eq!(config.limit_for("tenant-aa", RateLimitClass::Sync), 12);

        let defaulted = RateLimitConfig::default();
        assert_eq!(defaulted.limit_for("tenant-aa", RateLimitClass::Api), 120);
    }
}
