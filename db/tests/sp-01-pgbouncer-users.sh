#!/usr/bin/env bash
# SP-01 (DEC working value for SAD 13.1): verify PgBouncer 1.23+ enforces
# per-user pool_size in the [users] section. If this holds, the SAD "pool_size
# per user in [users]" model needs no per-module alias in [databases].
#
# Measured behaviour:
#   app_a has pool_size=2; 3 concurrent 2s transactions must take >= ~4s
#   app_b has pool_size=1; 2 concurrent 2s transactions must take >= ~4s
# If [users] pool_size were ignored (default_pool_size=5), all would finish
# in ~2s and the assertions below would fail.
set -euo pipefail

NET="${SP01_NET:-sp01-net}"
PG="${SP01_PG:-sp01-pg}"
PGB="${SP01_PGB:-sp01-pgbouncer}"
TMP="$(mktemp -d)"
PORT="${SP01_PORT:-65432}"

cleanup() {
  docker rm -f "$PG" "$PGB" >/dev/null 2>&1 || true
  docker network rm "$NET" >/dev/null 2>&1 || true
  rm -rf "$TMP"
}
trap cleanup EXIT

docker network create "$NET" >/dev/null
docker run -d --name "$PG" --network "$NET" \
  -e POSTGRES_USER=postgres -e POSTGRES_PASSWORD=postgres \
  -e POSTGRES_HOST_AUTH_METHOD=trust \
  mirror.gcr.io/library/postgres:17 >/dev/null

for _ in $(seq 1 40); do
  if docker exec "$PG" pg_isready -U postgres >/dev/null 2>&1; then break; fi
  sleep 1
done
docker exec "$PG" psql -U postgres -v ON_ERROR_STOP=1 -q \
  -c "CREATE ROLE app_a LOGIN" -c "CREATE ROLE app_b LOGIN"

cat > "$TMP/pgbouncer.ini" <<EOF
[databases]
postgres = host=$PG port=5432 dbname=postgres

[users]
app_a = pool_size=2
app_b = pool_size=1

[pgbouncer]
listen_addr = 0.0.0.0
listen_port = 6432
auth_type = trust
auth_file = /etc/pgbouncer/userlist.txt
pool_mode = transaction
max_client_conn = 100
default_pool_size = 5
admin_users = postgres
log_connections = 1
log_disconnections = 1
EOF
cat > "$TMP/userlist.txt" <<'EOF'
"app_a" ""
"app_b" ""
"postgres" ""
EOF
chmod 755 "$TMP"
chmod 644 "$TMP/pgbouncer.ini" "$TMP/userlist.txt"

docker run -d --name "$PGB" --network "$NET" -p "127.0.0.1:$PORT:6432" \
  -v "$TMP:/etc/pgbouncer:ro" \
  mirror.gcr.io/edoburu/pgbouncer:v1.23.1-p3 >/dev/null

for _ in $(seq 1 40); do
  if psql -h 127.0.0.1 -p "$PORT" -U app_a -d postgres -Atc "select 1" >/dev/null 2>&1; then break; fi
  sleep 0.5
done

run_concurrent() {
  local user="$1" n="$2" tag="$3"
  local pids=()
  for _ in $(seq 1 "$n"); do
    psql -h 127.0.0.1 -p "$PORT" -U "$user" -d postgres -qAt \
      -c "BEGIN; SELECT pg_sleep(2); COMMIT;" >/dev/null 2>&1 &
    pids+=("$!")
  done
  for pid in "${pids[@]}"; do wait "$pid"; done
}

measure_ms() {
  local start end
  start=$(date +%s%3N)
  run_concurrent "$1" "$2" "$3"
  end=$(date +%s%3N)
  echo $((end - start))
}

echo "sp-01: pgbouncer version: $(docker exec "$PGB" pgbouncer --version 2>&1 | head -1)"
a_ms=$(measure_ms app_a 3 pool_size-2)
echo "sp-01: app_a (pool_size=2, 3 clients): ${a_ms}ms"
b_ms=$(measure_ms app_b 2 pool_size-1)
echo "sp-01: app_b (pool_size=1, 2 clients): ${b_ms}ms"

if [ "$a_ms" -lt 3500 ]; then
  echo "sp-01: FAIL - app_a pool_size=2 not enforced (3 concurrent 2s txns took ${a_ms}ms)" >&2
  exit 1
fi
if [ "$b_ms" -lt 3500 ]; then
  echo "sp-01: FAIL - app_b pool_size=1 not enforced (2 concurrent 2s txns took ${b_ms}ms)" >&2
  exit 1
fi
echo "sp-01: PASS - PgBouncer 1.23.1 enforces per-user [users] pool_size under transaction pooling"
