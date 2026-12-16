#!/usr/bin/env bash
# SP-01 (SAD 13.1): verify PgBouncer 1.23+ enforces per-user pool_size in the
# [users] section. If this holds, the SAD "pool_size per user in [users]" model
# needs no per-module alias in [databases].
#
# Measured behaviour (direct backend count, not wall-clock timing): while
# clients hold 4-second transactions, count how many backend sessions
# pg_stat_activity sees for that user.
#   app_a has pool_size=2; 3 concurrent clients -> exactly 2 active backends
#   app_b has pool_size=1; 2 concurrent clients -> exactly 1 active backend
# If [users] pool_size were ignored (default_pool_size=5), the counts would be
# 3 and 2 respectively and the assertions below would fail.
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

measure_pool() {
  local user="$1" clients="$2" expected="$3"
  local pids=()
  for _ in $(seq 1 "$clients"); do
    psql -h 127.0.0.1 -p "$PORT" -U "$user" -d postgres -qAt \
      -c "BEGIN; SELECT pg_sleep(4); COMMIT;" >/dev/null 2>&1 &
    pids+=("$!")
  done
  sleep 2
  local actual
  actual="$(docker exec "$PG" psql -U postgres -d postgres -Atc \
    "select count(*) from pg_stat_activity where usename='${user}' and state='active'")"
  for pid in "${pids[@]}"; do wait "$pid" || true; done
  echo "$actual"
  if [ "$actual" != "$expected" ]; then
    echo "sp-01: FAIL - ${user}: expected ${expected} backend(s), saw ${actual}" >&2
    exit 1
  fi
  echo "sp-01: ${user}: ${clients} clients -> ${actual} active backend(s) (pool_size=${expected})"
}

echo "sp-01: pgbouncer version: $(docker exec "$PGB" pgbouncer --version 2>&1 | head -1)"
measure_pool app_a 3 2
measure_pool app_b 2 1
echo "sp-01: PASS - PgBouncer 1.23.1 enforces per-user [users] pool_size under transaction pooling"
