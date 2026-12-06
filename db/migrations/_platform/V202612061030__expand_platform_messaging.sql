-- =====================================================================
-- V202612061030__expand_platform_messaging
-- SAD v3.2 §9 (global ordered event log), §12.9 (audit/messaging live under
-- `_platform`), §13.2 (no LISTEN/NOTIFY; leases with an epoch instead).
--
-- EXECUTOR: `migrator`.
--
-- Ported from `legacy/ts-kernel/db/migrations/0006_messaging.sql`:
--   * `sample`/`app_sample` grants replaced by the sixteen `app_{schema}`
--     roles (DEC-10);
--   * `messaging.outbox_unpublished_age()` keeps the identifier guard and the
--     `pg_temp`-last search_path introduced by 0009 (F-3.4-c);
--   * the schema is in `RLS_EXEMPT_SCHEMAS` of check-sql: the log is
--     relay-owned and every app role reads it through
--     `messaging.read_subscribed()` only, so per-table policies would add
--     nothing but a false sense of isolation.
-- =====================================================================

SET LOCAL lock_timeout = '2s';

-- ---------------------------------------------------------------------
-- 1. Gap-free sequence from a counter row, never a Sequence: a Sequence is
--    non-transactional and a rollback burns a value, leaving a gap. An
--    UPDATE ... RETURNING on one row takes a row lock and rolls back with
--    the transaction.
-- ---------------------------------------------------------------------
CREATE TABLE messaging.log_counter (
  id       int PRIMARY KEY DEFAULT 1 CHECK (id = 1),
  last_seq bigint NOT NULL DEFAULT 0
);
INSERT INTO messaging.log_counter (id, last_seq) VALUES (1, 0);

-- ---------------------------------------------------------------------
-- 2. The log itself. Partitioned monthly; the primary key carries the
--    partition key as PostgreSQL requires. Global uniqueness of log_seq is
--    guaranteed by the counter, not by an index.
-- ---------------------------------------------------------------------
CREATE TABLE messaging.event_log (
  log_seq        bigint NOT NULL,
  event_id       uuid NOT NULL,
  tenant_id      uuid NOT NULL,
  producer       text NOT NULL,
  event_type     text NOT NULL,
  event_version  int NOT NULL DEFAULT 1,
  aggregate_type text,
  aggregate_id   uuid,
  aggregate_seq  bigint,
  payload        jsonb NOT NULL,
  metadata       jsonb NOT NULL DEFAULT '{}'::jsonb,
  correlation_id text,
  causation_id   uuid,
  occurred_at    timestamptz NOT NULL,
  recorded_at    timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (recorded_at, log_seq)
) PARTITION BY RANGE (recorded_at);

CREATE OR REPLACE FUNCTION messaging.ensure_month_partition(p_ts timestamptz) RETURNS void LANGUAGE plpgsql SECURITY DEFINER SET search_path = messaging, public, pg_temp AS $$
DECLARE
  v_start date := date_trunc('month', p_ts)::date;
  v_end   date := (date_trunc('month', p_ts) + interval '1 month')::date;
  v_name  text := 'event_log_' || to_char(v_start, 'YYYYMM');
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
                  WHERE n.nspname = 'messaging' AND c.relname = v_name) THEN
    EXECUTE format(
      'CREATE TABLE messaging.%I PARTITION OF messaging.event_log FOR VALUES FROM (%L) TO (%L)',
      v_name, v_start, v_end);
  END IF;
END $$;
REVOKE ALL ON FUNCTION messaging.ensure_month_partition(timestamptz) FROM PUBLIC;

CREATE INDEX event_log_tenant_idx ON messaging.event_log (tenant_id, log_seq);
CREATE INDEX event_log_type_idx   ON messaging.event_log (event_type, log_seq);
CREATE INDEX event_log_agg_idx    ON messaging.event_log (tenant_id, aggregate_id, aggregate_seq);

-- ---------------------------------------------------------------------
-- 3. Dedup: relay retries may re-send events already appended.
-- ---------------------------------------------------------------------
CREATE TABLE messaging.event_dedup (
  event_id    uuid PRIMARY KEY,
  log_seq     bigint NOT NULL,
  inserted_at timestamptz NOT NULL DEFAULT now()
);

