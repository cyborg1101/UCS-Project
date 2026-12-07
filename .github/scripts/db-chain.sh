#!/usr/bin/env bash
# The stage-5 database chain (SAD v3.2 §23.1 stage 5; plan DB-06/DB-07/DB-08).
#
# Shared by ci.yml and nightly.yml so the ordering exists in exactly one place.
# Every constraint below was established by observing the real chain, not by
# reading it — the notes say which failure each step prevents.
#
#   1. bootstrap roles          needs a superuser; `migrator` is NOCREATEROLE (§12.2)
#   2. ALTER DATABASE ... OWNER TO migrator
#                               `migrate` creates platform.schema_migration, and a
#                               non-owner is refused: MIGRATE-TRACKING, exit 44
#   3. migrate --apply          fail fast; nothing later runs against a partial schema
#   4. hardening                superuser-only event triggers
#   5. invariants               I-6 requires the chain to carry ZERO seed rows
#   6. seeds                    therefore LAST, after I-6 has proved the chain clean
#   7. re-validate              idempotent ("applied 0, skipped N"), asserts the
#                               tracking table still agrees with the tree
set -euo pipefail

CI_DB="${CI_DB:-ucs_ci}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
SUPER_PSQL=(psql -h "${PGHOST:-127.0.0.1}" -p "${PGPORT:-5432}" -U "${PGUSER:-postgres}")

step() { printf '\n== %s ==\n' "$*"; }

cd "${ROOT}"

step "stage 5.1: create database ${CI_DB}"
"${SUPER_PSQL[@]}" -q -d postgres -c "DROP DATABASE IF EXISTS ${CI_DB}"
"${SUPER_PSQL[@]}" -q -d postgres -c "CREATE DATABASE ${CI_DB}"

step "stage 5.2: bootstrap roles (superuser)"
# Roles must exist before ownership can be handed to migrator.
"${SUPER_PSQL[@]}" -q -v ON_ERROR_STOP=1 -d "${CI_DB}" -f db/bootstrap/0001_roles.sql

step "stage 5.3: hand the database to migrator"
"${SUPER_PSQL[@]}" -q -d postgres -c "ALTER DATABASE ${CI_DB} OWNER TO migrator"

step "stage 5.4: migrate --apply (fail fast)"
# No pipeline and no `tail`: this exit status is cargo's own, so a migration
# error stops the script here (set -e) instead of surfacing as a later symptom.
(
  cd server
  DATABASE_URL="postgres://migrator@${PGHOST:-127.0.0.1}:${PGPORT:-5432}/${CI_DB}" \
    cargo xtask migrate --apply --root ..
)

step "stage 5.5: hardening (superuser-only event triggers)"
for f in db/hardening/*.sql; do
  [ -e "$f" ] || continue
  echo "applying $f"
  "${SUPER_PSQL[@]}" -q -v ON_ERROR_STOP=1 -d "${CI_DB}" -f "$f"
done

step "stage 5.6: invariants (I-6: the chain must carry no seed data)"
"${SUPER_PSQL[@]}" -q -v ON_ERROR_STOP=1 -d "${CI_DB}" -f db/tests/invariants.sql

step "stage 5.7: seeds (last, after I-6 has proved the chain is clean)"
for f in db/seeds/dev/*.sql; do
  [ -e "$f" ] || continue
  echo "applying $f"
  "${SUPER_PSQL[@]}" -q -v ON_ERROR_STOP=1 -d "${CI_DB}" -f "$f"
done

step "stage 5.8: idempotency — re-apply must succeed and change nothing"
# `migrate` WITHOUT --apply is offline validation only: it never opens the
# database, so it cannot prove the tracking table agrees with the tree (it prints
# every file as "[pending]" regardless). Observed, not assumed. The real check is
# to apply again and require "applied 0": that reads platform.schema_migration,
# compares checksums, and would fail with MIGRATE-CHECKSUM-CHANGED if the tree
# had drifted from what was recorded.
reapply_log="$(mktemp)"
(
  cd server
  DATABASE_URL="postgres://migrator@${PGHOST:-127.0.0.1}:${PGPORT:-5432}/${CI_DB}" \
    cargo xtask migrate --apply --root ..
) > "${reapply_log}" 2>&1
rc=$?
cat "${reapply_log}"
[ "${rc}" -eq 0 ] || { echo "stage 5.8: re-apply exited ${rc}" >&2; exit "${rc}"; }
if ! grep -qE 'applied 0 migration' "${reapply_log}"; then
  echo "stage 5.8: expected 'applied 0 migration(s)' but none was reported." >&2
  echo "  A non-zero count means the chain was not fully applied, or the" >&2
  echo "  tracking table disagrees with the tree. Investigate before trusting" >&2
  echo "  any later stage." >&2
  exit 1
fi

echo
echo "db-chain: PASS (bootstrap, migrate, hardening, invariants, seeds, idempotent re-apply)"
