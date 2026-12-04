//! `ums-notifications-api` — public interface of the notifications module (SAD v3.2 §10.3).
//!
//! Phase 0 scope: the trait and DTO placeholders only. Interface crates never
//! depend on sqlx/axum/Tokio IO and never on another interface crate (DR-A4).
#![forbid(unsafe_code)]
// Phase 0 crates encode SAD §10.3/§10.5 dependency edges with no logic (plan
// RST-02/RST-03, NI-05); the edges are real and are enforced by `xtask
// check-arch`, so declared-but-unreferenced dependencies are intentional.
#![allow(unused_crate_dependencies)]

/// Public interface implemented by `ums-notifications` (no methods in Phase 0, NI-01).
pub trait NotificationsApi: Send + Sync + 'static {}

/// Marker DTO namespace for the notifications module's generated event payload types.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct NotificationsDtoNamespace;

/// Schema owned by this module per SAD §6.1.
pub const SCHEMA: &str = "notification";