-- ---------------------------------------------------------------------
-- 4. Single-writer lease with a fencing epoch (§13.2: no session locks, no
--    LISTEN/NOTIFY — leaders are fenced by an epoch, not by a session).
-- ---------------------------------------------------------------------
CREATE TABLE messaging.writer_lease (
  id          int PRIMARY KEY DEFAULT 1 CHECK (id = 1),
  epoch       bigint NOT NULL DEFAULT 0,
  owner       text,
  acquired_at timestamptz,
  expires_at  timestamptz
);
INSERT INTO messaging.writer_lease (id, epoch) VALUES (1, 0);

CREATE TABLE messaging.subscription (
  consumer   text NOT NULL,
  event_type text NOT NULL,
  PRIMARY KEY (consumer, event_type)
);

-- ---------------------------------------------------------------------
-- 5. append_events: the single write path into the log.
--    * locks the lease row, so a leader that lost the lease is rejected the
--      moment it writes, even with a stale clock or memory;
--    * takes log_seq from the counter row, so values are dense;
--    * dedups by event_id.
-- ---------------------------------------------------------------------
CREATE OR REPLACE FUNCTION messaging.relay_batch(p_epoch bigint, p_events jsonb) RETURNS int LANGUAGE plpgsql SECURITY DEFINER SET search_path = messaging, public, pg_temp AS $$
DECLARE
  v_lease    messaging.writer_lease;
  v_seq      bigint;
  v_count    int := 0;
  e          jsonb;
  v_inserted int;
BEGIN
  -- FOR UPDATE serialises every would-be writer and makes fencing exact.
  SELECT * INTO v_lease FROM messaging.writer_lease WHERE id = 1 FOR UPDATE;

  IF v_lease.epoch <> p_epoch THEN
    RAISE EXCEPTION 'stale epoch % (current %)', p_epoch, v_lease.epoch
      USING ERRCODE = 'serialization_failure';
  END IF;
  IF v_lease.expires_at IS NULL OR v_lease.expires_at < now() THEN
    RAISE EXCEPTION 'writer lease expired' USING ERRCODE = 'serialization_failure';
  END IF;

  PERFORM messaging.ensure_month_partition(now());

  FOR e IN SELECT * FROM jsonb_array_elements(p_events) LOOP
    INSERT INTO messaging.event_dedup (event_id, log_seq)
    VALUES ((e->>'event_id')::uuid, 0)
    ON CONFLICT (event_id) DO NOTHING;
    GET DIAGNOSTICS v_inserted = ROW_COUNT;

    IF v_inserted = 0 THEN
      CONTINUE;  -- already appended by an earlier delivery
    END IF;

    UPDATE messaging.log_counter SET last_seq = last_seq + 1
     WHERE id = 1 RETURNING last_seq INTO v_seq;

    INSERT INTO messaging.event_log (
      log_seq, event_id, tenant_id, producer, event_type, event_version,
      aggregate_type, aggregate_id, aggregate_seq, payload, metadata,
      correlation_id, causation_id, occurred_at)
    VALUES (
      v_seq,
      (e->>'event_id')::uuid,
      (e->>'tenant_id')::uuid,
      e->>'producer',
      e->>'event_type',
      coalesce((e->>'event_version')::int, 1),
      e->>'aggregate_type',
      (e->>'aggregate_id')::uuid,
      (e->>'aggregate_seq')::bigint,
      e->'payload',
      coalesce(e->'metadata', '{}'::jsonb),
      e->>'correlation_id',
      (e->>'causation_id')::uuid,
      (e->>'occurred_at')::timestamptz);

    UPDATE messaging.event_dedup SET log_seq = v_seq WHERE event_id = (e->>'event_id')::uuid;
    v_count := v_count + 1;
  END LOOP;

  RETURN v_count;
END $$;
REVOKE ALL ON FUNCTION messaging.relay_batch(bigint, jsonb) FROM PUBLIC;

-- ---------------------------------------------------------------------
-- 6. Lease acquire/renew/release. Acquire bumps the epoch, fencing out the
--    previous leader.
-- ---------------------------------------------------------------------
CREATE OR REPLACE FUNCTION messaging.acquire_lease(p_owner text, p_ttl_seconds int DEFAULT 15) RETURNS bigint LANGUAGE plpgsql SECURITY DEFINER SET search_path = messaging, public, pg_temp AS $$
DECLARE
  v_epoch bigint;
BEGIN
  UPDATE messaging.writer_lease SET epoch = epoch + 1,
         owner = p_owner,
         acquired_at = now(),
         expires_at = now() + make_interval(secs => p_ttl_seconds)
   WHERE id = 1
     AND (expires_at IS NULL OR expires_at < now() OR owner = p_owner)
  RETURNING epoch INTO v_epoch;

  RETURN v_epoch;  -- NULL when another live leader holds the lease
