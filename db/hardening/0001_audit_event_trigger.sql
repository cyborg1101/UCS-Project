-- =====================================================================
-- 0001_audit_event_trigger  (db/hardening — SUPERUSER executor)
--
-- Ported from `legacy/ts-kernel/db/migrations/superuser/0001_audit_guards.sql`
-- (the `audit_no_drop` event-trigger half).
--
-- Why this is not in db/migrations:
--   * `CREATE EVENT TRIGGER` is restricted to a superuser;
--   * `migrator` is NOSUPERUSER and NOCREATEROLE by SAD v3.2 §12.2.
--   Putting it in the migrator chain would make `cargo xtask migrate --apply`
--   fail for every operator, or force a silent skip. It lives in the
--   cluster-hardening phase instead, run once per cluster after the first
--   migrator run (db/README.md, "Executor phases").
--
-- EXECUTOR: a cluster superuser (e.g. `postgres`).
-- IDEMPOTENT: safe to re-run; drops and recreates the trigger.
-- =====================================================================

SET lock_timeout = '2s';

-- The guard function is created here rather than in the migration chain for the
-- same reason: an event-trigger function is only reachable from an event
-- trigger, and keeping it beside the trigger keeps the privilege story in one
-- place. It is owned by the executing superuser, so its ACL is revoked
-- explicitly below (ISSUE-001 in the legacy chain).
CREATE OR REPLACE FUNCTION audit.forbid_audit_drop()
RETURNS event_trigger
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = audit, pg_temp
AS $$
DECLARE
  obj record;
BEGIN
  FOR obj IN SELECT * FROM pg_event_trigger_dropped_objects() LOOP
    IF obj.schema_name = 'audit' THEN
      RAISE EXCEPTION 'audit schema is protected: dropping % is refused', obj.object_identity
        USING ERRCODE = 'insufficient_privilege';
    END IF;
  END LOOP;
END $$;

REVOKE ALL ON FUNCTION audit.forbid_audit_drop() FROM PUBLIC;

DROP EVENT TRIGGER IF EXISTS audit_no_drop;
CREATE EVENT TRIGGER audit_no_drop
  ON sql_drop
  EXECUTE FUNCTION audit.forbid_audit_drop();

-- ---------------------------------------------------------------------
-- Assertion.
-- ---------------------------------------------------------------------
DO $$
DECLARE
  n int;
BEGIN
  SELECT count(*) INTO n FROM pg_event_trigger WHERE evtname = 'audit_no_drop';
  IF n <> 1 THEN
    RAISE EXCEPTION 'the audit_no_drop event trigger is not installed';
  END IF;

  IF has_function_privilege('public', 'audit.forbid_audit_drop()', 'EXECUTE') THEN
    RAISE EXCEPTION 'audit.forbid_audit_drop() is still executable by PUBLIC';
  END IF;

  RAISE NOTICE 'hardening: audit_no_drop event trigger live';
END $$;
