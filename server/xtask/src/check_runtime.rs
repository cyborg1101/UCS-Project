//! `cargo xtask check-runtime` — DR-A6 and DR-A7 source rules (SAD v3.2 §10.5,
//! RST-11 / DEC-12 working value).
//!
//! * **DR-A6** — no raw `PgPool` in module crates, and module transactions go
//!   through the platform tenant transaction helper only. The gate rejects
//!   `PgPool` and direct `.begin(` / `.transaction(` calls in
//!   `server/crates/modules/**`.
//! * **DR-A7** — no `tokio::spawn` inside a transaction. The gate scans function
//!   bodies in `server/crates/**` and `server/bin/**`: a function that contains
//!   both a transaction call (`tenant_tx(`, `.begin(`, `.transaction(`) and
//!   `tokio::spawn` is a violation.
//!
//! The scan is a deliberate static approximation (DEC-12 working value): it
//! strips `//` line comments, splits source at `fn ` boundaries, and reports
//! `function`-level co-occurrence. Exit code 53.

use std::path::{Path, PathBuf};

use walkdir::WalkDir;

use crate::gate::{Gate, Verdict, Violation};

/// The gate.
#[derive(Debug, Default, Clone, Copy)]
pub struct CheckRuntime;

impl Gate for CheckRuntime {
    fn name(&self) -> &'static str {
        "check-runtime"
    }

    fn exit_code(&self) -> u8 {
        53
    }

    fn run(&self, root: &Path) -> Verdict {
        let mut violations = Vec::new();
        let modules = root.join("server/crates/modules");
        let crates = root.join("server/crates");
        let bin = root.join("server/bin");
        let mut files = Vec::new();
        collect_rust_files(&modules, &mut files);
        let mut all = Vec::new();
        collect_rust_files(&crates, &mut all);
        collect_rust_files(&bin, &mut all);
        all.sort();
        all.dedup();
        for file in &all {
            let relative = file
                .strip_prefix(root)
                .unwrap_or(file)
                .display()
                .to_string();
            let text = match std::fs::read_to_string(file) {
                Ok(text) => strip_line_comments(&text),
                Err(err) => {
                    violations.push(Violation::new(
                        "RUNTIME-READ",
                        format!("cannot read {relative}: {err}"),
                    ));
                    continue;
                }
            };
            let in_modules = files.contains(file);
            if in_modules {
                inspect_engine_usage(&relative, &text, &mut violations);
            }
            inspect_spawn_in_transaction(&relative, &text, &mut violations);
        }
        Verdict::with(self.name(), violations)
    }
}

fn collect_rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    if !dir.exists() {
        return;
    }
    for entry in WalkDir::new(dir).follow_links(false).into_iter().flatten() {
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path.to_path_buf());
        }
    }
}

fn strip_line_comments(text: &str) -> String {
    text.lines()
        .map(|line| match line.find("//") {
            Some(idx) => &line[..idx],
            None => line,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn inspect_engine_usage(relative: &str, text: &str, out: &mut Vec<Violation>) {
    for (needle, what) in [
        ("PgPool", "raw PgPool"),
        (".begin(", "direct transaction begin"),
        (".transaction(", "direct transaction"),
    ] {
        if text.contains(needle) {
            out.push(Violation::new(
                "DR-A6",
                format!("{relative}: module crate uses {what} (`{needle}`); use the platform tenant transaction boundary"),
            ));
        }
    }
}

fn inspect_spawn_in_transaction(relative: &str, text: &str, out: &mut Vec<Violation>) {
    let markers = ["tenant_tx(", ".begin(", ".transaction("];
    let mut starts: Vec<usize> = Vec::new();
    let mut search = 0usize;
    while let Some(found) = text[search..].find("fn ") {
        let idx = search + found;
        starts.push(idx);
        search = idx + 3;
    }
    for (i, start) in starts.iter().enumerate() {
        let end = starts.get(i + 1).copied().unwrap_or(text.len());
        let segment = &text[*start..end];
        if segment.contains("tokio::spawn") && markers.iter().any(|m| segment.contains(*m)) {
            out.push(Violation::new(
                "DR-A7",
                format!("{relative}: tokio::spawn inside a transaction-scoped function"),
            ));
        }
    }
}
