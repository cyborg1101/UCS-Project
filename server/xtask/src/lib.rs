//! `cargo xtask` — repository tools (SAD v3.2 §10.2).
//!
//! Every gate returns a structured `Verdict` so that callers (CI, tests, and the
//! ENF-01 proof runner) can distinguish "the tree is clean" from "the gate refused
//! for the expected reason". A gate never panics on a violation; it reports.
#![forbid(unsafe_code)]

pub mod check_arch;
pub mod check_doc;
pub mod check_pools;
pub mod check_sql;
pub mod check_trace;
pub mod gate;
pub mod gen;
pub mod migrate;
pub mod migrate_apply;
pub mod new_module;

pub use gate::{Gate, Verdict, Violation};
