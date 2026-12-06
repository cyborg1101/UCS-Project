-- =====================================================================
-- V202612061050__expand_platform_audit_guards
-- SAD v3.2 §14.5 (the audit log is append-only for every role, including the
-- owner and a superuser), §12.2 (no project function stays PUBLIC-executable).
--
-- EXECUTOR: `migrator`, with one exception noted in §2 below.
--
-- Ported from `legacy/ts-kernel/db/migrations/superuser/0001_audit_guards.sql`
-- and `.../superuser/0002_revoke_public_execute.sql`.
--
-- DB-04 correction (F-04): in the legacy chain these guards were created by
-- `postgres`, so `migrator` could not revoke their implicit PUBLIC EXECUTE
-- and an extra superuser migration had to patch that afterwards. Here both
-- guard functions are owned by `migrator`, so their ACLs are inside the
-- migration's own reach and `REVOKE ... FROM PUBLIC` simply works.
--
-- The `sql_drop` EVENT TRIGGER part of the guard lives in the superuser
-- hardening phase (`db/hardening/0001_audit_event_trigger.sql`), because
-- PostgreSQL only lets a superuser create an event trigger and `migrator` is
-- NOSUPERUSER by §12.2. Splitting it keeps the migrator chain runnable by
-- `migrator` alone; db/README.md documents the three executors.
-- =====================================================================

SET LOCAL lock_timeout = '2s';

-- ---------------------------------------------------------------------
-- 1. TRUNCATE guard. Event triggers have no TRUNCATE event, so a
--    statement-level BEFORE TRUNCATE trigger is the only mechanism that
--    covers TRUNCATE on a partitioned table.
-- ---------------------------------------------------------------------
CREATE OR REPLACE FUNCTION audit.forbid_truncate() RETURNS trigger LANGUAGE plpgsql SECURITY DEFINER SET search_path = audit, public, pg_temp AS $$
BEGIN
  RAISE EXCEPTION 'audit.audit_entry is append-only (TRUNCATE rejected)'
    USING ERRCODE = 'insufficient_privilege';
END $$;
REVOKE ALL ON FUNCTION audit.forbid_truncate() FROM PUBLIC;

CREATE TRIGGER audit_entry_no_truncate
  BEFORE TRUNCATE ON audit.audit_entry
  FOR EACH STATEMENT EXECUTE FUNCTION audit.forbid_truncate();

-- The same guard on each existing partition: triggers are not inherited, so
-- `TRUNCATE audit.audit_entry_202612` would otherwise bypass the parent.
DO $$
DECLARE
  part record;
BEGIN
  FOR part IN
    SELECT c.relname
      FROM pg_class c
      JOIN pg_namespace n ON n.oid = c.relnamespace
      JOIN pg_inherits i  ON i.inhrelid = c.oid
      JOIN pg_class p     ON p.oid = i.inhparent
      JOIN pg_namespace pn ON pn.oid = p.relnamespace
     WHERE pn.nspname = 'audit' AND p.relname = 'audit_entry'
  LOOP
    EXECUTE format(
      'CREATE TRIGGER audit_entry_no_truncate BEFORE TRUNCATE ON audit.%I '
      'FOR EACH STATEMENT EXECUTE FUNCTION audit.forbid_truncate()', part.relname);
  END LOOP;
END $$;

-- ---------------------------------------------------------------------
-- 2. DROP/DETACH protection lives in db/hardening/0001_audit_event_trigger.sql.
--
--    PostgreSQL lets only a superuser create an EVENT TRIGGER, and `migrator`
--    is NOSUPERUSER by §12.2. Splitting it out keeps this chain runnable by
--    `migrator` alone; db/README.md names the three executors, and DB-06
--    proves the guard fires on the assembled database.
-- ---------------------------------------------------------------------

-- ---------------------------------------------------------------------
-- 3. Assertion.
-- ---------------------------------------------------------------------
DO $$
DECLARE
  n int;
BEGIN
  SELECT count(*) INTO n FROM pg_trigger t
    JOIN pg_class c ON c.oid = t.tgrelid
    JOIN pg_namespace s ON s.oid = c.relnamespace
   WHERE s.nspname = 'audit' AND t.tgname = 'audit_entry_no_truncate'
     AND (t.tgtype & 32) = 32;             -- 32 = TRUNCATE
  -- parent plus every existing partition
  IF n < 2 THEN
    RAISE EXCEPTION 'TRUNCATE guard installed on % audit relation(s), expected at least 2', n;
  END IF;

  SELECT count(*) INTO n
    FROM pg_proc p JOIN pg_namespace s ON s.oid = p.pronamespace
   WHERE s.nspname = 'audit' AND has_function_privilege('public', p.oid, 'EXECUTE');
  IF n > 0 THEN
    RAISE EXCEPTION '% audit function(s) still executable by PUBLIC (ISSUE-001)', n;
  END IF;

  RAISE NOTICE 'audit guards: TRUNCATE protection live, PUBLIC closed';
END $$;
