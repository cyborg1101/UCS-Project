-- =====================================================================
-- V202612291000__expand_kernel_consumer
-- PF-T13 / ums-messaging part B (plan 5.11.3, 6.1.2; SAD v3.2 17.4, 17.5,
-- 12.2, 12.3, 12.5; DEC-PF-04; legacy K-09 oracle).
--
-- EXECUTOR: `migrator`.
-- Renders the consumer SQL template fragment for the Kernel schema: inbox,
-- consumer_offset, dead_letter, parked_event (FORCE RLS + tenant policy +
-- owner_all policy for owner_kernel), the consumer_* SECURITY DEFINER
-- functions (EXECUTE to app_kernel), the dlq_*() operator functions (EXECUTE
-- to ops_operator only; dlq_skip/dlq_replay_aggregate stay owned by migrator
-- because they append to the audit chain) and kernel.purge_dead_letter
-- (EXECUTE to app_relay only).
-- =====================================================================
-- kernel consumer state and DLQ functions (PF-T13, plan 5.11.3; SAD v3.2
-- 17.4, 17.5, 12.2, 12.3, 12.5; legacy K-09 oracle).
--
-- SQL template fragment for a module schema. `kernel`, `app_kernel` and
-- `owner_kernel` are replaced by the generator (`cargo xtask new-module`,
-- PF-T19) or by `ums_messaging::consumer_sql` for the Kernel copy.
--
-- Consumer state is cross-tenant by nature (a cursor spans every tenant's
-- events and is read before an event's tenant is known), so the consumer
-- functions are SECURITY DEFINER owned by `owner_kernel` and admitted by its
-- `owner_all` policy; `app_kernel` receives EXECUTE only (except SELECT on
-- dead_letter under FORCE RLS for operator-facing reads, legacy K09-T11).
--
-- The consumer_* functions take p_tenant_id from the caller because the cursor
-- is cross-tenant by design: `ums-messaging` Consumer passes the Envelope
-- tenant and re-scopes the batch transaction to it, so a forged write is
-- rejected by the tenant policy WITH CHECK (MSG-T04).
SET LOCAL lock_timeout = '2s';

CREATE TABLE kernel.inbox (
  consumer      text NOT NULL,
  event_id      uuid NOT NULL,
  tenant_id     uuid NOT NULL,
  aggregate_id  uuid,
  aggregate_seq bigint,
  processed_at  timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (consumer, event_id)
);
CREATE INDEX inbox_tenant_idx ON kernel.inbox (tenant_id, processed_at DESC);
ALTER TABLE kernel.inbox ENABLE ROW LEVEL SECURITY;
ALTER TABLE kernel.inbox FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON kernel.inbox
  USING (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid))
  WITH CHECK (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid));
CREATE POLICY owner_all ON kernel.inbox
  TO owner_kernel
  USING (true)
  WITH CHECK (true);
ALTER TABLE kernel.inbox OWNER TO owner_kernel;

CREATE TABLE kernel.consumer_offset (
  consumer   text PRIMARY KEY,
  tenant_id  uuid,
  log_seq    bigint NOT NULL DEFAULT 0,
  updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX consumer_offset_tenant_idx ON kernel.consumer_offset (tenant_id);
ALTER TABLE kernel.consumer_offset ENABLE ROW LEVEL SECURITY;
ALTER TABLE kernel.consumer_offset FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON kernel.consumer_offset
  USING (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid))
  WITH CHECK (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid));
CREATE POLICY owner_all ON kernel.consumer_offset
  TO owner_kernel
  USING (true)
  WITH CHECK (true);
ALTER TABLE kernel.consumer_offset OWNER TO owner_kernel;

