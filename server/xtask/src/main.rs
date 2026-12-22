//! `cargo xtask <command>` — the repository tool entry point (SAD v3.2 §10.2).
//!
//! Usage:
//! ```text
//! cargo xtask check-arch     [--root PATH] [--print-root]
//! cargo xtask check-pools    [--root PATH]
//! cargo xtask check-sql      [--root PATH]
//! cargo xtask check-doc      [--root PATH]
//! cargo xtask check-legacy   [--root PATH]
//! cargo xtask check-runtime  [--root PATH]
//! cargo xtask check-secrets  [--root PATH]
//! cargo xtask check-trace    [--root PATH]
//! cargo xtask check-contracts [--root PATH]
//! cargo xtask gen            [--root PATH] [--write]
//! cargo xtask vectors        [--root PATH] [--json]
//! cargo xtask migrate        [--root PATH] [--dry-run] [--status]
//! cargo xtask new-module     <name> --stamp <yyyymmddHHMM> [--root PATH]
//! cargo xtask all            [--root PATH]
//! ```
//!
//! Exit codes: 0 clean, otherwise the gate's own code (41..47 for the gates, 50
//! for a vector failure, 51 for a contract violation) or 64 for usage.

use std::path::PathBuf;
use std::process::ExitCode;

use xtask::gate::{resolve_root, Gate};

const EXIT_USAGE: u8 = 64;

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.is_empty() {
        eprintln!("usage: cargo xtask <check-arch|check-pools|check-sql|check-doc|check-legacy|check-runtime|check-secrets|check-trace|check-contracts|gen|vectors|migrate|new-module|all> [args]");
        return ExitCode::from(EXIT_USAGE);
    }

    let command = argv[0].as_str();
    let rest = &argv[1..];

    let mut explicit_root: Option<PathBuf> = None;
    let mut print_root = false;
    let mut dry_run = false;
    let mut status = false;
    let mut apply_now = false;
    let mut write_now = false;
    let mut as_json = false;
    let mut stamp = String::new();
    let mut positional: Vec<&str> = Vec::new();

    let mut i = 0;
    while i < rest.len() {
        let arg = rest[i].as_str();
        match arg {
            "--root" => {
                let Some(value) = rest.get(i + 1) else {
                    eprintln!("--root needs a path");
                    return ExitCode::from(EXIT_USAGE);
                };
                explicit_root = Some(PathBuf::from(value));
                i += 2;
            }
            "--print-root" => {
                print_root = true;
                i += 1;
            }
            "--dry-run" => {
                dry_run = true;
                i += 1;
            }
            "--status" => {
                status = true;
                i += 1;
            }
            "--apply" => {
                apply_now = true;
                i += 1;
            }
            "--write" => {
                write_now = true;
                i += 1;
            }
            "--json" => {
                as_json = true;
                i += 1;
            }
            "--stamp" => {
                let Some(value) = rest.get(i + 1) else {
                    eprintln!("--stamp needs a yyyymmddHHMM value");
                    return ExitCode::from(EXIT_USAGE);
                };
                stamp = value.clone();
                i += 2;
            }
            other => {
                positional.push(other);
                i += 1;
            }
        }
    }

    let root = resolve_root(explicit_root.as_deref());
    if print_root {
        println!("xtask: root = {}", root.display());
    }

    match command {
        "check-arch" => run_gate(&xtask::check_arch::CheckArch, &root),
        "check-pools" => run_gate(&xtask::check_pools::CheckPools, &root),
        "check-sql" => run_gate(&xtask::check_sql::CheckSql, &root),
        "check-doc" => run_gate(&xtask::check_doc::CheckDoc, &root),
        "check-legacy" => run_gate(&xtask::check_legacy::CheckLegacy, &root),
        "check-runtime" => run_gate(&xtask::check_runtime::CheckRuntime, &root),
        "check-secrets" => run_gate(&xtask::check_secrets::CheckSecrets, &root),
        "check-trace" => run_gate(&xtask::check_trace::CheckTrace, &root),
        "check-contracts" => run_check_contracts(&root),
        "gen" => run_gen(&root, write_now),
        "vectors" => run_vectors(&root, as_json),
        "migrate" => run_migrate(&root, dry_run, status, apply_now),
        "new-module" => run_new_module(&root, positional.first().copied(), &stamp),
        "all" => run_all(&root),
        other => {
            eprintln!("xtask: unknown command '{other}'");
            ExitCode::from(EXIT_USAGE)
        }
    }
}

fn run_gate<G: Gate>(gate: &G, root: &std::path::Path) -> ExitCode {
    let verdict = gate.run(root);
    print!("{}", verdict.render(root));
    if verdict.is_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(gate.exit_code())
    }
}

/// Exit code for "the contracts tree violates the sources".
const EXIT_CONTRACT_VIOLATION: u8 = 51;
/// Exit code for "a vector did not match".
const EXIT_VECTOR_FAILURE: u8 = 50;

