//! `ums-reporting` — implementation crate of the reporting module (SAD v3.2 §10.2).
//!
//! Phase 0 scope: crate skeleton and dependency edges only (plan NI-01). It does
//! not depend on any other module's implementation crate (DR-A1) and is reachable
//! only from `ums-server` and `ums-system-tests` (DR-A2).
#![forbid(unsafe_code)]
// Phase 0 crates encode SAD §10.3/§10.5 dependency edges with no logic (plan
// RST-02/RST-03, NI-05); the edges are real and are enforced by `xtask
// check-arch`, so declared-but-unreferenced dependencies are intentional.
#![allow(unused_crate_dependencies)]

use ums_reporting_api::ReportingApi;

/// Composition placeholder for the reporting implementation.
#[derive(Debug, Default, Clone, Copy)]
pub struct ReportingModule;

impl ReportingApi for ReportingModule {}
