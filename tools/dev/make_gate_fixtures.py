#!/usr/bin/env python3
"""Generate the planted-violation fixtures for every Phase 0 gate (ENF-01).

Each fixture is a minimal tree that a gate MUST refuse, for exactly one reason.
`tools/dev/prove_gates.py` asserts the rule id and the exit code, so a gate that
silently passes a violation fails the proof run (plan §8.2).
"""
import json
import pathlib
import shutil

ROOT = pathlib.Path(__file__).resolve().parents[2] / "tests/fixtures/gates"


def w(path: pathlib.Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


def cargo(ws_name: str, members: list, extra: str = "") -> str:
    body = "\n".join(f'    "{m}",' for m in members)
    return (
        "[workspace]\n"
        'resolver = "2"\n'
        f"members = [\n{body}\n]\n"
        + extra
    )


def pkg(name: str, deps: list, kind: str = "normal", edition: str = "2021") -> str:
    head = (
        "[package]\n"
        f'name = "{name}"\n'
        'version = "0.0.0"\n'
        f'edition = "{edition}"\n'
    )
    if kind == "dev":
        body = "\n[dev-dependencies]\n" + "".join(f'{d} = {{ path = "{p}" }}\n' for d, p in deps)
    elif kind == "registry":
        body = "\n[dependencies]\n" + "".join(f'{d} = "{v}"\n' for d, v in deps)
    else:
        body = "\n[dependencies]\n" + "".join(f'{d} = {{ path = "{p}" }}\n' for d, p in deps)
    return head + body


def arch_fixtures() -> None:
    base = ROOT / "arch"

    # DR-A1: implementation crate depends on another implementation crate.
    d = base / "dr-a1"
    w(d / "server/Cargo.toml", cargo("ws", ["crates/modules/exam", "crates/modules/attendance"]))
    w(d / "server/crates/modules/exam/Cargo.toml", pkg("ums-exam", [("ums-attendance", "../attendance")]))
    w(d / "server/crates/modules/exam/src/lib.rs", "")
    w(d / "server/crates/modules/attendance/Cargo.toml", pkg("ums-attendance", []))
    w(d / "server/crates/modules/attendance/src/lib.rs", "")

    # DR-A2: a crate that is neither ums-server nor ums-system-tests depends on an impl.
    d = base / "dr-a2"
    w(d / "server/Cargo.toml", cargo("ws", ["crates/modules/exam-api", "crates/modules/exam"]))
    w(d / "server/crates/modules/exam-api/Cargo.toml", pkg("ums-exam-api", [("ums-exam", "../exam")]))
    w(d / "server/crates/modules/exam-api/src/lib.rs", "")
    w(d / "server/crates/modules/exam/Cargo.toml", pkg("ums-exam", []))
    w(d / "server/crates/modules/exam/src/lib.rs", "")

    # DR-A3: platform crate depends on a module crate.
    d = base / "dr-a3"
    w(d / "server/Cargo.toml", cargo("ws", ["crates/platform/db", "crates/modules/exam"]))
    w(d / "server/crates/platform/db/Cargo.toml", pkg("ums-db", [("ums-exam", "../../modules/exam")]))
    w(d / "server/crates/platform/db/src/lib.rs", "")
    w(d / "server/crates/modules/exam/Cargo.toml", pkg("ums-exam", []))
    w(d / "server/crates/modules/exam/src/lib.rs", "")

    # DR-A4: interface crate depends on a registry crate it may not (sqlx).
    d = base / "dr-a4-sqlx"
    w(d / "server/Cargo.toml", cargo("ws", ["crates/modules/exam-api"]))
    w(d / "server/crates/modules/exam-api/Cargo.toml", pkg("ums-exam-api", [("sqlx", "0.8")], kind="registry"))
    w(d / "server/crates/modules/exam-api/src/lib.rs", "")

    # DR-A4: interface crate depends on another interface crate with no allowlist entry.
    d = base / "dr-a4-interface"
    w(d / "server/Cargo.toml", cargo("ws", ["crates/modules/exam-api", "crates/modules/qbank-api"]))
    w(d / "server/crates/modules/exam-api/Cargo.toml", pkg("ums-exam-api", [("ums-qbank-api", "../qbank-api")]))
    w(d / "server/crates/modules/exam-api/src/lib.rs", "")
    w(d / "server/crates/modules/qbank-api/Cargo.toml", pkg("ums-qbank-api", []))
    w(d / "server/crates/modules/qbank-api/src/lib.rs", "")

    # DR-A5: reverse dependency between interface crates via dev-dependencies
    # (a hard cycle would be rejected by cargo itself; a dev-dep cycle is legal).
    d = base / "dr-a5"
    w(d / "server/Cargo.toml", cargo("ws", ["crates/modules/exam-api", "crates/modules/qbank-api"]))
    w(d / "server/crates/modules/exam-api/Cargo.toml",
      pkg("ums-exam-api", [], edition="2021")
      + "\n[dev-dependencies]\nums-qbank-api = { path = \"../qbank-api\" }\n")
    w(d / "server/crates/modules/exam-api/src/lib.rs", "")
    w(d / "server/crates/modules/qbank-api/Cargo.toml",
      pkg("ums-qbank-api", [], edition="2021")
      + "\n[dev-dependencies]\nums-exam-api = { path = \"../exam-api\" }\n")
    w(d / "server/crates/modules/qbank-api/src/lib.rs", "")

    # clean control: the same shape with no violation must PASS.
    d = base / "clean"
    w(d / "server/Cargo.toml", cargo("ws", ["crates/platform/problem", "crates/modules/exam-api", "crates/modules/exam", "bin/ums-server"]))
    w(d / "server/crates/platform/problem/Cargo.toml", pkg("ums-problem", []))
    w(d / "server/crates/platform/problem/src/lib.rs", "")
    w(d / "server/crates/modules/exam-api/Cargo.toml", pkg("ums-exam-api", [("ums-problem", "../../platform/problem")]))
    w(d / "server/crates/modules/exam-api/src/lib.rs", "")
    w(d / "server/crates/modules/exam/Cargo.toml", pkg("ums-exam", [("ums-exam-api", "../exam-api")]))
    w(d / "server/crates/modules/exam/src/lib.rs", "")
    w(d / "server/bin/ums-server/Cargo.toml", pkg("ums-server", [("ums-exam", "../../crates/modules/exam")]))
    w(d / "server/bin/ums-server/src/lib.rs", "")


def pools_fixtures() -> None:
    base = ROOT / "pools"
    limits = (ROOT.parents[2] / "server/xtask/limits-13.4.toml").read_text()

    # POOLS-SUM-CLIENTS: the role files add up past the documented 101.
    d = base / "clients-drift"
    w(d / "server/bin/ums-server/pools/api.toml", """[role]
name = "api"
instances = 3
[modules]
exam = 6
""")
    w(d / "server/bin/ums-server/pools/jobs.toml", """[role]
name = "jobs"
instances = 2
[modules]
exam = 4
""")

    # POOLS-CEILING: a role file pushes the ratio of app_reporting past 2.0.
    d = base / "ceiling"
    w(d / "server/bin/ums-server/pools/jobs.toml", """[role]
name = "jobs"
instances = 2
[modules]
reporting = 3
""")

    for extra in ("clients-drift", "ceiling", "shape"):
        w(base / extra / "server/xtask/limits-13.4.toml", limits)

    # POOLS-SHAPE: a Pools file without [role].
    d = base / "shape"
    w(d / "server/bin/ums-server/pools/api.toml", "[modules]\nexam = 1\n")

    # clean control: the real Pools values.
    d = base / "clean"
    for name, instances, modules in [
        ("api", 3, {"exam": 4, "integrity": 2, "identity": 2, "attendance": 1, "payment": 1,
                    "cohort": 1, "notification": 1, "tenancy": 1, "facilities": 1, "qbank": 1,
                    "conversation": 1, "aigrading": 1, "files": 1, "kernel": 1, "academic": 1,
                    "platform": 1}),
        ("jobs", 2, {"exam": 2, "integrity": 1, "identity": 1, "attendance": 1, "payment": 1,
                     "cohort": 1, "notification": 1, "tenancy": 1, "facilities": 1, "qbank": 1,
                     "conversation": 1, "aigrading": 1, "files": 1, "kernel": 1, "reporting": 1}),
        ("scheduler", 2, {"kernel": 1, "audit": 1}),
        ("relay", 2, {"relay": 1}),
    ]:
        lines = [f'[role]\nname = "{name}"\ninstances = {instances}\n', "[modules]"]
        for module, size in modules.items():
            lines.append(f"{module} = {size}")
        w(d / f"server/bin/ums-server/pools/{name}.toml", "\n".join(lines) + "\n")
        w(d / "server/xtask/limits-13.4.toml", limits)


def sql_fixtures() -> None:
    base = ROOT / "sql"
    policy_require = (
        '[security_definer]\nsearch_path_mode = "REQUIRE"\nsearch_path = "pg_catalog, exam"\n'
    )

    # SQL-FORCE-RLS: a business table with ENABLE but no FORCE.
    d = base / "force-rls"
    w(d / "db/migrations/exam/V202601010000__expand_init_exam.sql",
      "SET LOCAL lock_timeout = '2s';\nCREATE TABLE exam.exam_paper (id uuid);\n"
      "ALTER TABLE exam.exam_paper ENABLE ROW LEVEL SECURITY;\n")
    w(d / "xtask/sql-policy.toml", policy_require)

    # SQL-LISTEN
    d = base / "listen"
    w(d / "db/migrations/exam/V202601010000__expand_init_exam.sql",
      "SET LOCAL lock_timeout = '2s';\nLISTEN exam_events;\n")
    w(d / "xtask/sql-policy.toml", policy_require)

    # SQL-SET-SESSION: a session-level SET.
    d = base / "set-session"
    w(d / "db/migrations/exam/V202601010000__expand_init_exam.sql",
      "SET search_path = exam;\n")
    w(d / "xtask/sql-policy.toml", policy_require)

    # SQL-SET-SESSION in a Rust file (DB-T15): session-level SET in a string literal.
    d = base / "set-session-rust"
    w(d / "db/migrations/exam/V202601010000__expand_init_exam.sql",
      "SET LOCAL lock_timeout = '2s';\nCREATE SCHEMA IF NOT EXISTS exam;\n")
    w(d / "xtask/sql-policy.toml", policy_require)
    w(d / "server/crates/modules/exam/src/lib.rs",
      "pub async fn leak(conn: &mut sqlx::PgConnection) {\n"
      "    let _ = sqlx::query(\"SET search_path = exam\").execute(conn).await;\n"
      "}\n")

    # SQL-LISTEN in a Rust file (DB-T15): LISTEN/NOTIFY is prohibited (§13.2).
    d = base / "listen-rust"
    w(d / "db/migrations/exam/V202601010000__expand_init_exam.sql",
      "SET LOCAL lock_timeout = '2s';\nCREATE SCHEMA IF NOT EXISTS exam;\n")
    w(d / "xtask/sql-policy.toml", policy_require)
    w(d / "server/crates/modules/exam/src/lib.rs",
      "pub async fn subscribe(conn: &mut sqlx::PgConnection) {\n"
      "    let _ = sqlx::query(\"LISTEN exam_events\").execute(conn).await;\n"
      "}\n")

    # SQL-SECDEF-SEARCHPATH: SECURITY DEFINER without the pinned search_path.
    d = base / "secdef-searchpath"
    w(d / "db/migrations/exam/V202601010000__expand_init_exam.sql",
      "SET LOCAL lock_timeout = '2s';\n"
      "CREATE FUNCTION exam.f() RETURNS int LANGUAGE sql SECURITY DEFINER AS $$ SELECT 1 $$;\n"
      "REVOKE ALL ON FUNCTION exam.f() FROM PUBLIC;\n")
    w(d / "xtask/sql-policy.toml", policy_require)

    # SQL-SECDEF-PUBLIC: SECURITY DEFINER keeps EXECUTE for PUBLIC.
    d = base / "secdef-public"
    w(d / "db/migrations/exam/V202601010000__expand_init_exam.sql",
      "SET LOCAL lock_timeout = '2s';\n"
      "CREATE FUNCTION exam.f() RETURNS int LANGUAGE sql SECURITY DEFINER "
      "SET search_path = pg_catalog, exam AS $$ SELECT 1 $$;\n")
    w(d / "xtask/sql-policy.toml", policy_require)

    # clean control
    d = base / "clean"
    w(d / "db/migrations/exam/V202601010000__expand_init_exam.sql",
      "SET LOCAL lock_timeout = '2s';\n"
      "CREATE TABLE exam.exam_paper (id uuid);\n"
      "ALTER TABLE exam.exam_paper ENABLE ROW LEVEL SECURITY;\n"
      "ALTER TABLE exam.exam_paper FORCE ROW LEVEL SECURITY;\n"
      "CREATE FUNCTION exam.f() RETURNS int LANGUAGE sql SECURITY DEFINER "
      "SET search_path = pg_catalog, exam AS $$ SELECT 1 $$;\n"
      "REVOKE ALL ON FUNCTION exam.f() FROM PUBLIC;\n")
    w(d / "xtask/sql-policy.toml", policy_require)
    # Allowed Rust constructs must not trip the scan: `SET LOCAL`,
    # `set_config(..., true)`, an `UPDATE ... SET` continuation line, and
    # SET/LISTEN words inside Rust comments.
    w(d / "server/crates/modules/exam/src/lib.rs",
      "//! Allowed constructs only; comments naming SET or LISTEN are ignored.\n"
      "pub async fn allowed(conn: &mut sqlx::PgConnection) {\n"
      "    // SET search_path = exam; LISTEN exam_events;\n"
      "    let _ = sqlx::query(\"SELECT set_config('app.tenant_id', $1, true)\")\n"
      "        .execute(conn)\n"
      "        .await;\n"
      "    let _ = sqlx::query(\"SET LOCAL lock_timeout = '2s'\")\n"
      "        .execute(conn)\n"
      "        .await;\n"
      "    let _ = sqlx::query(\"UPDATE exam.exam_paper\\nSET title = $1\")\n"
      "        .execute(conn)\n"
      "        .await;\n"
      "    let _ = sqlx::query(\"SELECT current_setting('app.tenant_id', true)\")\n"
      "        .execute(conn)\n"
      "        .await;\n"
      "}\n")


def migrate_fixtures() -> None:
    base = ROOT / "migrate"
    ok = ("SET LOCAL lock_timeout = '2s';\nCREATE SCHEMA IF NOT EXISTS {s};\n")

    # MIGRATE-DUPLICATE-TIMESTAMP
    d = base / "duplicate-stamp"
    w(d / "db/migrations/exam/V202601010000__expand_a.sql", ok.format(s="exam"))
    w(d / "db/migrations/qbank/V202601010000__expand_b.sql", ok.format(s="qbank"))

    # MIGRATE-NAME: wrong naming shape.
    d = base / "bad-name"
    w(d / "db/migrations/exam/0001_init.sql", ok.format(s="exam"))

    # MIGRATE-NO-LOCK-TIMEOUT: DDL without lock_timeout.
    d = base / "no-lock-timeout"
    w(d / "db/migrations/exam/V202601010000__expand_a.sql", "CREATE SCHEMA IF NOT EXISTS exam;\n")

    # MIGRATE-CHECKSUM-CHANGED + MIGRATE-INSERTED-BEFORE-APPLIED share one tree with
    # an "applied" sidecar consumed through MIGRATE_APPLIED_JSON.
    d = base / "applied-conflict"
    w(d / "db/migrations/exam/V202601010000__expand_a.sql", ok.format(s="exam"))
    w(d / "db/migrations/exam/V202602010000__expand_b.sql", ok.format(s="exam"))
    w(d / "applied.json", json.dumps([
        {"key": "db/migrations/exam/V202602010000__expand_b.sql", "checksum": "deadbeef"},
    ]))

    # MIGRATE-DUPLICATE-OBJECT (DBM-06): two migrations create the same table.
    d = base / "duplicate-object"
    w(d / "db/migrations/exam/V202601010000__expand_a.sql",
      "SET LOCAL lock_timeout = '2s';\nCREATE TABLE exam.item (id uuid);\n")
    w(d / "db/migrations/exam/V202602010000__expand_b.sql",
      "SET LOCAL lock_timeout = '2s';\nCREATE TABLE IF NOT EXISTS exam.item (id uuid);\n")

    # clean control (two ordered expand migrations, no applied rows).
    d = base / "clean"
    w(d / "db/migrations/exam/V202601010000__expand_a.sql", ok.format(s="exam"))
    w(d / "db/migrations/exam/V202602010000__expand_b.sql", ok.format(s="exam"))


def doc_fixtures() -> None:
    base = ROOT / "doc"

    # DOC-UNDEFINED-ID: SP-01 cited in §22.4 but absent from §0.6.
    d = base / "undefined-id"
    w(d / "docs/what_to_build/SAD/SAD_v3.2.md", """# System Architecture Document (SAD)
Version 3.2, Approved

0.6 Open issues and gates

| ID | Issue |
|---|---|
| SAD-OI-13 | BRD signature |

Section 22: Testing

22.4 Spikes

| Identifier | Spike |
|---|---|
| SP-01 | PgBouncer [users] |

Section 26: Architecture Decision Record

| ID | Decision |
|---|---|
| ADR-05 | Single event writer |

Section 28: Open Issues and Change Requests

| ID | Item |
|---|---|
| SAD-OI-13 | BRD signature |
""")

    # DOC-DUPLICATE-ID: the same id twice in §0.6.
    d = base / "duplicate-id"
    w(d / "docs/what_to_build/SAD/SAD_v3.2.md", """# System Architecture Document (SAD)
Version 3.2, Approved

0.6 Open issues and gates

| ID | Issue |
|---|---|
| SAD-OI-13 | BRD signature |
| SAD-OI-13 | BRD signature again |

Section 26: Architecture Decision Record

| ID | Decision |
|---|---|

Section 28: Open Issues and Change Requests

| ID | Item |
|---|---|
| SAD-OI-13 | BRD signature |
""")

    # DOC-VERSION: file body declares the wrong version.
    d = base / "version"
    w(d / "docs/what_to_build/SAD/SAD_v3.2.md", """# System Architecture Document (SAD)
Version 3.1, Draft for Approval

0.6 Open issues and gates

| ID | Issue |
|---|---|

Section 26: Architecture Decision Record

| ID | Decision |
|---|---|

Section 28: Open Issues and Change Requests

| ID | Item |
|---|---|
""")

    # clean control
    d = base / "clean"
    w(d / "docs/what_to_build/SAD/SAD_v3.2.md", """# System Architecture Document (SAD)
Version 3.2, Approved

0.6 Open issues and gates

| ID | Issue |
|---|---|
| SP-01 | PgBouncer [users] |
| ADR-05 | Single event writer |
| SAD-OI-13 | BRD signature |

Section 22: Testing

22.4 Spikes

| Identifier | Spike |
|---|---|
| SP-01 | PgBouncer [users] |

Section 26: Architecture Decision Record

| ID | Decision |
|---|---|
| ADR-05 | Single event writer |

Section 28: Open Issues and Change Requests

| ID | Item |
|---|---|
| SAD-OI-13 | BRD signature |
| SP-01 | PgBouncer [users] |
| ADR-05 | Single event writer |
""")


def legacy_fixtures() -> None:
    """ENF-02 (plan §8.2): every new tree must be free of `legacy/` dependency edges.

    A planted violation is a *dependency declaration* that resolves into legacy/,
    not prose that cites legacy/ as provenance (comments are out of the gate's scope).
    """
    base = ROOT / "legacy"

    # LEGACY-CARGO-DEP: a crate declares a path dependency into legacy/.
    d = base / "cargo-dep"
    w(d / "server/Cargo.toml", cargo("ws", ["crates/modules/exam"]))
    w(d / "server/crates/modules/exam/Cargo.toml",
      pkg("ums-exam", [("ums-shared", "../../../legacy/ts-kernel/libs/shared")]))
    w(d / "server/crates/modules/exam/src/lib.rs", "")

    # LEGACY-CARGO-WORKSPACE: the workspace pulls a legacy member in.
    d = base / "cargo-workspace"
    w(d / "server/Cargo.toml", cargo("ws", ["crates/platform/problem", "../legacy/ts-kernel/libs"]))
    w(d / "server/crates/platform/problem/Cargo.toml", pkg("ums-problem", []))
    w(d / "server/crates/platform/problem/src/lib.rs", "")
    w(d / "legacy/ts-kernel/libs/Cargo.toml", pkg("legacy-libs", []))
    w(d / "legacy/ts-kernel/libs/src/lib.rs", "")

    # LEGACY-NPM-DEP: a web package depends on the legacy kernel by file: path.
    d = base / "npm-dep"
    w(d / "web/package.json", json.dumps({
        "name": "@ums/web",
        "private": True,
        "dependencies": {"@ucs/kernel": "file:../legacy/ts-kernel"},
    }, indent=2) + "\n")

    # LEGACY-NPM-WORKSPACE: the pnpm workspace glob reaches into legacy/.
    d = base / "pnpm-workspace"
    w(d / "web/pnpm-workspace.yaml",
      "packages:\n  - 'apps/*'\n  - 'packages/*'\n  - '../legacy/ts-kernel/libs/*'\n")

    # LEGACY-PUB-DEP: a Dart package depends on a legacy path.
    d = base / "pubspec"
    w(d / "mobile/app/pubspec.yaml",
      "name: ums_app\npublish_to: none\nversion: 0.0.0\n\n"
      "dependencies:\n  ums_core:\n    path: ../packages/ums_core\n"
      "  legacy_shared:\n    path: ../../legacy/ts-kernel/libs/shared\n")

    # clean control: the same file types, with no edge into legacy/.
    d = base / "clean"
    w(d / "server/Cargo.toml", cargo("ws", ["crates/platform/problem", "crates/modules/exam"]))
    w(d / "server/crates/platform/problem/Cargo.toml", pkg("ums-problem", []))
    w(d / "server/crates/platform/problem/src/lib.rs", "")
    w(d / "server/crates/modules/exam/Cargo.toml",
      pkg("ums-exam", [("ums-problem", "../../platform/problem")]))
    w(d / "server/crates/modules/exam/src/lib.rs",
      "// Ported from legacy/ts-kernel/db/migrations/0005_audit.sql (provenance only).\n")
    w(d / "web/package.json", json.dumps({
        "name": "@ums/web",
        "private": True,
        "dependencies": {"@ums/core": "workspace:*"},
    }, indent=2) + "\n")
    w(d / "web/pnpm-workspace.yaml", "packages:\n  - 'apps/*'\n  - 'packages/*'\n")
    w(d / "mobile/app/pubspec.yaml",
      "name: ums_app\npublish_to: none\nversion: 0.0.0\n\n"
      "dependencies:\n  ums_core:\n    path: ../packages/ums_core\n")
    w(d / "mobile/packages/ums_core/pubspec.yaml",
      "name: ums_core\npublish_to: none\nversion: 0.0.0\n")


def runtime_fixtures() -> None:
    """RST-11 (plan DEC-12 working value): DR-A6 and DR-A7 source rules."""
    base = ROOT / "runtime"

    # DR-A6: a module crate touches a raw PgPool instead of the tenant boundary.
    d = base / "dr-a6"
    w(d / "server/crates/modules/exam/src/lib.rs",
      "use sqlx::PgPool;\n\npub fn uses(_pool: &PgPool) {}\n")

    # DR-A7: tokio::spawn inside a transaction-scoped function.
    d = base / "dr-a7"
    w(d / "server/crates/modules/exam/src/lib.rs",
      "pub async fn bad() {\n    let _tx = tenant_tx();\n    tokio::spawn(async {});\n}\n")

    # clean control: ordinary module source with no engine usage or in-tx spawn.
    d = base / "clean"
    w(d / "server/crates/modules/exam/src/lib.rs",
      "pub fn ok() -> u32 {\n    1\n}\n")


def main() -> None:
    if ROOT.exists():
        shutil.rmtree(ROOT)
    arch_fixtures()
    pools_fixtures()
    sql_fixtures()
    migrate_fixtures()
    doc_fixtures()
    legacy_fixtures()
    runtime_fixtures()
    count = sum(1 for p in ROOT.rglob("*") if p.is_file())
    print(f"wrote {count} fixture files under {ROOT}")


if __name__ == "__main__":
    main()