END $$;
REVOKE ALL ON FUNCTION messaging.acquire_lease(text, int) FROM PUBLIC;

CREATE OR REPLACE FUNCTION messaging.renew_lease(p_epoch bigint, p_ttl_seconds int DEFAULT 15) RETURNS boolean LANGUAGE sql SECURITY DEFINER SET search_path = messaging, public, pg_temp AS $$
  WITH r AS (
    UPDATE messaging.writer_lease SET expires_at = now() + make_interval(secs => p_ttl_seconds)
     WHERE id = 1 AND epoch = p_epoch AND expires_at > now()
     RETURNING 1
  )
  SELECT EXISTS (SELECT 1 FROM r)
$$;
REVOKE ALL ON FUNCTION messaging.renew_lease(bigint, int) FROM PUBLIC;

CREATE OR REPLACE FUNCTION messaging.release_lease(p_epoch bigint) RETURNS void LANGUAGE sql SECURITY DEFINER SET search_path = messaging, public, pg_temp AS $$
  UPDATE messaging.writer_lease SET expires_at = now() WHERE id = 1 AND epoch = p_epoch
$$;
REVOKE ALL ON FUNCTION messaging.release_lease(bigint) FROM PUBLIC;

CREATE OR REPLACE FUNCTION messaging.current_epoch() RETURNS bigint LANGUAGE sql SECURITY DEFINER SET search_path = messaging, public, pg_temp AS $$
  SELECT epoch FROM messaging.writer_lease WHERE id = 1
$$;
REVOKE ALL ON FUNCTION messaging.current_epoch() FROM PUBLIC;

