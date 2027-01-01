//! The `PF-T17` middleware settings group (`DEC-PF-18`, `DEC-PF-20`, `DEC-PF-21`).
//!
//! `ums-server` reads the route groups and the request timeout from [`Settings`]
//! instead of hard-coding them (`plan §5.14` "route prefixes from configuration").
//!
//! trace: PF-T17, KRN-04, KRN-08, DEC-PF-18, DEC-PF-20, DEC-PF-21, SAD-5.2, SAD-7.1

use std::time::Duration;

use crate::routes::RouteGroups;
use crate::settings::ConfigError;

/// Environment key of the request timeout in milliseconds (`DEC-PF-21`).
pub const REQUEST_TIMEOUT_KEY: &str = "UMS_REQUEST_TIMEOUT_MS";

/// Default request timeout: 45 s (`DEC-PF-21`), below the Nginx
/// `proxy_read_timeout` of 75 s (SAD v3.2 §22.2).
pub const DEFAULT_REQUEST_TIMEOUT_MS: u64 = 45_000;

/// Ceiling accepted for `UMS_REQUEST_TIMEOUT_MS`: the Nginx `proxy_read_timeout`
/// of 75 s (SAD v3.2 §22.2), above which the proxy would answer first.
pub const MAX_REQUEST_TIMEOUT_MS: u64 = 75_000;

/// The middleware configuration group: route groups and the request timeout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MiddlewareSettings {
    routes: RouteGroups,
    request_timeout: Duration,
}

impl Default for MiddlewareSettings {
    fn default() -> Self {
        Self {
            routes: RouteGroups::default(),
            request_timeout: Duration::from_millis(DEFAULT_REQUEST_TIMEOUT_MS),
        }
    }
}

impl MiddlewareSettings {
    /// Build the group from explicit values.
    #[must_use]
    pub fn new(routes: RouteGroups, request_timeout: Duration) -> Self {
        Self {
            routes,
            request_timeout,
        }
    }

    /// Read the group from environment values; an absent key keeps the decision
    /// default (`DEC-PF-18`, `DEC-PF-20`, `DEC-PF-21`).
    ///
    /// # Errors
    /// Returns [`ConfigError::InvalidValue`] naming the key when a value is
    /// present but invalid; the value itself is never echoed.
    pub fn from_env<F>(get: F) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let routes = RouteGroups::from_env(&get)?;
        let timeout_ms = match get(REQUEST_TIMEOUT_KEY) {
            None => DEFAULT_REQUEST_TIMEOUT_MS,
            Some(raw) => {
                let trimmed = raw.trim();
                let parsed = trimmed
                    .parse::<u64>()
                    .map_err(|_| ConfigError::InvalidValue {
                        key: REQUEST_TIMEOUT_KEY.to_string(),
                        reason: "must be a whole number of milliseconds".to_string(),
                    })?;
                if parsed == 0 || parsed > MAX_REQUEST_TIMEOUT_MS {
                    return Err(ConfigError::InvalidValue {
                        key: REQUEST_TIMEOUT_KEY.to_string(),
                        reason: format!(
                            "must be between 1 and {MAX_REQUEST_TIMEOUT_MS} ms (Nginx proxy_read_timeout 75 s)"
                        ),
                    });
                }
                parsed
            }
        };
        Ok(Self {
            routes,
            request_timeout: Duration::from_millis(timeout_ms),
        })
    }

    /// The exam and upload route groups.
    #[must_use]
    pub fn routes(&self) -> &RouteGroups {
        &self.routes
    }

    /// The request timeout of layer 9 (`DEC-PF-21`).
    #[must_use]
    pub fn request_timeout(&self) -> Duration {
        self.request_timeout
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use std::time::Duration;

    use super::{
        MiddlewareSettings, DEFAULT_REQUEST_TIMEOUT_MS, MAX_REQUEST_TIMEOUT_MS, REQUEST_TIMEOUT_KEY,
    };
    use crate::settings::ConfigError;

    // trace: PF-T17, DEC-PF-21, DEC-PF-18, SAD-7.1
    #[test]
    fn defaults_follow_the_owner_decisions() {
        let settings = MiddlewareSettings::default();
        assert_eq!(settings.request_timeout(), Duration::from_millis(45_000));
        assert_eq!(DEFAULT_REQUEST_TIMEOUT_MS, 45_000);
        assert_eq!(
            settings.routes().exam_prefixes(),
            ["/sync/v1", "/bff/v1/exam/"]
        );
        assert_eq!(
            settings.routes().upload_prefixes(),
            ["/api/v1/files/", "/bff/v1/files/"]
        );
        let from_env = MiddlewareSettings::from_env(|_| None).expect("defaults apply");
        assert_eq!(from_env, settings);
    }

    // trace: PF-T17, DEC-PF-21, CFG-05
    #[test]
    fn the_timeout_is_configurable_and_validated() {
        let configured = MiddlewareSettings::from_env(|key| {
            (key == REQUEST_TIMEOUT_KEY).then(|| " 12000 ".to_string())
        })
        .expect("a valid timeout");
        assert_eq!(configured.request_timeout(), Duration::from_secs(12));

        for bad in ["0", "-1", "fast", "76000"] {
            let err = MiddlewareSettings::from_env(|key| {
                (key == REQUEST_TIMEOUT_KEY).then(|| bad.to_string())
            })
            .expect_err("an invalid timeout is refused");
            assert!(
                matches!(err, ConfigError::InvalidValue { ref key, .. } if key == REQUEST_TIMEOUT_KEY),
                "{bad} produced {err:?}"
            );
            // `ConfigError::InvalidValue` carries a fixed reason, never the value.
            assert!(!err.to_string().contains("fast"), "{err}");
        }
        assert_eq!(MAX_REQUEST_TIMEOUT_MS, 75_000);
    }
}
