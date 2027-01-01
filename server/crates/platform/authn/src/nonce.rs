//! DPoP Nonce derivation and verification (plan §5.12; SAD §15.1, `Y-10`;
//! `ATH-03`, `ATH-06`, `ATH-12.5`, `DEC-PF-06`).
//!
//! One HKDF-derived key per UTC day, one HMAC-SHA256 value per window.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use ums_config::Secret;
use ums_crypto::{hkdf_sha256, hmac_sha256};
use zeroize::ZeroizeOnDrop;

use crate::clock::AuthnClock;
use crate::error::{AuthnError, KeyError};
use crate::keys::b64;

/// The Nonce window length (SAD §15.1: 5 minutes).
pub const NONCE_WINDOW: Duration = Duration::from_secs(300);

const NONCE_HKDF_SALT: &[u8] = b"ucs-dpop-nonce-v1";
const SECONDS_PER_DAY: i64 = 24 * 60 * 60;

/// Classification of a presented DPoP Nonce (`DEC-PF-06`: only the current
/// window is accepted).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NonceVerdict {
    /// The Nonce equals the current window's Nonce.
    Valid,
    /// The Nonce equals the previous window's Nonce (not accepted per `DEC-PF-06`).
    PreviousWindow,
    /// The Nonce is malformed or belongs to an older window.
    Invalid,
}

/// Issues and verifies DPoP Nonces derived with HKDF from a startup secret
/// (`Y-10`): one derived key per UTC day, one HMAC per 5-minute window.
pub struct NonceIssuer {
    root: Secret<Vec<u8>>,
    window: Duration,
    clock: Arc<dyn AuthnClock>,
}

impl fmt::Debug for NonceIssuer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NonceIssuer")
            .field("window", &self.window)
            .finish_non_exhaustive()
    }
}

// The only secret material is the `Secret<Vec<u8>>` root, which zeroizes on drop.
impl ZeroizeOnDrop for NonceIssuer {}

impl NonceIssuer {
    /// Build a Nonce issuer over the startup `root` secret.
    #[must_use]
    pub fn new(root: Secret<Vec<u8>>, clock: Arc<dyn AuthnClock>) -> Self {
        Self {
            root,
            window: NONCE_WINDOW,
            clock,
        }
    }

    /// Override the window length (tests only; production uses [`NONCE_WINDOW`]).
    #[must_use]
    pub fn with_window(
        root: Secret<Vec<u8>>,
        window: Duration,
        clock: Arc<dyn AuthnClock>,
    ) -> Self {
        Self {
            root,
            window,
            clock,
        }
    }

    /// The current window length.
    #[must_use]
    pub fn window(&self) -> Duration {
        self.window
    }

    fn window_secs(&self) -> i64 {
        i64::try_from(self.window.as_secs())
            .unwrap_or(SECONDS_PER_DAY)
            .max(1)
    }

    /// Derive the Nonce for one window. A derivation failure fails closed: no
    /// Nonce is issued and no presented Nonce is accepted (never a fallback key).
    fn nonce_for_window(&self, window_index: i64, window_secs: i64) -> Result<String, AuthnError> {
        let window_start = window_index.saturating_mul(window_secs);
        let day = window_start.div_euclid(SECONDS_PER_DAY);
        let info = format!("ucs-dpop-nonce-v1:day:{day}");
        let daily = hkdf_sha256(&self.root, NONCE_HKDF_SALT, info.as_bytes()).map_err(|_| {
            AuthnError::Key(KeyError::InvalidKey(
                "nonce key derivation failed".to_string(),
            ))
        })?;
        // `hmac_sha256` takes `&Secret<Vec<u8>>`; copy the 32-byte daily key
        // into a zeroizing buffer for the call.
        let daily_bytes = Secret::new(daily.expose().to_vec());
        let mac = hmac_sha256(&daily_bytes, format!("window:{window_index}").as_bytes());
        Ok(b64(&mac))
    }

    /// The Nonce for the current window.
    pub fn current_nonce(&self) -> Result<String, AuthnError> {
        let window_secs = self.window_secs();
        let window_index = self.clock.now().timestamp().div_euclid(window_secs);
        self.nonce_for_window(window_index, window_secs)
    }

    /// Classify `nonce` against the current and previous window.
    pub fn verify(&self, nonce: &str) -> Result<NonceVerdict, AuthnError> {
        if nonce.is_empty() {
            return Ok(NonceVerdict::Invalid);
        }
        let window_secs = self.window_secs();
        let window_index = self.clock.now().timestamp().div_euclid(window_secs);
        if nonce == self.nonce_for_window(window_index, window_secs)? {
            return Ok(NonceVerdict::Valid);
        }
        if nonce == self.nonce_for_window(window_index - 1, window_secs)? {
            return Ok(NonceVerdict::PreviousWindow);
        }
        Ok(NonceVerdict::Invalid)
    }

    /// Whether `nonce` is the current window's Nonce.
    pub fn is_valid(&self, nonce: &str) -> Result<bool, AuthnError> {
        Ok(self.verify(nonce)? == NonceVerdict::Valid)
    }
}