-- ---------------------------------------------------------------------
-- 7. Consumer read path (§12.2: EXECUTE on messaging.read_subscribed() is
--    part of every app_{schema} role's entitlement).
-- ---------------------------------------------------------------------
CREATE OR REPLACE FUNCTION messaging.read_subscribed(
  p_consumer text,
  p_after    bigint,
  p_limit    int
) RETURNS TABLE (
  log_seq bigint, event_id uuid, tenant_id uuid, producer text, event_type text,
  event_version int, aggregate_type text, aggregate_id uuid, aggregate_seq bigint,
  payload jsonb, correlation_id text, causation_id uuid, occurred_at timestamptz
) LANGUAGE sql SECURITY DEFINER SET search_path = messaging, public, pg_temp AS $$
  SELECT e.log_seq, e.event_id, e.tenant_id, e.producer, e.event_type,
         e.event_version, e.aggregate_type, e.aggregate_id, e.aggregate_seq,
         e.payload, e.correlation_id, e.causation_id, e.occurred_at
    FROM messaging.event_log e
   WHERE e.log_seq > p_after
     AND EXISTS (SELECT 1 FROM messaging.subscription s
                  WHERE s.consumer = p_consumer AND s.event_type = e.event_type)
   ORDER BY e.log_seq
   LIMIT p_limit
$$;
REVOKE ALL ON FUNCTION messaging.read_subscribed(text, bigint, int) FROM PUBLIC;

CREATE OR REPLACE FUNCTION messaging.subscribe(p_consumer text, p_event_type text) RETURNS void LANGUAGE sql SECURITY DEFINER SET search_path = messaging, public, pg_temp AS $$
  INSERT INTO messaging.subscription (consumer, event_type)
  VALUES (p_consumer, p_event_type) ON CONFLICT DO NOTHING
$$;
REVOKE ALL ON FUNCTION messaging.subscribe(text, text) FROM PUBLIC;

CREATE OR REPLACE FUNCTION messaging.max_log_seq() RETURNS bigint LANGUAGE sql SECURITY DEFINER SET search_path = messaging, public, pg_temp AS $$
  SELECT coalesce(max(log_seq), 0) FROM messaging.event_log
$$;
REVOKE ALL ON FUNCTION messaging.max_log_seq() FROM PUBLIC;

-- Metrics probe. Builds SQL from a caller-supplied schema name; format('%I')
-- quotes it, and 0009's identifier guard stops a caller measuring schemas it
-- could not otherwise read. The guard is preserved verbatim.
CREATE OR REPLACE FUNCTION messaging.outbox_unpublished_age(p_schema text) RETURNS interval LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE
  v_age interval;
BEGIN
  IF p_schema IS NULL OR p_schema !~ '^[a-z][a-z0-9_]*$' THEN
    RAISE EXCEPTION 'invalid schema name: %', p_schema
      USING ERRCODE = 'invalid_schema_name';
  END IF;

  EXECUTE format(
    'SELECT max(now() - occurred_at) FROM %I.outbox WHERE published_at IS NULL', p_schema)
    INTO v_age;
  RETURN coalesce(v_age, interval '0');
END
$$;
REVOKE ALL ON FUNCTION messaging.outbox_unpublished_age(text) FROM PUBLIC;

-- ---------------------------------------------------------------------
-- 8. Privileges: the log is relay-owned; no app role touches the tables.
-- ---------------------------------------------------------------------
REVOKE ALL ON messaging.event_log   FROM PUBLIC;
REVOKE ALL ON messaging.log_counter FROM PUBLIC;
REVOKE ALL ON messaging.event_dedup FROM PUBLIC;
REVOKE ALL ON messaging.writer_lease FROM PUBLIC;
REVOKE ALL ON messaging.subscription FROM PUBLIC;

GRANT SELECT, INSERT ON messaging.event_log    TO migrator;
GRANT SELECT, INSERT ON messaging.log_counter  TO migrator;
GRANT SELECT, INSERT, UPDATE ON messaging.event_dedup  TO migrator;
GRANT SELECT, UPDATE ON messaging.writer_lease TO migrator;
GRANT SELECT, INSERT ON messaging.subscription TO migrator;

GRANT EXECUTE ON FUNCTION messaging.relay_batch(bigint, jsonb)   TO app_relay;
GRANT EXECUTE ON FUNCTION messaging.acquire_lease(text, int)     TO app_relay;
GRANT EXECUTE ON FUNCTION messaging.renew_lease(bigint, int)     TO app_relay;
GRANT EXECUTE ON FUNCTION messaging.release_lease(bigint)        TO app_relay;
GRANT EXECUTE ON FUNCTION messaging.max_log_seq()                TO app_relay;
GRANT EXECUTE ON FUNCTION messaging.outbox_unpublished_age(text) TO app_relay;
GRANT EXECUTE ON FUNCTION messaging.subscribe(text, text)        TO app_relay;
GRANT EXECUTE ON FUNCTION messaging.ensure_month_partition(timestamptz) TO migrator;

-- §12.2: every app_{schema} role reads through read_subscribed() only.
DO $$
DECLARE
  s text;
BEGIN
  FOREACH s IN ARRAY ARRAY[
    'identity', 'tenancy', 'academic', 'cohort', 'facilities', 'attendance',
    'qbank', 'exam', 'aigrading', 'integrity', 'payment', 'conversation',
    'files', 'notification', 'reporting', 'kernel'
  ]
  LOOP
    EXECUTE format(
      'GRANT EXECUTE ON FUNCTION messaging.read_subscribed(text, bigint, int) TO %I',
      'app_' || s);
    EXECUTE format('GRANT EXECUTE ON FUNCTION messaging.subscribe(text, text) TO %I', 'app_' || s);
  END LOOP;
END $$;

-- ---------------------------------------------------------------------
-- 9. Seed partitions, then assert.
-- ---------------------------------------------------------------------
SELECT messaging.ensure_month_partition(now());
SELECT messaging.ensure_month_partition(now() + interval '1 month');

DO $$
DECLARE
  n int;
BEGIN
  SELECT count(*) INTO n
    FROM pg_proc p JOIN pg_namespace s ON s.oid = p.pronamespace
   WHERE s.nspname = 'messaging' AND p.prosecdef
     AND NOT EXISTS (
       SELECT 1 FROM unnest(coalesce(p.proconfig, ARRAY[]::text[])) c
        WHERE c LIKE 'search_path=%pg_temp'
     );
  IF n > 0 THEN
    RAISE EXCEPTION '% messaging definer function(s) without a pinned pg_temp path', n;
  END IF;

  -- No project function may be executable by PUBLIC (§12.2).
  SELECT count(*) INTO n
    FROM pg_proc p JOIN pg_namespace s ON s.oid = p.pronamespace
   WHERE s.nspname = 'messaging' AND has_function_privilege('public', p.oid, 'EXECUTE');
  IF n > 0 THEN
    RAISE EXCEPTION '% messaging function(s) still executable by PUBLIC', n;
  END IF;

  RAISE NOTICE 'platform messaging: log, lease and read path installed';
END $$;
