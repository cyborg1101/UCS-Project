-- =====================================================================
-- V202612261000__expand_messaging_retention
-- SAD v3.2 §12.5 retention windows; plan §5.11.2 step 4 (`MSG-T08`).
--
-- EXECUTOR: `migrator`.
--
-- Adds the SECURITY DEFINER purge functions needed by `ums-messaging`
-- `purge_retention` (none existed in V202612061030):
--   * messaging.purge_event_dedup(p_now, p_batch)  - event_dedup older than 30 days
--   * messaging.purge_event_log(p_now, p_batch)    - event_log older than 90 days
--   * messaging.purge_outbox(p_schema, p_now, p_batch) - sent rows older than 7 days
--     in a module schema's outbox (skipped when the schema has no outbox table);
--     unsent rows are never deleted.
-- All are granted to `app_relay` (EXECUTE only, SAD §12.2).
-- =====================================================================

SET LOCAL lock_timeout = '2s';

-- ---------------------------------------------------------------------
-- 1. event_dedup: keep 30 days.
-- ---------------------------------------------------------------------
CREATE OR REPLACE FUNCTION messaging.purge_event_dedup(p_now timestamptz, p_batch int)
RETURNS int LANGUAGE plpgsql SECURITY DEFINER SET search_path = messaging, public, pg_temp AS $$
DECLARE
  v_deleted int;
BEGIN
  WITH doomed AS (
    SELECT event_id FROM messaging.event_dedup
     WHERE inserted_at < p_now - interval '30 days'
     ORDER BY inserted_at
     LIMIT greatest(p_batch, 0)
     FOR UPDATE SKIP LOCKED
  ), deleted AS (
    DELETE FROM messaging.event_dedup d
     USING doomed x
     WHERE d.event_id = x.event_id
    RETURNING 1
  )
  SELECT count(*)::int INTO v_deleted FROM deleted;
  RETURN v_deleted;
END $$;
REVOKE ALL ON FUNCTION messaging.purge_event_dedup(timestamptz, int) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION messaging.purge_event_dedup(timestamptz, int) TO app_relay;

-- ---------------------------------------------------------------------
-- 2. event_log: keep 90 days (archival is P6/P5 operations).
-- ---------------------------------------------------------------------
CREATE OR REPLACE FUNCTION messaging.purge_event_log(p_now timestamptz, p_batch int)
RETURNS int LANGUAGE plpgsql SECURITY DEFINER SET search_path = messaging, public, pg_temp AS $$
DECLARE
  v_deleted int;
BEGIN
  WITH doomed AS (
    SELECT recorded_at, log_seq FROM messaging.event_log
     WHERE recorded_at < p_now - interval '90 days'
     ORDER BY recorded_at
     LIMIT greatest(p_batch, 0)
     FOR UPDATE SKIP LOCKED
  ), deleted AS (
    DELETE FROM messaging.event_log e
     USING doomed x
     WHERE e.recorded_at = x.recorded_at AND e.log_seq = x.log_seq
    RETURNING 1
  )
  SELECT count(*)::int INTO v_deleted FROM deleted;
  RETURN v_deleted;
END $$;
REVOKE ALL ON FUNCTION messaging.purge_event_log(timestamptz, int) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION messaging.purge_event_log(timestamptz, int) TO app_relay;

-- ---------------------------------------------------------------------
-- 3. Module outbox: sent rows only, older than 7 days. The schema name is
--    checked against the sixteen module schemas and quoted with %I; a schema
--    without an outbox table is skipped (returns 0).
-- ---------------------------------------------------------------------
CREATE OR REPLACE FUNCTION messaging.purge_outbox(p_schema text, p_now timestamptz, p_batch int)
RETURNS int LANGUAGE plpgsql SECURITY DEFINER SET search_path = messaging, public, pg_temp AS $$
DECLARE
  v_deleted int := 0;
BEGIN
  IF p_schema IS NULL OR p_schema NOT IN (
    'identity', 'tenancy', 'academic', 'cohort', 'facilities', 'attendance',
    'qbank', 'exam', 'aigrading', 'integrity', 'payment', 'conversation',
    'files', 'notification', 'reporting', 'kernel'
  ) THEN
    RAISE EXCEPTION 'invalid module schema: %', p_schema
      USING ERRCODE = 'invalid_schema_name';
  END IF;

  IF to_regclass(format('%I.outbox', p_schema)) IS NULL THEN
    RETURN 0;
  END IF;

  EXECUTE format(
    'WITH doomed AS (
       SELECT id FROM %I.outbox
        WHERE published_at IS NOT NULL
          AND published_at < $1 - interval ''7 days''
        ORDER BY published_at
        LIMIT greatest($2, 0)
        FOR UPDATE SKIP LOCKED
     ), deleted AS (
       DELETE FROM %I.outbox o
        USING doomed d
        WHERE o.id = d.id
       RETURNING 1
     )
     SELECT count(*)::int FROM deleted', p_schema, p_schema)
    INTO v_deleted
    USING p_now, p_batch;
  RETURN coalesce(v_deleted, 0);
END $$;
REVOKE ALL ON FUNCTION messaging.purge_outbox(text, timestamptz, int) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION messaging.purge_outbox(text, timestamptz, int) TO app_relay;

-- ---------------------------------------------------------------------
-- 4. Assertion: pinned search_path and no PUBLIC execute on the new
--    functions.
-- ---------------------------------------------------------------------
DO $$
DECLARE
  n int;
BEGIN
  SELECT count(*) INTO n
    FROM pg_proc p JOIN pg_namespace s ON s.oid = p.pronamespace
   WHERE s.nspname = 'messaging' AND p.proname LIKE 'purge_%'
     AND p.prosecdef
     AND NOT EXISTS (
       SELECT 1 FROM unnest(coalesce(p.proconfig, ARRAY[]::text[])) c
        WHERE c LIKE 'search_path=%pg_temp'
     );
  IF n > 0 THEN
    RAISE EXCEPTION '% messaging purge function(s) without a pinned pg_temp path', n;
  END IF;

  SELECT count(*) INTO n
    FROM pg_proc p JOIN pg_namespace s ON s.oid = p.pronamespace
   WHERE s.nspname = 'messaging' AND p.proname LIKE 'purge_%'
     AND has_function_privilege('public', p.oid, 'EXECUTE');
  IF n > 0 THEN
    RAISE EXCEPTION '% messaging purge function(s) still executable by PUBLIC', n;
  END IF;

  RAISE NOTICE 'messaging retention: purge functions installed';
END $$;
