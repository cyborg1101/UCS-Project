//! Non-critical rate limits with a local fallback (SAD 11.2, 14.4; plan 5.7).
//!
//! Limits are configurable per tenant (`NFR-SCL-002`). When Valkey fails, a
//! local per-instance limit applies and never becomes unlimited (SAD 11.2,
//! 14.4; `CCH-05`).

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime};

use crate::{Cache, CacheClock, CacheKey, Ttl};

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
        match self {
            Self::Sync => SYNC_DEFAULT_PER_MINUTE,
            Self::Api => API_DEFAULT_PER_MINUTE,
            Self::PaymentUpload => PAYMENT_UPLOAD_DEFAULT_PER_HOUR,
            Self::WsTicket => WS_TICKET_DEFAULT_PER_MINUTE,
            Self::PortalCode => PORTAL_CODE_DEFAULT_PER_MINUTE,
            Self::LoginAllowedNat => LOGIN_ALLOWED_NAT_DEFAULT_PER_MINUTE,
            Self::LoginOther => LOGIN_OTHER_DEFAULT_PER_MINUTE,
        }
    }

    /// The window length of this class (60 s per minute; 1 h for payment uploads).
    #[must_use]
    pub fn window(self) -> Duration {
        match self {
            Self::PaymentUpload => Duration::from_secs(3_600),
            Self::Sync
            | Self::Api
            | Self::WsTicket
            | Self::PortalCode
            | Self::LoginAllowedNat
            | Self::LoginOther => Duration::from_secs(60),
        }
    }

    /// The stable key entity segment for this class (SAD 14.2).
    #[must_use]
    pub fn entity(self) -> &'static str {
        match self {
            Self::Sync => "sync",
            Self::Api => "api",
            Self::PaymentUpload => "payment_upload",
            Self::WsTicket => "ws_ticket",
            Self::PortalCode => "portal_code",
            Self::LoginAllowedNat => "login_allowed_nat",
            Self::LoginOther => "login_other",
        }
    }
}

/// Per-tenant rate-limit overrides (SAD 11.2, NFR-SCL-002).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RateLimitConfig {
    overrides: HashMap<(String, RateLimitClass), u32>,
}

impl RateLimitConfig {
    /// An empty configuration using the SAD 11.2 defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Override the limit for `(tenant_id, class)`.
    #[must_use]
    pub fn with_override(mut self, tenant_id: &str, class: RateLimitClass, limit: u32) -> Self {
        self.overrides.insert((tenant_id.to_string(), class), limit);
        self
    }

    /// The effective limit for `(tenant_id, class)`: override, else class default.
    #[must_use]
    pub fn limit_for(&self, tenant_id: &str, class: RateLimitClass) -> u32 {
        self.overrides
            .get(&(tenant_id.to_string(), class))
            .copied()
            .unwrap_or_else(|| class.default_limit())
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

#[derive(Debug, Clone, Copy)]
struct LocalWindow {
    started_at: SystemTime,
    used: u64,
}

/// Prune expired local windows once the map reaches this many entries, so the
/// fallback map stays bounded when a long-lived role sees many subjects.
const LOCAL_WINDOW_PRUNE_THRESHOLD: usize = 4_096;
/// Hard cap for live local windows; a new subject beyond the cap is denied
/// (fail closed, never unlimited) until windows expire and are pruned.
const LOCAL_WINDOW_HARD_CAP: usize = 65_536;

fn prune_expired_windows(
    windows: &mut HashMap<(RateLimitClass, String, String), LocalWindow>,
    now: SystemTime,
) {
    windows.retain(|(class, _, _), state| {
        now.duration_since(state.started_at)
            .unwrap_or(Duration::ZERO)
            < class.window()
    });
}

/// Rate limiter backed by Valkey with a local fallback when Valkey fails
/// (SAD 11.2, 14.4).
pub struct RateLimiter {
    remote: Option<Arc<dyn Cache>>,
    config: RateLimitConfig,
    clock: Arc<dyn CacheClock>,
    env: String,
    local: Mutex<HashMap<(RateLimitClass, String, String), LocalWindow>>,
}

impl fmt::Debug for RateLimiter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RateLimiter")
            .field("remote", &self.remote.is_some())
            .field("config", &self.config)
            .field("clock", &self.clock)
            .field("env", &self.env)
            .finish_non_exhaustive()
    }
}

fn retry_after_seconds(window: Duration) -> u32 {
    let whole = window.as_secs();
    let rounded = if window.subsec_nanos() > 0 {
        whole.saturating_add(1)
    } else {
        whole
    };
    u32::try_from(rounded.max(1)).unwrap_or(u32::MAX)
}

