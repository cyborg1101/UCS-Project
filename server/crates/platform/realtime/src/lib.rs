//! `ums-realtime` — WS gateway, tickets, and Pub/Sub (no database).
//!
//! PF-T18 scope (plan §5.13, §5.16; SAD v3.2 §15.3, ADR-33): ES256 tickets
//! (`exp` 30 s), single-use `SET NX`, the axum WS gateway, close codes `4001`
//! / `4003`, the 25 s ping, the injected clock and the `identity.tokens_revoked`
//! subscription. The crate has no database dependency.
#![forbid(unsafe_code)]
// Platform crate dependency edges are enforced by `xtask check-arch`; some
// declared dependencies are intentionally kept for the SAD §10.3 graph.
#![allow(unused_crate_dependencies)]

mod error;
mod gateway;
mod ticket;

pub use error::RealtimeError;
pub use gateway::{
    Gateway, GatewayConfig, RealtimeClock, RevocationWatch, SessionRevocations, SystemClock,
};
pub use ticket::{
    authorize_channels, remaining_ticket_ttl, TicketClaims, TicketKey, TicketRequest, TicketSigner,
    TicketUseStore, TicketVerifier, ValkeyTicketUseStore, CLOSE_CODE_LIFETIME,
    CLOSE_CODE_UNAUTHORIZED, MAX_CHANNELS, MAX_CONNECTION_SECS, PING_INTERVAL_SECS,
    TICKET_TTL_SECS,
};

/// Structural marker for a capability owned by `ums-realtime`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RealtimeCapability;

/// Capability marker used by `xtask check-arch` to prove the crate is a real unit.
pub const CAPABILITY: &str = "realtime";
