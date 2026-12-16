#!/usr/bin/env bash
# Browser-independent local dev bootstrap (ENV-01). Brings up the pinned compose
# stack and waits until Postgres is reachable through PgBouncer before returning.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
COMPOSE="${1:-$ROOT/deploy/compose/compose.dev.yaml}"

if ! command -v docker >/dev/null 2>&1; then
  echo "dev-up: docker is not installed in this environment." >&2
  echo "dev-up: ENV-01's 'just dev-up on a clean clone' cannot be verified here." >&2
  exit 69
fi
if ! docker compose version >/dev/null 2>&1; then
  echo "dev-up: the docker compose plugin is missing." >&2
  exit 69
fi
if [ ! -f "$COMPOSE" ]; then
  echo "dev-up: compose file not found: $COMPOSE" >&2
  exit 69
fi

docker compose -f "$COMPOSE" up -d --wait

for _ in $(seq 1 30); do
  if docker compose -f "$COMPOSE" exec -T postgres \
    psql "postgresql://postgres@pgbouncer:5432/postgres" \
    -v ON_ERROR_STOP=1 -qAtc "select 1" >/dev/null 2>&1; then
    echo "dev-up: ready (postgres 127.0.0.1:5432, pgbouncer 127.0.0.1:6432)"
    exit 0
  fi
  sleep 1
done

echo "dev-up: pgbouncer did not become reachable through pgbouncer:5432" >&2
docker compose -f "$COMPOSE" logs --tail=80 pgbouncer >&2 || true
exit 1