fn decision_for_used(limit: u32, used: u64, retry_after: u32) -> RateLimitDecision {
    if used <= u64::from(limit) {
        let used_u32 = u32::try_from(used).unwrap_or(limit);
        RateLimitDecision {
            allowed: true,
            limit,
            remaining: limit.saturating_sub(used_u32),
            retry_after_seconds: None,
        }
    } else {
        RateLimitDecision {
            allowed: false,
            limit,
            remaining: 0,
            retry_after_seconds: Some(retry_after),
        }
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
            remote,
            config,
            clock,
            env: env.to_string(),
            local: Mutex::new(HashMap::new()),
        }
    }

    /// Check one request against `class` for `(tenant_id, subject)` (`CCH-04`).
    pub async fn check(
        &self,
        class: RateLimitClass,
        tenant_id: &str,
        subject: &str,
    ) -> RateLimitDecision {
        let limit = self.config.limit_for(tenant_id, class);
        let window = class.window();

        if let Some(remote) = self.remote.as_ref() {
            let key = CacheKey::new(
                &self.env,
                "ratelimit",
                tenant_id,
                class.entity(),
                subject,
                1,
            );
            let ttl = Ttl::new(window);
            match (key, ttl) {
                (Ok(key), Ok(ttl)) => match remote.incr_window(&key, ttl).await {
                    Ok(count) => {
                        let used = u64::try_from(count).unwrap_or(u64::MAX);
                        return decision_for_used(limit, used, retry_after_seconds(window));
                    }
                    Err(error) => {
                        tracing::warn!(
                            %error,
                            class = class.entity(),
                            "rate limiter remote check failed; using the local fallback"
                        );
                    }
                },
                (Err(error), _) | (_, Err(error)) => {
                    tracing::warn!(
                        %error,
                        class = class.entity(),
                        subject,
                        "invalid rate-limit key or TTL; using the local fallback"
                    );
                }
            }
        }

        self.check_local(class, tenant_id, subject, limit, window)
    }

    fn check_local(
        &self,
        class: RateLimitClass,
        tenant_id: &str,
        subject: &str,
        limit: u32,
        window: Duration,
    ) -> RateLimitDecision {
        let now = self.clock.now();
        let key = (class, tenant_id.to_string(), subject.to_string());
        let mut guard = self.local.lock().unwrap_or_else(PoisonError::into_inner);
        if guard.len() >= LOCAL_WINDOW_PRUNE_THRESHOLD {
            prune_expired_windows(&mut guard, now);
        }
        if !guard.contains_key(&key) && guard.len() >= LOCAL_WINDOW_HARD_CAP {
            drop(guard);
            return RateLimitDecision {
                allowed: false,
                limit,
                remaining: 0,
                retry_after_seconds: Some(retry_after_seconds(window)),
            };
        }
        let state = guard.entry(key).or_insert(LocalWindow {
            started_at: now,
            used: 0,
        });
        if now
            .duration_since(state.started_at)
            .unwrap_or(Duration::ZERO)
            >= window
        {
            state.started_at = now;
            state.used = 0;
        }
        state.used = state.used.saturating_add(1);
        let used = state.used;
        let elapsed = now
            .duration_since(state.started_at)
            .unwrap_or(Duration::ZERO);
        let remaining_window = window.saturating_sub(elapsed);
        drop(guard);
        decision_for_used(limit, used, retry_after_seconds(remaining_window))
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
            let limit = self.config.limit_for(tenant_id, class);
            RateLimitDecision {
                allowed: true,
                limit,
                remaining: limit,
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

    use super::{RateLimitClass, RateLimitConfig, RateLimiter, LOCAL_WINDOW_PRUNE_THRESHOLD};
    use crate::CacheClock;
    use std::sync::{Arc, Mutex, PoisonError};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    #[derive(Debug)]
    struct AdvancingClock {
        at: Mutex<SystemTime>,
    }

    impl AdvancingClock {
        fn new() -> Self {
            Self {
                at: Mutex::new(UNIX_EPOCH + Duration::from_secs(1_700_000_000)),
            }
        }

        fn advance(&self, by: Duration) {
            let mut at = self.at.lock().unwrap_or_else(PoisonError::into_inner);
            *at += by;
        }
    }

    impl CacheClock for AdvancingClock {
        fn now(&self) -> SystemTime {
            *self.at.lock().unwrap_or_else(PoisonError::into_inner)
        }
    }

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

    // trace: PF-T09, CCH-05, SAD-11.2, SAD-14.4
    #[test]
    fn local_fallback_windows_are_pruned_when_expired() {
        let clock = Arc::new(AdvancingClock::new());
        let limiter = RateLimiter::new(None, RateLimitConfig::new(), clock.clone(), "test");
        for index in 0..=LOCAL_WINDOW_PRUNE_THRESHOLD {
            let subject = format!("user-{index}");
            let decision = limiter.check_local(
                RateLimitClass::Api,
                "tenant-aa",
                &subject,
                120,
                Duration::from_secs(60),
            );
            assert!(
                decision.allowed,
                "a fresh local window allows the first call"
            );
        }
        clock.advance(Duration::from_secs(61));
        let decision = limiter.check_local(
            RateLimitClass::Api,
            "tenant-aa",
            "user-fresh",
            120,
            Duration::from_secs(60),
        );
        assert!(decision.allowed);
        let size = limiter
            .local
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len();
        assert!(
            size <= 1,
            "expired local windows must be pruned at the threshold, got {size}"
        );
    }
}
