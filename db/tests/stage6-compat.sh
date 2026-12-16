#!/usr/bin/env bash
# DB-07 (stage 6) — migration compatibility against the previous release.
#
# Clones the frozen previous-release snapshot (docs/where_we_are/others/engineering_records/baseline,
# EC-05 snapshot database) and applies the branch chain to it.
#
# RECORDED RESULT: it does NOT apply. The first collision is
# V202612061020 with `relation "audit_entry" already exists` (exit 44),
# because the new chain is a rebuild for an empty database and not a delta
# over the legacy schema. See docs/where_we_are/what_is_built/rising_up/phase-0-remediation/db-05/reports/db-parity-report.md (DB-07).
#
# This script asserts that outcome rather than pretending it succeeds: a
# "pass" here means "the recorded incompatibility still reproduces".
#
# Usage:  bash db/tests/stage6-compat.sh
#   SNAP_DB   snapshot database to clone   (default ucs_baseline_a)
#   WORK_DB   disposable clone name        (default ucs_m4_compat)
#   PSQL      how to reach the cluster     (default psql -h 127.0.0.1 -p 5432 -U postgres)
set -u

SNAP="${SNAP_DB:-ucs_baseline_a}"
WORK="${WORK_DB:-ucs_m4_compat}"
PSQL="${PSQL:-psql -h ${PGHOST:-127.0.0.1} -p ${PGPORT:-5432} -U ${PGUSER:-postgres}}"
read -r -a PSQL_ARR <<< "$PSQL"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"

cd "$ROOT" || exit 2

# 1. Clone the previous-release snapshot. A template copy needs no active
#    connections on the source, which is why it is used instead of pg_dump.
"${PSQL_ARR[@]}" -q -d postgres -c "DROP DATABASE IF EXISTS $WORK" >/dev/null || exit 2
"${PSQL_ARR[@]}" -q -d postgres -c "CREATE DATABASE $WORK TEMPLATE $SNAP OWNER migrator" >/dev/null || exit 2
echo "stage6: cloned $SNAP -> $WORK"

# 2. Confirm this really is the previous release, so a silently empty clone
#    cannot produce a false pass.
APPLIED=$("${PSQL_ARR[@]}" -X -q -d "$WORK" -tAc \
  "SELECT count(*) FROM public.schema_migrations" 2>/dev/null || echo 0)
echo "stage6: previous-release migrations already applied = $APPLIED"
if [ "$APPLIED" -lt 5 ]; then
  echo "stage6: FAIL — the snapshot is not the previous release (expected >= 5)"
  exit 3
fi

# 3. Apply the branch chain. --apply uses DATABASE_URL.
#
#    `cargo xtask` is a cargo alias defined in server/.cargo/config.toml, so
#    the command has to run from server/ with --root pointing at the repo.
set +e
(
  cd "$ROOT/server" || exit 2
  export DATABASE_URL="postgres://migrator@127.0.0.1:5432/$WORK"
  if [ -n "${CARGO_TARGET_DIR:-}" ]; then export CARGO_TARGET_DIR; fi
  cargo xtask migrate --root "$ROOT" --apply
) > /tmp/stage6.out 2>&1
rc=$?
set -e
echo "stage6: cargo xtask migrate --apply exit=$rc"
first=$(grep -oE 'V[0-9]{12}__[a-z_]+\.[a-z]+ failed' /tmp/stage6.out | head -1)
[ -n "${first:-}" ] && echo "stage6: first failing file = $first"
grep -E 'already exists|MIGRATE-SQL' /tmp/stage6.out | head -2

# 4. The recorded outcome is a refusal at 1002/1020. Anything else means the
#    compatibility story changed and this file must be re-read.
if [ "$rc" -eq 44 ] && grep -q 'already exists' /tmp/stage6.out; then
  echo "stage6: PASS — recorded incompatibility reproduced (chain is a rebuild, not a delta)"
  exit 0
fi

echo "stage6: UNEXPECTED — exit=$rc, outcome differs from the recorded result"
exit 4