CREATE TABLE kernel.dead_letter (
  id             uuid PRIMARY KEY,
  consumer       text NOT NULL,
  event_id       uuid NOT NULL,
  tenant_id      uuid NOT NULL,
  aggregate_id   uuid,
  aggregate_seq  bigint,
  payload        jsonb,
  error          text NOT NULL,
  attempts       int NOT NULL DEFAULT 0,
  log_seq        bigint,
  skipped_reason text,
  -- True once no automatic retry is possible (the attempt budget is spent or
  -- the handler failed non-retryably); the event waits for an operator.
  exhausted      boolean NOT NULL DEFAULT false,
  resolved_at    timestamptz,
  created_at     timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT dlq_unique UNIQUE (consumer, event_id)
);
CREATE INDEX dead_letter_tenant_idx ON kernel.dead_letter (tenant_id, created_at DESC);
CREATE INDEX dead_letter_aggregate_idx ON kernel.dead_letter (tenant_id, aggregate_id);
ALTER TABLE kernel.dead_letter ENABLE ROW LEVEL SECURITY;
ALTER TABLE kernel.dead_letter FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON kernel.dead_letter
  USING (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid))
  WITH CHECK (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid));
CREATE POLICY owner_all ON kernel.dead_letter
  TO owner_kernel
  USING (true)
  WITH CHECK (true);
ALTER TABLE kernel.dead_letter OWNER TO owner_kernel;

CREATE TABLE kernel.parked_event (
  consumer      text NOT NULL,
  event_id      uuid NOT NULL,
  tenant_id     uuid NOT NULL,
  aggregate_id  uuid NOT NULL,
  aggregate_seq bigint NOT NULL,
  expected_seq  bigint NOT NULL,
  log_seq       bigint NOT NULL,
  parked_at     timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (consumer, event_id)
);
CREATE INDEX parked_event_tenant_idx ON kernel.parked_event (tenant_id, parked_at);
CREATE INDEX parked_event_agg_idx ON kernel.parked_event (consumer, aggregate_id, aggregate_seq);
ALTER TABLE kernel.parked_event ENABLE ROW LEVEL SECURITY;
ALTER TABLE kernel.parked_event FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON kernel.parked_event
  USING (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid))
  WITH CHECK (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid));
CREATE POLICY owner_all ON kernel.parked_event
  TO owner_kernel
  USING (true)
  WITH CHECK (true);
ALTER TABLE kernel.parked_event OWNER TO owner_kernel;

REVOKE ALL ON kernel.inbox FROM PUBLIC;
REVOKE ALL ON kernel.consumer_offset FROM PUBLIC;
REVOKE ALL ON kernel.dead_letter FROM PUBLIC;
REVOKE ALL ON kernel.parked_event FROM PUBLIC;
-- Least privilege: inbox, consumer_offset and parked_event are reachable only
-- through the SECURITY DEFINER functions below. dead_letter also grants SELECT
-- to the module role under FORCE RLS (tenant-scoped read, legacy K09-T11).
GRANT SELECT ON kernel.dead_letter TO app_kernel;

-- ---------------------------------------------------------------------
-- Consumer cursor and state (cross-tenant; owned by owner_kernel).
-- ---------------------------------------------------------------------
CREATE FUNCTION kernel.consumer_cursor(p_consumer text)
RETURNS bigint LANGUAGE sql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
  SELECT coalesce((SELECT log_seq FROM kernel.consumer_offset WHERE consumer = p_consumer), 0)
