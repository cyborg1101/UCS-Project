-- =====================================================================
-- 0002_audit_guard_repair  (db/hardening — SUPERUSER executor)
--
-- EXECUTOR: a cluster superuser. `CREATE EVENT TRIGGER` is superuser-only and
-- `migrator` is NOSUPERUSER by SAD v3.2 §12.2, so this cannot live in the
-- migrator chain (db/README.md, "The three executors").
--
-- IDEMPOTENT: drops and recreates its own event trigger; the function is
-- CREATE OR REPLACE.
--
-- WHY THIS EXISTS — two defects found by DB-06 (EC-17) on the rebuilt
-- database, both proven with a real statement before this file was written:
--
--   D-1 (guardless partitions). V202612061050 attaches the TRUNCATE guard to
--       the partitions that exist when it runs. PostgreSQL does not inherit a
--       TRUNCATE trigger from a partitioned parent, and
--       `audit.ensure_month_partition()` mints a new partition every month.
--       Reproduced: `SELECT audit.ensure_month_partition('2027-03-15')` then
--       `TRUNCATE audit.audit_entry_202703` as `migrator` → accepted.
--       V202612061100 closes the sanctioned path and backfills; this file
--       closes every *other* path (a hand-written `CREATE TABLE ... PARTITION
--       OF`, or a `pg_restore`) by repairing the guard at `ddl_command_end`.
--
--   D-2 (disarmable guard). The append-only row trigger and the TRUNCATE
--       trigger live on tables owned by `migrator`. The `sql_drop` event
--       trigger refuses DROP, but `ALTER TABLE audit.audit_entry DISABLE
--       TRIGGER audit_entry_immutable` is not a drop and was accepted.
--       Reproduced: as `migrator` on the rebuilt database → accepted, after
--       which the log is fully mutable. This file refuses it: a guard found
--       in any state other than `O` (origin) fails the statement.
--
-- Residual, documented and NOT closed here: a superuser can always disable an
-- event trigger. No in-database mechanism can prevent that; the external WORM
-- anchor (SAD §15.5, hourly `audit-anchor` bucket) is the control that detects
-- it, and it is Phase 1 work (ISSUE-005 stays open for that reason).
-- =====================================================================

SET lock_timeout = '2s';

-- ---------------------------------------------------------------------
-- 1. Repair/refuse at ddl_command_end.
--
--    A *missing* TRUNCATE guard is a legitimate transient state: creating a
--    partition is one statement and attaching its trigger is the next, so
--    raising there would break the sanctioned helper. Missing guards are
--    therefore repaired in place, inside the same transaction.
--
--    A *disabled* guard is never legitimate, so it raises.
-- ---------------------------------------------------------------------
CREATE OR REPLACE FUNCTION audit.repair_audit_guards()
RETURNS event_trigger
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = audit, pg_temp
AS $$
DECLARE
  rel      record;
  repaired int := 0;
  disarmed int;
BEGIN
  -- Reentrancy: the repairs below are themselves DDL and fire this trigger
  -- again. One nested pass would find nothing to do; the flag stops it
  -- outright so a bug here can never recurse into the stack limit.
  IF current_setting('audit.repairing', true) = 'on' THEN
    RETURN;
  END IF;
  PERFORM set_config('audit.repairing', 'on', true);

  -- D-1: attach a missing TRUNCATE guard.
  FOR rel IN
    SELECT c.oid::regclass AS name
      FROM pg_class c
      JOIN pg_namespace n ON n.oid = c.relnamespace
     WHERE n.nspname = 'audit'
       AND c.relkind = 'r'
       AND (c.relname = 'audit_entry'
            OR EXISTS (SELECT 1 FROM pg_inherits i JOIN pg_class p ON p.oid = i.inhparent
                        WHERE i.inhrelid = c.oid AND p.relname = 'audit_entry'))
       AND NOT EXISTS (SELECT 1 FROM pg_trigger t
                        WHERE t.tgrelid = c.oid
                          AND t.tgname = 'audit_entry_no_truncate'
                          AND NOT t.tgisinternal)
     ORDER BY c.relname
  LOOP
    EXECUTE format(
      'CREATE TRIGGER audit_entry_no_truncate BEFORE TRUNCATE ON %s '
      'FOR EACH STATEMENT EXECUTE FUNCTION audit.forbid_truncate()', rel.name);
    repaired := repaired + 1;
  END LOOP;

  -- D-2: a guard that exists but is not enabled (D = disabled, R = replica,
  -- A = always) means somebody tried to disarm it. Refuse the statement.
  SELECT count(*) INTO repaired
    FROM pg_trigger t
    JOIN pg_class c     ON c.oid = t.tgrelid
    JOIN pg_namespace n ON n.oid = c.relnamespace
   WHERE n.nspname = 'audit'
     AND t.tgname IN ('audit_entry_immutable', 'audit_entry_no_truncate')
     AND NOT t.tgisinternal
     AND t.tgenabled <> 'O';
  IF repaired > 0 THEN
    RAISE EXCEPTION 'audit guard trigger(s) disabled (% found); re-enabling is refused (§15.5)', repaired
      USING ERRCODE = 'insufficient_privilege';
  END IF;

  PERFORM set_config('audit.repairing', 'off', true);

  IF repaired >= 0 THEN
    RETURN;
  END IF;
