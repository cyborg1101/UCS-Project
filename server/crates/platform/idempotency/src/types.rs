//! Idempotency claim and response types (plan §5.9; SAD v3.2 §11.1).

use crate::IdemKey;

/// A stored response returned byte for byte on replay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredResponse {
    /// HTTP status stored by the first execution.
    pub status: u16,
    /// Response body bytes stored by the first execution.
    pub body: Vec<u8>,
}

/// Proof of a freshly claimed key that `complete` attaches the response to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimToken {
    pub(crate) key: IdemKey,
    pub(crate) request_hash: [u8; 32],
}

/// Outcome of claiming an idempotency key inside the caller's transaction.
#[derive(Debug, PartialEq, Eq)]
pub enum Claim {
    /// The key was free: run the work and call `complete` with the token.
    Fresh(ClaimToken),
    /// Same key and same request hash: replay the stored response.
    Replay(StoredResponse),
    /// Same key with a different request hash (classified conflict).
    Conflict,
}