$$;
ALTER FUNCTION kernel.consumer_cursor(text) OWNER TO owner_kernel;
REVOKE ALL ON FUNCTION kernel.consumer_cursor(text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kernel.consumer_cursor(text) TO app_kernel;

CREATE FUNCTION kernel.consumer_ensure(p_consumer text, p_start_seq bigint DEFAULT 0)
RETURNS void LANGUAGE sql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
  INSERT INTO kernel.consumer_offset (consumer, log_seq) VALUES (p_consumer, p_start_seq)
  ON CONFLICT (consumer) DO NOTHING
$$;
ALTER FUNCTION kernel.consumer_ensure(text, bigint) OWNER TO owner_kernel;
REVOKE ALL ON FUNCTION kernel.consumer_ensure(text, bigint) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kernel.consumer_ensure(text, bigint) TO app_kernel;

CREATE FUNCTION kernel.consumer_advance(p_consumer text, p_log_seq bigint)
RETURNS void LANGUAGE sql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
  UPDATE kernel.consumer_offset SET log_seq = p_log_seq, updated_at = now()
   WHERE consumer = p_consumer AND log_seq < p_log_seq
$$;
ALTER FUNCTION kernel.consumer_advance(text, bigint) OWNER TO owner_kernel;
REVOKE ALL ON FUNCTION kernel.consumer_advance(text, bigint) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kernel.consumer_advance(text, bigint) TO app_kernel;

CREATE FUNCTION kernel.consumer_rewind(p_consumer text, p_log_seq bigint)
RETURNS void LANGUAGE sql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
  UPDATE kernel.consumer_offset SET log_seq = p_log_seq, updated_at = now()
   WHERE consumer = p_consumer
$$;
ALTER FUNCTION kernel.consumer_rewind(text, bigint) OWNER TO owner_kernel;
REVOKE ALL ON FUNCTION kernel.consumer_rewind(text, bigint) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kernel.consumer_rewind(text, bigint) TO app_kernel;

CREATE FUNCTION kernel.consumer_applied_seq(p_consumer text, p_aggregate_id uuid)
RETURNS bigint LANGUAGE sql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
  SELECT max(aggregate_seq) FROM kernel.inbox
   WHERE consumer = p_consumer AND aggregate_id = p_aggregate_id
$$;
ALTER FUNCTION kernel.consumer_applied_seq(text, uuid) OWNER TO owner_kernel;
REVOKE ALL ON FUNCTION kernel.consumer_applied_seq(text, uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kernel.consumer_applied_seq(text, uuid) TO app_kernel;

CREATE FUNCTION kernel.consumer_seen(p_consumer text, p_event_id uuid)
RETURNS boolean LANGUAGE sql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
  SELECT EXISTS (SELECT 1 FROM kernel.inbox
                  WHERE consumer = p_consumer AND event_id = p_event_id)
$$;
ALTER FUNCTION kernel.consumer_seen(text, uuid) OWNER TO owner_kernel;
REVOKE ALL ON FUNCTION kernel.consumer_seen(text, uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kernel.consumer_seen(text, uuid) TO app_kernel;

CREATE FUNCTION kernel.consumer_record(
  p_consumer      text,
  p_event_id      uuid,
  p_tenant_id     uuid,
  p_aggregate_id  uuid,
  p_aggregate_seq bigint,
  p_log_seq       bigint
) RETURNS boolean LANGUAGE plpgsql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
BEGIN
  INSERT INTO kernel.inbox (consumer, event_id, tenant_id, aggregate_id, aggregate_seq)
  VALUES (p_consumer, p_event_id, p_tenant_id, p_aggregate_id, p_aggregate_seq)
  ON CONFLICT (consumer, event_id) DO NOTHING;

  UPDATE kernel.consumer_offset SET log_seq = p_log_seq, updated_at = now()
   WHERE consumer = p_consumer AND log_seq < p_log_seq;
  RETURN TRUE;
END $$;
ALTER FUNCTION kernel.consumer_record(text, uuid, uuid, uuid, bigint, bigint) OWNER TO owner_kernel;
REVOKE ALL ON FUNCTION kernel.consumer_record(text, uuid, uuid, uuid, bigint, bigint) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kernel.consumer_record(text, uuid, uuid, uuid, bigint, bigint) TO app_kernel;

CREATE FUNCTION kernel.consumer_park(
  p_consumer      text,
  p_event_id      uuid,
  p_tenant_id     uuid,
  p_aggregate_id  uuid,
  p_aggregate_seq bigint,
  p_expected_seq  bigint,
  p_log_seq       bigint
) RETURNS void LANGUAGE sql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
  INSERT INTO kernel.parked_event
    (consumer, event_id, tenant_id, aggregate_id, aggregate_seq, expected_seq, log_seq)
  VALUES (p_consumer, p_event_id, p_tenant_id, p_aggregate_id, p_aggregate_seq, p_expected_seq, p_log_seq)
  ON CONFLICT (consumer, event_id) DO NOTHING
$$;
ALTER FUNCTION kernel.consumer_park(text, uuid, uuid, uuid, bigint, bigint, bigint) OWNER TO owner_kernel;
REVOKE ALL ON FUNCTION kernel.consumer_park(text, uuid, uuid, uuid, bigint, bigint, bigint) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kernel.consumer_park(text, uuid, uuid, uuid, bigint, bigint, bigint) TO app_kernel;

CREATE FUNCTION kernel.consumer_is_parked(p_consumer text, p_event_id uuid)
RETURNS boolean LANGUAGE sql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
  SELECT EXISTS (SELECT 1 FROM kernel.parked_event
                  WHERE consumer = p_consumer AND event_id = p_event_id)
$$;
ALTER FUNCTION kernel.consumer_is_parked(text, uuid) OWNER TO owner_kernel;
REVOKE ALL ON FUNCTION kernel.consumer_is_parked(text, uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kernel.consumer_is_parked(text, uuid) TO app_kernel;

CREATE FUNCTION kernel.consumer_is_dead(p_consumer text, p_event_id uuid, p_max_attempts int)
RETURNS boolean LANGUAGE sql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
  SELECT EXISTS (SELECT 1 FROM kernel.dead_letter
                  WHERE consumer = p_consumer
                    AND event_id = p_event_id
                    AND (attempts >= p_max_attempts
                         OR skipped_reason IS NOT NULL
                         OR exhausted))
$$;
ALTER FUNCTION kernel.consumer_is_dead(text, uuid, int) OWNER TO owner_kernel;
REVOKE ALL ON FUNCTION kernel.consumer_is_dead(text, uuid, int) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kernel.consumer_is_dead(text, uuid, int) TO app_kernel;

CREATE FUNCTION kernel.consumer_release_followers(
  p_consumer text, p_aggregate_id uuid, p_after_seq bigint
) RETURNS bigint LANGUAGE plpgsql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
DECLARE
  v_min bigint;
BEGIN
  SELECT min(log_seq) INTO v_min FROM kernel.parked_event
   WHERE consumer = p_consumer AND aggregate_id = p_aggregate_id AND aggregate_seq > p_after_seq;

  IF v_min IS NULL THEN
    RETURN NULL;
  END IF;

  DELETE FROM kernel.parked_event
   WHERE consumer = p_consumer AND aggregate_id = p_aggregate_id AND aggregate_seq > p_after_seq;

  RETURN v_min;
END $$;
ALTER FUNCTION kernel.consumer_release_followers(text, uuid, bigint) OWNER TO owner_kernel;
REVOKE ALL ON FUNCTION kernel.consumer_release_followers(text, uuid, bigint) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kernel.consumer_release_followers(text, uuid, bigint) TO app_kernel;

CREATE FUNCTION kernel.consumer_dead_letter(
  p_consumer      text,
  p_event_id      uuid,
  p_tenant_id     uuid,
  p_aggregate_id  uuid,
  p_aggregate_seq bigint,
  p_payload       jsonb,
  p_error         text,
  p_log_seq       bigint,
  p_exhausted     boolean DEFAULT false
) RETURNS int LANGUAGE plpgsql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
DECLARE
  v_attempts int;
BEGIN
  INSERT INTO kernel.dead_letter
    (id, consumer, event_id, tenant_id, aggregate_id, aggregate_seq,
     payload, error, attempts, log_seq, exhausted)
  VALUES (gen_random_uuid(), p_consumer, p_event_id, p_tenant_id, p_aggregate_id,
          p_aggregate_seq, p_payload, p_error, 1, p_log_seq, p_exhausted)
  ON CONFLICT (consumer, event_id)
  DO UPDATE SET attempts = kernel.dead_letter.attempts + 1,
                error = p_error, log_seq = p_log_seq,
                exhausted = kernel.dead_letter.exhausted OR p_exhausted
  RETURNING attempts INTO v_attempts;
  RETURN v_attempts;
END $$;
ALTER FUNCTION kernel.consumer_dead_letter(text, uuid, uuid, uuid, bigint, jsonb, text, bigint, boolean) OWNER TO owner_kernel;
REVOKE ALL ON FUNCTION kernel.consumer_dead_letter(text, uuid, uuid, uuid, bigint, jsonb, text, bigint, boolean) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kernel.consumer_dead_letter(text, uuid, uuid, uuid, bigint, jsonb, text, bigint, boolean) TO app_kernel;

CREATE FUNCTION kernel.consumer_inbox_count(p_consumer text)
RETURNS bigint LANGUAGE sql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
  SELECT count(*) FROM kernel.inbox WHERE consumer = p_consumer
$$;
ALTER FUNCTION kernel.consumer_inbox_count(text) OWNER TO owner_kernel;
REVOKE ALL ON FUNCTION kernel.consumer_inbox_count(text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kernel.consumer_inbox_count(text) TO app_kernel;

CREATE FUNCTION kernel.parked_for_consumer(p_consumer text)
RETURNS TABLE (
  consumer text, aggregate_id uuid, aggregate_seq bigint, expected_seq bigint,
  parked_at timestamptz, age_seconds numeric
) LANGUAGE sql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
  SELECT p.consumer, p.aggregate_id, p.aggregate_seq, p.expected_seq, p.parked_at,
         extract(epoch FROM now() - p.parked_at) AS age_seconds
    FROM kernel.parked_event p
   WHERE p.consumer = p_consumer
   ORDER BY p.parked_at
$$;
ALTER FUNCTION kernel.parked_for_consumer(text) OWNER TO owner_kernel;
REVOKE ALL ON FUNCTION kernel.parked_for_consumer(text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kernel.parked_for_consumer(text) TO app_kernel;

-- ---------------------------------------------------------------------
-- DLQ operator surface (SAD 12.2: ops_operator holds EXECUTE on
-- kernel.dlq_*() only). dlq_skip and dlq_replay_aggregate stay owned by
-- migrator (the migration executor) because they append to the audit chain
-- with audit.append in the same transaction; dlq_list is read-only.
-- ---------------------------------------------------------------------
CREATE FUNCTION kernel.dlq_list(p_consumer text)
RETURNS TABLE (
  id uuid, event_id uuid, tenant_id uuid, aggregate_id uuid, aggregate_seq bigint,
  attempts int, log_seq bigint, error text, skipped_reason text, created_at timestamptz
) LANGUAGE sql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
  SELECT d.id, d.event_id, d.tenant_id, d.aggregate_id, d.aggregate_seq,
         d.attempts, d.log_seq, d.error, d.skipped_reason, d.created_at
    FROM kernel.dead_letter d
   WHERE d.consumer = p_consumer
   ORDER BY d.created_at
$$;
REVOKE ALL ON FUNCTION kernel.dlq_list(text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kernel.dlq_list(text) TO ops_operator;
-- dlq_list is read-only and needs neither migrator nor audit privileges: it is
-- owned by the schema owner (which already reads dead_letter through owner_all).
ALTER FUNCTION kernel.dlq_list(text) OWNER TO owner_kernel;

CREATE FUNCTION kernel.dlq_skip(p_id uuid, p_reason text)
RETURNS void LANGUAGE plpgsql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
DECLARE
  v_tenant   uuid;
  v_consumer text;
BEGIN
  IF p_reason IS NULL OR length(btrim(p_reason)) = 0 THEN
    RAISE EXCEPTION 'dlq_skip requires a reason';
  END IF;
  SELECT consumer INTO v_consumer FROM kernel.dead_letter WHERE id = p_id;
  IF NOT FOUND THEN
    RAISE EXCEPTION 'dead_letter % not found', p_id;
  END IF;
  -- Same transaction lock key as the consumer batch (D-01): the poll and the
  -- operator never interleave on one consumer's rows.
  PERFORM pg_advisory_xact_lock(hashtextextended('kernel.consumer.' || v_consumer, 0));
  SELECT tenant_id INTO v_tenant FROM kernel.dead_letter WHERE id = p_id FOR UPDATE;
  IF NOT FOUND THEN
    RAISE EXCEPTION 'dead_letter % not found', p_id;
  END IF;
  PERFORM set_config('app.tenant_id', v_tenant::text, true);
  UPDATE kernel.dead_letter SET skipped_reason = p_reason, resolved_at = now()
   WHERE id = p_id;
  PERFORM audit.append('MESSAGING.DLQ_SKIP', 'dead_letter', p_id, NULL,
                       jsonb_build_object('reason', p_reason), 'ops_operator');
END $$;
REVOKE ALL ON FUNCTION kernel.dlq_skip(uuid, text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kernel.dlq_skip(uuid, text) TO ops_operator;

CREATE FUNCTION kernel.dlq_replay_aggregate(p_consumer text, p_aggregate_id uuid)
RETURNS int LANGUAGE plpgsql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
DECLARE
  v_min_log bigint;
  v_tenant  uuid;
  v_tenants int;
  v_count   int;
BEGIN
  -- Serialise with the consumer batch that holds the same transaction lock
  -- (D-01): a poll that read the event before the rewind must not advance the
  -- cursor past it after the replay commits, and the rewind must not be
  -- overwritten by an in-flight batch.
  PERFORM pg_advisory_xact_lock(hashtextextended('kernel.consumer.' || p_consumer, 0));

  SELECT count(DISTINCT tenant_id) INTO v_tenants
    FROM kernel.dead_letter
   WHERE consumer = p_consumer AND aggregate_id = p_aggregate_id AND skipped_reason IS NULL;
  IF v_tenants = 0 THEN
    RETURN 0;
  END IF;
  -- Replay is per aggregate; rows of one aggregate must belong to one tenant
  -- so the rewound cursor, the cleared rows and the audit entry agree.
  IF v_tenants > 1 THEN
    RAISE EXCEPTION 'dlq_replay_aggregate: aggregate % has dead letters in % tenants',
      p_aggregate_id, v_tenants;
  END IF;

  SELECT tenant_id, min(log_seq) INTO v_tenant, v_min_log
    FROM kernel.dead_letter
   WHERE consumer = p_consumer AND aggregate_id = p_aggregate_id AND skipped_reason IS NULL
   GROUP BY tenant_id;
  IF v_min_log IS NULL THEN
    RETURN 0;
  END IF;

  PERFORM set_config('app.tenant_id', v_tenant::text, true);

  WITH cleared AS (
    DELETE FROM kernel.dead_letter
     WHERE consumer = p_consumer AND aggregate_id = p_aggregate_id
       AND skipped_reason IS NULL AND tenant_id = v_tenant
     RETURNING 1
  )
  SELECT count(*)::int INTO v_count FROM cleared;

  UPDATE kernel.consumer_offset SET log_seq = v_min_log - 1, updated_at = now()
   WHERE consumer = p_consumer AND log_seq >= v_min_log;

  DELETE FROM kernel.parked_event
   WHERE consumer = p_consumer AND aggregate_id = p_aggregate_id
     AND tenant_id = v_tenant;

  PERFORM audit.append('MESSAGING.DLQ_REPLAY', 'aggregate', p_aggregate_id, NULL,
                       jsonb_build_object('consumer', p_consumer, 'replayed', v_count),
                       'ops_operator');
  RETURN v_count;
END $$;
REVOKE ALL ON FUNCTION kernel.dlq_replay_aggregate(text, uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kernel.dlq_replay_aggregate(text, uuid) TO ops_operator;

-- ---------------------------------------------------------------------
-- Retention (SAD 12.5): resolved dead_letter rows older than 90 days are
-- deleted by the relay role through messaging.purge_dead_letter(); unresolved
-- rows (resolved_at IS NULL) are never deleted.
-- ---------------------------------------------------------------------
CREATE FUNCTION kernel.purge_dead_letter(p_now timestamptz, p_batch int)
RETURNS int LANGUAGE plpgsql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
DECLARE
  v_deleted int;
BEGIN
  WITH doomed AS (
    SELECT id FROM kernel.dead_letter
     WHERE resolved_at IS NOT NULL
       AND resolved_at < p_now - interval '90 days'
     ORDER BY resolved_at
     LIMIT greatest(p_batch, 0)
     FOR UPDATE SKIP LOCKED
  ), deleted AS (
    DELETE FROM kernel.dead_letter d
     USING doomed x
     WHERE d.id = x.id
    RETURNING 1
  )
  SELECT count(*)::int INTO v_deleted FROM deleted;
  RETURN v_deleted;
END $$;
ALTER FUNCTION kernel.purge_dead_letter(timestamptz, int) OWNER TO owner_kernel;
REVOKE ALL ON FUNCTION kernel.purge_dead_letter(timestamptz, int) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kernel.purge_dead_letter(timestamptz, int) TO app_relay;

-- migrator keeps schema control for later corrective migrations.
GRANT ALL ON ALL TABLES IN SCHEMA kernel TO migrator;
GRANT ALL ON ALL FUNCTIONS IN SCHEMA kernel TO migrator;

DO $$
DECLARE
  n int;
BEGIN
  SELECT count(*) INTO n
    FROM pg_class c JOIN pg_namespace s ON s.oid = c.relnamespace
   WHERE s.nspname = 'kernel'
     AND c.relname IN ('inbox', 'consumer_offset', 'dead_letter', 'parked_event')
     AND (NOT c.relrowsecurity OR NOT c.relforcerowsecurity);
  IF n > 0 THEN
    RAISE EXCEPTION '% kernel consumer table(s) without ENABLE+FORCE RLS (12.2)', n;
  END IF;

  SELECT count(*) INTO n
    FROM pg_proc p JOIN pg_namespace s ON s.oid = p.pronamespace
   WHERE s.nspname = 'kernel' AND p.prosecdef
     AND NOT EXISTS (
       SELECT 1 FROM unnest(coalesce(p.proconfig, ARRAY[]::text[])) c
        WHERE c LIKE 'search_path=%pg_temp'
     );
  IF n > 0 THEN
    RAISE EXCEPTION '% kernel definer function(s) without a pinned pg_temp path', n;
  END IF;

  SELECT count(*) INTO n
    FROM pg_proc p JOIN pg_namespace s ON s.oid = p.pronamespace
   WHERE s.nspname = 'kernel' AND p.proname LIKE 'dlq_%'
     AND has_function_privilege('public', p.oid, 'EXECUTE');
  IF n > 0 THEN
    RAISE EXCEPTION '% kernel dlq function(s) executable by PUBLIC', n;
  END IF;

  IF NOT has_function_privilege('ops_operator', 'kernel.dlq_list(text)', 'EXECUTE')
     OR NOT has_function_privilege('ops_operator', 'kernel.dlq_skip(uuid, text)', 'EXECUTE')
     OR NOT has_function_privilege('ops_operator', 'kernel.dlq_replay_aggregate(text, uuid)', 'EXECUTE') THEN
    RAISE EXCEPTION 'ops_operator lacks EXECUTE on the kernel dlq functions (12.2)';
  END IF;

  IF NOT has_function_privilege('app_relay', 'kernel.purge_dead_letter(timestamptz, int)', 'EXECUTE') THEN
    RAISE EXCEPTION 'app_relay lacks EXECUTE on kernel.purge_dead_letter';
  END IF;

  RAISE NOTICE 'kernel consumer: inbox, consumer_offset, dead_letter, parked_event and dlq functions installed';
END $$;