END $$;

REVOKE ALL ON FUNCTION audit.repair_audit_guards() FROM PUBLIC;

DROP EVENT TRIGGER IF EXISTS audit_guard_repair;
CREATE EVENT TRIGGER audit_guard_repair
  ON ddl_command_end
  WHEN TAG IN ('CREATE TABLE', 'ALTER TABLE', 'CREATE TABLE AS',
               'SELECT INTO', 'ALTER TRIGGER', 'CREATE TRIGGER')
  EXECUTE FUNCTION audit.repair_audit_guards();

-- ---------------------------------------------------------------------
-- 2. Assertion: the guards exist, are enabled, and cover every audit
--    relation — including the ones created before this file ran.
-- ---------------------------------------------------------------------
DO $$
DECLARE
  unguarded int;
  disabled  int;
  evt       int;
BEGIN
  SELECT count(*) INTO unguarded
    FROM pg_class c
    JOIN pg_namespace n ON n.oid = c.relnamespace
   WHERE n.nspname = 'audit'
     AND c.relkind = 'r'
     AND (c.relname = 'audit_entry'
          OR EXISTS (SELECT 1 FROM pg_inherits i JOIN pg_class p ON p.oid = i.inhparent
                      WHERE i.inhrelid = c.oid AND p.relname = 'audit_entry'))
     AND NOT EXISTS (SELECT 1 FROM pg_trigger t
                      WHERE t.tgrelid = c.oid
                        AND t.tgname = 'audit_entry_no_truncate'
                        AND (t.tgtype & 32) = 32          -- 32 = TRUNCATE
                        AND NOT t.tgisinternal);
  IF unguarded > 0 THEN
    RAISE EXCEPTION '% audit relation(s) lack the TRUNCATE guard after hardening', unguarded;
  END IF;

  SELECT count(*) INTO disabled
    FROM pg_trigger t
    JOIN pg_class c     ON c.oid = t.tgrelid
    JOIN pg_namespace n ON n.oid = c.relnamespace
   WHERE n.nspname = 'audit'
     AND t.tgname IN ('audit_entry_immutable', 'audit_entry_no_truncate')
     AND NOT t.tgisinternal
     AND t.tgenabled <> 'O';
  IF disabled > 0 THEN
    RAISE EXCEPTION '% audit guard trigger(s) are not enabled', disabled;
  END IF;

  SELECT count(*) INTO evt FROM pg_event_trigger
   WHERE evtname = 'audit_guard_repair' AND evtenabled = 'O';
  IF evt <> 1 THEN
    RAISE EXCEPTION 'the audit_guard_repair event trigger is not live';
  END IF;

  IF has_function_privilege('public', 'audit.repair_audit_guards()', 'EXECUTE') THEN
    RAISE EXCEPTION 'audit.repair_audit_guards() is still executable by PUBLIC';
  END IF;

  RAISE NOTICE 'hardening: audit guards repaired and disarm-refused';
END $$;
