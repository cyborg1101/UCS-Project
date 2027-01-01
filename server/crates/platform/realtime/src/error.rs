//! Error classification for `ums-realtime` (plan §5.13; SAD v3.2 §15.3, §11.1).

use std::fmt;

use http::StatusCode;
use ums_cache::CacheError;

/// Failure of a realtime ticket, channel request or gateway operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RealtimeError {
    /// The ticket is malformed, has an unsupported algorithm or header, an
    /// unknown key id, or failed signature verification.
    InvalidTicket(&'static str),
    /// The ticket `exp` has passed (30 s lifetime; SAD §15.3).
    ExpiredTicket,
    /// The ticket `jti` was already consumed (`SET NX`; single use).
    DuplicateTicket,
    /// The ticket is valid but bound to another tenant or exam than the
    /// connection scope.
    WrongScope(&'static str),
    /// A requested channel is not authorized by the ticket.
    UnauthorizedChannel(String),
    /// The single-use store (Valkey) is unreachable; new connections are
    /// rejected without panicking (`RT-07`).
    StoreUnavailable(String),
    /// Signing/verification key material is invalid.
    InvalidKey(String),
    /// Red-phase stub.
    NotImplemented(&'static str),
}

impl RealtimeError {
    /// HTTP status used when the failure rejects the WS upgrade.
    #[must_use]
    pub fn status(&self) -> StatusCode {
        match self {
            Self::InvalidTicket(_) | Self::ExpiredTicket | Self::DuplicateTicket => {
                StatusCode::UNAUTHORIZED
            }
            Self::WrongScope(_) | Self::UnauthorizedChannel(_) => StatusCode::FORBIDDEN,
            Self::StoreUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::InvalidKey(_) | Self::NotImplemented(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// Stable machine-readable code for logs and metrics.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidTicket(_) => "realtime_invalid_ticket",
            Self::ExpiredTicket => "realtime_ticket_expired",
            Self::DuplicateTicket => "realtime_ticket_duplicate",
            Self::WrongScope(_) => "realtime_ticket_wrong_scope",
            Self::UnauthorizedChannel(_) => "realtime_channel_unauthorized",
            Self::StoreUnavailable(_) => "realtime_store_unavailable",
            Self::InvalidKey(_) => "realtime_invalid_key",
            Self::NotImplemented(_) => "realtime_not_implemented",
        }
    }
}

impl fmt::Display for RealtimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTicket(reason) => write!(f, "invalid ticket: {reason}"),
            Self::ExpiredTicket => f.write_str("ticket expired"),
            Self::DuplicateTicket => f.write_str("ticket already used"),
            Self::WrongScope(reason) => write!(f, "ticket scope mismatch: {reason}"),
            Self::UnauthorizedChannel(channel) => {
                write!(f, "unauthorized channel: {channel}")
            }
            Self::StoreUnavailable(detail) => write!(f, "ticket store unavailable: {detail}"),
            Self::InvalidKey(detail) => write!(f, "invalid ticket key: {detail}"),
            Self::NotImplemented(what) => write!(f, "{what} is not implemented yet"),
        }
    }
}

impl std::error::Error for RealtimeError {}

impl From<CacheError> for RealtimeError {
    fn from(error: CacheError) -> Self {
        match error {
            CacheError::Unavailable(detail) | CacheError::Backend(detail) => {
                Self::StoreUnavailable(detail)
            }
            CacheError::InvalidKey(_) => Self::InvalidTicket("invalid ticket key"),
            CacheError::InvalidTtl => Self::InvalidTicket("invalid ticket ttl"),
        }
    }
}
