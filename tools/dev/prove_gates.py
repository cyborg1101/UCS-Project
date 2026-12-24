#!/usr/bin/env python3
"""ENF-01 proof runner: every gate must FAIL on its planted violation, for the
expected reason, and PASS on the clean control.

A gate that passes a violation, or fails for a different rule, fails this run
(plan §8.2: "a failure for another reason does not count").

Usage:
    python3 tools/dev/prove_gates.py [--json]
"""
import json
import os
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
FIXTURES = ROOT / "tests/fixtures/gates"
XTASK = ROOT / "server"

# (gate, fixture, expected rule, expected exit code)
CASES = [
    ("check-arch", "arch/dr-a1", "DR-A1", 41),
    ("check-arch", "arch/dr-a2", "DR-A2", 41),
    ("check-arch", "arch/dr-a3", "DR-A3", 41),
    ("check-arch", "arch/dr-a4-sqlx", "DR-A4", 41),
    ("check-arch", "arch/dr-a4-interface", "DR-A4", 41),
    ("check-arch", "arch/dr-a5", "DR-A5", 41),
    # PF internal crate + test-kit rules (PF-T02 plan §7.2).
    ("check-arch", "arch/internal-consumer", "ARCH-INTERNAL-CONSUMER", 41),
    ("check-arch", "arch/test-kit-normal-dep", "ARCH-TEST-KIT-DEV", 41),
    ("check-pools", "pools/clients-drift", "POOLS-CLIENTS-DRIFT", 42),
    ("check-pools", "pools/ceiling", "POOLS-CEILING", 42),
    ("check-pools", "pools/shape", "POOLS-SHAPE", 42),
    ("check-sql", "sql/force-rls", "SQL-FORCE-RLS", 43),
    ("check-sql", "sql/listen", "SQL-LISTEN", 43),
    ("check-sql", "sql/set-session", "SQL-SET-SESSION", 43),
    # DB-T15 (PF-T08): session SET / LISTEN in Rust string literals.
    ("check-sql", "sql/set-session-rust", "SQL-SET-SESSION", 43),
    ("check-sql", "sql/listen-rust", "SQL-LISTEN", 43),
    ("check-sql", "sql/secdef-searchpath", "SQL-SECDEF-SEARCHPATH", 43),
    ("check-sql", "sql/secdef-public", "SQL-SECDEF-PUBLIC", 43),
    ("migrate", "migrate/duplicate-stamp", "MIGRATE-DUPLICATE-TIMESTAMP", 44),
    ("migrate", "migrate/bad-name", "MIGRATE-NAME", 44),
    ("migrate", "migrate/no-lock-timeout", "MIGRATE-NO-LOCK-TIMEOUT", 44),
    ("migrate", "migrate/applied-conflict", "MIGRATE-CHECKSUM-CHANGED", 44),
    # DBM-06 (PF-T08): one object created by two migration files.
    ("migrate", "migrate/duplicate-object", "MIGRATE-DUPLICATE-OBJECT", 44),
    ("check-doc", "doc/undefined-id", "DOC-UNDEFINED-ID", 45),
    ("check-doc", "doc/duplicate-id", "DOC-DUPLICATE-ID", 45),
    ("check-doc", "doc/version", "DOC-VERSION", 45),
    # ENF-02: legacy isolation. A dependency edge into legacy/ must be refused, for
    # the rule that names the manifest kind it was found in.
    ("check-legacy", "legacy/cargo-dep", "LEGACY-CARGO-DEP", 52),
    ("check-legacy", "legacy/cargo-workspace", "LEGACY-CARGO-WORKSPACE", 52),
    ("check-legacy", "legacy/npm-dep", "LEGACY-NPM-DEP", 52),
    ("check-legacy", "legacy/pnpm-workspace", "LEGACY-NPM-WORKSPACE", 52),
    ("check-legacy", "legacy/pubspec", "LEGACY-PUB-DEP", 52),
    ("check-runtime", "runtime/dr-a6", "DR-A6", 53),
    ("check-runtime", "runtime/dr-a7", "DR-A7", 53),
    # CFG-10 (PF-T03): Secret::expose call sites must be on the secret-handling.md allowlist.
    ("check-secrets", "secrets/exposed", "SECRET-EXPOSE-ALLOWLIST", 49),
]

# (gate, fixture) that must PASS
CLEAN = [
    ("check-arch", "arch/clean"),
    ("check-pools", "pools/clean"),
    ("check-sql", "sql/clean"),
    ("migrate", "migrate/clean"),
    ("check-doc", "doc/clean"),
    ("check-legacy", "legacy/clean"),
    ("check-runtime", "runtime/clean"),
    ("check-secrets", "secrets/clean"),
]


def run(gate: str, fixture: pathlib.Path, applied_json: pathlib.Path | None = None):
    cmd = [
        "cargo", "run", "--quiet", "--package", "xtask", "--",
        gate, "--root", str(fixture),
    ]
    if gate == "migrate":
        cmd += ["--dry-run"]
    env = _env()
    if applied_json is not None:
        env["MIGRATE_APPLIED_JSON"] = str(applied_json)
    proc = subprocess.run(  # noqa: S603
        cmd, cwd=XTASK, capture_output=True, text=True, env=env, timeout=300, check=False
    )
    return proc.returncode, proc.stdout + proc.stderr


def _env() -> dict[str, str]:
    env = {"CARGO_NET_OFFLINE": "true", "PATH": _path()}
    # Linkers need a writable temp directory; on Windows its absence falls back to
    # a protected system path. Keep these minimal and hermetic.
    for key in ("TEMP", "TMP", "TMPDIR"):
        value = os.environ.get(key)
        if value:
            env[key] = value
    return env


def _path() -> str:
    return os.environ.get("PATH", "/usr/local/bin:/usr/bin:/bin")


def main() -> int:
    results = []
    failures = 0

    for gate, fixture, rule, code in CASES:
        applied = None
        if gate == "migrate" and (FIXTURES / fixture / "applied.json").exists():
            applied = FIXTURES / fixture / "applied.json"
        rc, out = run(gate, FIXTURES / fixture, applied)
        ok = rc == code and rule in out
        if not ok:
            failures += 1
        results.append({
            "kind": "negative",
            "gate": gate,
            "fixture": fixture,
            "expected_rule": rule,
            "expected_exit": code,
            "actual_exit": rc,
            "rule_seen": rule in out,
            "ok": ok,
        })
        status = "PASS" if ok else "FAIL"
        print(f"[{status}] {gate} on {fixture}: exit={rc} (want {code}), rule {rule} "
              f"{'seen' if rule in out else 'MISSING'}")
        if not ok:
            print(out.rstrip())

    for gate, fixture in CLEAN:
        rc, out = run(gate, FIXTURES / fixture)
        ok = rc == 0
        if not ok:
            failures += 1
        results.append({
            "kind": "positive",
            "gate": gate,
            "fixture": fixture,
            "expected_exit": 0,
            "actual_exit": rc,
            "ok": ok,
        })
        print(f"[{'PASS' if ok else 'FAIL'}] {gate} on {fixture}: exit={rc} (want 0)")
        if not ok:
            print(out.rstrip())

    if "--json" in sys.argv:
        print(json.dumps(results, indent=2))

    total = len(results)
    print(f"\nENF-01: {total - failures}/{total} proofs hold")
    return 0 if failures == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