/// `cargo xtask check-contracts` — EC-18: every example validates against the
/// schema that owns it, and no contract lives in two places.
fn run_check_contracts(root: &std::path::Path) -> ExitCode {
    let violations = xtask::contracts::validate(root);
    let verdict = xtask::Verdict::with("check-contracts", violations);
    print!("{}", verdict.render(root));
    if verdict.is_pass() {
        println!(
            "check-contracts: PASS ({} envelope field(s), {} module producer(s) checked)",
            xtask::contracts::ENVELOPE_FIELDS.len(),
            xtask::contracts::MODULE_SCHEMAS.len()
        );
        ExitCode::SUCCESS
    } else {
        ExitCode::from(EXIT_CONTRACT_VIOLATION)
    }
}

/// `cargo xtask gen` — CON-04. Generate in memory, then either write (`--write`)
/// or compare with the tree. A hand-edited snapshot is a violation.
fn run_gen(root: &std::path::Path, write: bool) -> ExitCode {
    let generated = match xtask::contracts::generate(root) {
        Ok(files) => files,
        Err(v) => {
            let verdict = xtask::Verdict::with("gen", vec![v]);
            print!("{}", verdict.render(root));
            return ExitCode::from(EXIT_CONTRACT_VIOLATION);
        }
    };

    if write {
        return match xtask::contracts::write(root, &generated) {
            Ok(paths) => {
                println!("gen: wrote {} generated file(s)", paths.len());
                for path in &paths {
                    println!("  {path}");
                }
                ExitCode::SUCCESS
            }
            Err(v) => {
                let verdict = xtask::Verdict::with("gen", vec![v]);
                print!("{}", verdict.render(root));
                ExitCode::from(EXIT_CONTRACT_VIOLATION)
            }
        };
    }

    let mut violations = xtask::contracts::compare(root, &generated);

    // The pre-M5 `gen` gate validated the OpenAPI shell of every snapshot. Keep
    // that check: a snapshot can only be valid if it is also well-formed.
    for file in &generated {
        if !file.path.starts_with("contracts/openapi/") {
            continue;
        }
        if let Err(v) = xtask::gen::describe(&file.content) {
            violations.push(v);
        }
    }

    let verdict = xtask::Verdict::with("gen", violations);
    print!("{}", verdict.render(root));
    if verdict.is_pass() {
        println!(
            "gen: PASS ({} generated artefact(s) match the contracts)",
            generated.len()
        );
        ExitCode::SUCCESS
    } else {
        ExitCode::from(xtask::gen::GenCheck.exit_code())
    }
}

/// `cargo xtask vectors` — EC-19: the vectors run in Rust with an exact match,
/// and the declared families are reported as not implemented.
fn run_vectors(root: &std::path::Path, as_json: bool) -> ExitCode {
    match xtask::vectors::run(root) {
        Ok(report) => {
            if as_json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&xtask::vectors::report_json(&report))
                        .unwrap_or_else(|_| "{}".to_string())
                );
            } else {
                print!("{}", xtask::vectors::render(&report));
            }
            if report.all_implemented_passed() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(EXIT_VECTOR_FAILURE)
            }
        }
        Err(violations) => {
            let verdict = xtask::Verdict::with("vectors", violations);
            print!("{}", verdict.render(root));
            ExitCode::from(EXIT_VECTOR_FAILURE)
        }
    }
}

fn run_all(root: &std::path::Path) -> ExitCode {
    let gates: Vec<(&'static str, u8, xtask::Verdict)> = vec![
        (
            "check-arch",
            {
                use xtask::Gate as _;
                xtask::check_arch::CheckArch.exit_code()
            },
            xtask::check_arch::CheckArch.run(root),
        ),
        (
            "check-pools",
            {
                use xtask::Gate as _;
                xtask::check_pools::CheckPools.exit_code()
            },
            xtask::check_pools::CheckPools.run(root),
        ),
        (
            "check-sql",
            {
                use xtask::Gate as _;
                xtask::check_sql::CheckSql.exit_code()
            },
            xtask::check_sql::CheckSql.run(root),
        ),
        (
            "check-doc",
            {
                use xtask::Gate as _;
                xtask::check_doc::CheckDoc.exit_code()
            },
            xtask::check_doc::CheckDoc.run(root),
        ),
        (
            "check-legacy",
            {
                use xtask::Gate as _;
                xtask::check_legacy::CheckLegacy.exit_code()
            },
            xtask::check_legacy::CheckLegacy.run(root),
        ),
        (
            "check-runtime",
            {
                use xtask::Gate as _;
                xtask::check_runtime::CheckRuntime.exit_code()
            },
            xtask::check_runtime::CheckRuntime.run(root),
        ),
        (
            "check-secrets",
            {
                use xtask::Gate as _;
                xtask::check_secrets::CheckSecrets.exit_code()
            },
            xtask::check_secrets::CheckSecrets.run(root),
        ),
        (
            "check-trace",
            {
                use xtask::Gate as _;
                xtask::check_trace::CheckTrace.exit_code()
            },
            xtask::check_trace::CheckTrace.run(root),
        ),
        (
            "gen",
            {
                use xtask::Gate as _;
                xtask::gen::GenCheck.exit_code()
            },
            xtask::gen::GenCheck.run(root),
        ),
    ];

    let mut worst = 0u8;
    for (name, code, verdict) in &gates {
        print!("{}", verdict.render(root));
        if !verdict.is_pass() && worst == 0 {
            worst = *code;
        }
        let _ = name;
    }
    if worst == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(worst)
    }
}

