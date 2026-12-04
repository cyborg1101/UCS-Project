//! `ums-academic-api` — public interface of the academic module (SAD v3.2 §10.3).
//!
//! Phase 0 scope: the trait and DTO placeholders only. Interface crates never
//! depend on sqlx/axum/Tokio IO and never on another interface crate (DR-A4).
#![forbid(unsafe_code)]
// Phase 0 crates encode SAD §10.3/§10.5 dependency edges with no logic (plan
// RST-02/RST-03, NI-05); the edges are real and are enforced by `xtask
// check-arch`, so declared-but-unreferenced dependencies are intentional.
#![allow(unused_crate_dependencies)]

/// Public interface implemented by `ums-academic` (no methods in Phase 0, NI-01).
pub trait AcademicApi: Send + Sync + 'static {}

/// Marker DTO namespace for the academic module's generated event payload types.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct AcademicDtoNamespace;

/// Schema owned by this module per SAD §6.1.
pub const SCHEMA: &str = "academic";
