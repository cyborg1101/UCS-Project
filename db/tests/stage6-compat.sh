#!/usr/bin/env bash
# DB-07 (stage 6) — migration compatibility against the previous release.
#
# Applies the branch chain to a clone of the frozen previous-release snapshot
# (docs/architecture/baseline, EC-05) and reports whether it applies.
# Expected and recorded result: it does NOT — see docs/architecture/db-parity-report.md.
# The chain is a rebuild for an empty database, not a delta on the legacy schema.
set -u
SNAP="${SNAP_DB:-ucs_baseline_a}"; WORK="${WORK_DB:-ucs_m4_compat}"
psql -q -d postgres -c "DROP DATABASE IF EXISTS $WORK" >/dev/null
psql -q -d postgres -c "CREATE DATABASE $WORK TEMPLATE $SNAP OWNER migrator" >/dev/null || exit 2
echo "cloned $SNAP -> $WORK"
cd "$(dirname "$0")/../.." || exit 2
DATABASE_URL="postgres://migrator@127.0.0.1:5432/$WORK" cargo xtask migrate --apply; rc=$?
echo "stage6 exit=$rc (expected 44: the first colliding file is V202612061020)"
exit $rc
