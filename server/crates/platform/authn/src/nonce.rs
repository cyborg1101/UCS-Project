//! DPoP Nonce derivation and verification (plan §5.12; SAD §15.1, `Y-10`;
//! `ATH-03`, `ATH-06`, `ATH-12.5`, `DEC-PF-06`).
//!
//! RED phase: public contracts and compiling stubs only
//! (`// TODO(PF-T14 green)`).

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use ums_config::Secret;
use zeroize::ZeroizeOnDrop;

use crate::clock::AuthnClock;

/// The Nonce window length (SAD §15.1: 5 minutes).
pub const NONCE_WINDOW: Duration = Duration::from_secs(300);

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

    /// The Nonce for the current window.
    #[must_use]
    pub fn current_nonce(&self) -> String {
        let _ = (&self.root, &self.clock);
        String::new()
    }

    /// Classify `nonce` against the current and previous window.
    #[must_use]
    pub fn verify(&self, nonce: &str) -> NonceVerdict {
        let _ = nonce;
        NonceVerdict::Invalid
    }

    /// Whether `nonce` is the current window's Nonce.
    #[must_use]
    pub fn is_valid(&self, nonce: &str) -> bool {
        self.verify(nonce) == NonceVerdict::Valid
    }
}
