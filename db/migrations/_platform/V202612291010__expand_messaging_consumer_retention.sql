-- =====================================================================
-- V202612291010__expand_messaging_consumer_retention
-- SAD v3.2 §12.5; plan §5.11.2 step 4 / §5.11.3 (`MSG-T08`, PF-T13 part B,
-- resolves `ISSUE-MSG-01`).
--
-- EXECUTOR: `migrator`.
--
-- Adds `messaging.purge_dead_letter(p_schema, p_now, p_batch)`: deletes
-- resolved `{schema}.dead_letter` rows (resolved_at set by dlq_skip) that are
-- older than 90 days; unresolved rows are never deleted. The schema name is
-- checked against the sixteen module schemas, quoted with %I, and a schema
-- without a dead_letter table is skipped (returns 0). EXECUTE to `app_relay`
-- only (SAD §12.2).
-- =====================================================================

SET LOCAL lock_timeout = '2s';

CREATE OR REPLACE FUNCTION messaging.purge_dead_letter(p_schema text, p_now timestamptz, p_batch int)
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

  IF to_regclass(format('%I.dead_letter', p_schema)) IS NULL THEN
    RETURN 0;
  END IF;

  EXECUTE format(
    'WITH doomed AS (
       SELECT id FROM %I.dead_letter
        WHERE resolved_at IS NOT NULL
          AND resolved_at < $1 - interval ''90 days''
        ORDER BY resolved_at
        LIMIT greatest($2, 0)
        FOR UPDATE SKIP LOCKED
     ), deleted AS (
       DELETE FROM %I.dead_letter d
        USING doomed x
        WHERE d.id = x.id
       RETURNING 1
     )
     SELECT count(*)::int FROM deleted', p_schema, p_schema)
    INTO v_deleted
    USING p_now, p_batch;
  RETURN coalesce(v_deleted, 0);
END $$;
REVOKE ALL ON FUNCTION messaging.purge_dead_letter(text, timestamptz, int) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION messaging.purge_dead_letter(text, timestamptz, int) TO app_relay;

-- ---------------------------------------------------------------------
-- Consumer read path (SAD 12.2; legacy K-09): consumers run as
-- app_{schema}, which already holds EXECUTE on messaging.read_subscribed()
-- and messaging.subscribe() (V202612061030); seeding a new cursor at the head
-- of the log needs messaging.max_log_seq() too.
-- ---------------------------------------------------------------------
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
    EXECUTE format('GRANT EXECUTE ON FUNCTION messaging.max_log_seq() TO %I', 'app_' || s);
  END LOOP;
END $$;

-- ---------------------------------------------------------------------
-- Consumers run as app_{schema} and subscribe at the log head on first use
-- (legacy K-09 `#registerSubscriptions`; SAD 12.2 grants read_subscribed and
-- subscribe to every app role, max_log_seq is the matching head probe).
-- ---------------------------------------------------------------------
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
    EXECUTE format('GRANT EXECUTE ON FUNCTION messaging.max_log_seq() TO %I', 'app_' || s);
  END LOOP;
END $$;

-- ---------------------------------------------------------------------
-- Assertion: pinned search_path and no PUBLIC execute.
-- ---------------------------------------------------------------------
DO $$
DECLARE
  n int;
BEGIN
  IF EXISTS (
    SELECT 1 FROM pg_proc p JOIN pg_namespace s ON s.oid = p.pronamespace
     WHERE s.nspname = 'messaging' AND p.proname = 'purge_dead_letter'
       AND p.prosecdef
       AND NOT EXISTS (
         SELECT 1 FROM unnest(coalesce(p.proconfig, ARRAY[]::text[])) c
          WHERE c LIKE 'search_path=%pg_temp'
       )
  ) THEN
    RAISE EXCEPTION 'messaging.purge_dead_letter without a pinned pg_temp path';
  END IF;

  IF has_function_privilege('public', 'messaging.purge_dead_letter(text, timestamptz, int)', 'EXECUTE') THEN
    RAISE EXCEPTION 'messaging.purge_dead_letter executable by PUBLIC';
  END IF;

  SELECT count(*) INTO n
    FROM pg_proc p JOIN pg_namespace s ON s.oid = p.pronamespace
   WHERE s.nspname = 'messaging' AND p.proname LIKE 'purge_%'
     AND has_function_privilege('public', p.oid, 'EXECUTE');
  IF n > 0 THEN
    RAISE EXCEPTION '% messaging purge function(s) still executable by PUBLIC', n;
  END IF;

  RAISE NOTICE 'messaging retention: purge_dead_letter installed';
END $$;