fn run_migrate(root: &std::path::Path, dry_run: bool, status: bool, apply_now: bool) -> ExitCode {
    let dir = root.join("db/migrations");
    let migrations = match xtask::migrate::discover(&dir, root) {
        Ok(list) => list,
        Err(violations) => {
            let verdict = xtask::Verdict::with("migrate", violations);
            print!("{}", verdict.render(root));
            return ExitCode::from(xtask::migrate::MigrateCheck.exit_code());
        }
    };

    let applied = match read_applied(root) {
        Ok(rows) => rows,
        Err(message) => {
            eprintln!("migrate: {message}");
            return ExitCode::from(xtask::migrate::MigrateCheck.exit_code());
        }
    };

    let violations = xtask::migrate::validate(&migrations, &applied);
    if !violations.is_empty() {
        let verdict = xtask::Verdict::with("migrate", violations);
        print!("{}", verdict.render(root));
        return ExitCode::from(xtask::migrate::MigrateCheck.exit_code());
    }

    let ordered = xtask::migrate::ordered(&migrations);
    println!(
        "migrate: {} migration(s) ordered by stamp; lock_timeout = {}",
        ordered.len(),
        xtask::migrate::lock_timeout()
    );
    for m in &ordered {
        let state = if applied.iter().any(|row| row.key == m.key) {
            "applied"
        } else {
            "pending"
        };
        println!(
            "  {:<12} {:<9} [{state}] {}",
            m.stamp,
            phase(m.phase),
            m.key
        );
    }

    if apply_now {
        let Ok(url) = std::env::var("DATABASE_URL") else {
            eprintln!("migrate: --apply needs DATABASE_URL");
            return ExitCode::from(EXIT_USAGE);
        };
        return match xtask::migrate_apply::apply(root, &url) {
            Ok(report) => {
                println!(
                    "migrate: applied {} migration(s), skipped {} already-applied",
                    report.applied.len(),
                    report.skipped.len()
                );
                for key in &report.applied {
                    println!("  applied {key}");
                }
                ExitCode::SUCCESS
            }
            Err(violations) => {
                let verdict = xtask::Verdict::with("migrate", violations);
                print!("{}", verdict.render(root));
                ExitCode::from(xtask::migrate::MigrateCheck.exit_code())
            }
        };
    }

    if !status && !dry_run {
        println!("migrate: validation clean; pass --apply with DATABASE_URL to execute");
    }
    ExitCode::SUCCESS
}

fn phase(p: xtask::migrate::Phase) -> &'static str {
    match p {
        xtask::migrate::Phase::Expand => "expand",
        xtask::migrate::Phase::Contract => "contract",
    }
}

/// Applied rows come from `MIGRATE_APPLIED_JSON` (a path to a JSON array of
/// `{"key","checksum"}`) so the refusal rules can be proven without a live server.
fn read_applied(root: &std::path::Path) -> Result<Vec<xtask::migrate::Applied>, String> {
    let Ok(path) = std::env::var("MIGRATE_APPLIED_JSON") else {
        return Ok(Vec::new());
    };
    let resolved = if std::path::Path::new(&path).is_absolute() {
        PathBuf::from(&path)
    } else {
        root.join(&path)
    };
    let text = std::fs::read_to_string(&resolved)
        .map_err(|err| format!("cannot read applied rows {}: {err}", resolved.display()))?;
    let rows: Vec<xtask::migrate::Applied> = serde_json::from_str(&text)
        .map_err(|err| format!("applied rows are not a JSON array of {{key,checksum}}: {err}"))?;
    Ok(rows)
}

fn run_new_module(root: &std::path::Path, module: Option<&str>, stamp: &str) -> ExitCode {
    let Some(module) = module else {
        eprintln!("usage: cargo xtask new-module <name> --stamp <yyyymmddHHMM>");
        return ExitCode::from(EXIT_USAGE);
    };
    match xtask::new_module::new_module(root, module, stamp) {
        xtask::new_module::Generation::Written(files) => {
            println!("new-module: '{module}' accepted (one of the sixteen)");
            for f in files {
                println!("  {f}");
            }
            ExitCode::SUCCESS
        }
        xtask::new_module::Generation::Refused(reasons) => {
            for reason in &reasons {
                eprintln!("new-module REFUSED: {reason}");
            }
            ExitCode::from(48)
        }
    }
}
