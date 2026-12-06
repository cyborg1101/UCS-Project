-- =====================================================================
-- V202612061100__expand_audit_partition_guards
-- SAD v3.2 §14.5 (the audit log is append-only), §12.9 (forward-only
-- corrective migrations; an applied file is never edited).
--
-- EXECUTOR: `migrator`.
--
-- DEFECT FOUND BY DB-06 (EC-17), not by review:
--
--   V202612061050 attaches the TRUNCATE guard with
--     CREATE TRIGGER audit_entry_no_truncate ... ON audit.audit_entry
--   and then loops over the partitions that exist *at that moment*.
--   PostgreSQL propagates row-level triggers to partitions, but it does NOT
--   propagate a TRUNCATE trigger: TRUNCATE on a partition is its own command.
--   `audit.ensure_month_partition()` keeps minting one partition per month at
--   runtime, so from the second month onward every new partition was created
--   **unguarded**.
--
--   Reproduced on the rebuilt database before this fix:
--     SELECT audit.ensure_month_partition('2027-03-15');
--     SET LOCAL ROLE migrator;
--     TRUNCATE audit.audit_entry_202703;   -- accepted → audit rows destroyed
--
-- Why this is a new file and not an edit of 1050: §12.9 is forward-only and
-- `cargo xtask migrate` refuses a changed checksum (MIGRATE-CHECKSUM-CHANGED),
-- which is exactly the guard that stops a "fix" from silently diverging from
-- what is deployed. A defect in an applied migration is corrected by the next
-- one.
--
-- The fix has two halves:
--   1. `audit.ensure_month_partition()` installs the guard in the same call
--      that creates the partition, so the sanctioned creation path can never
--      produce an unguarded partition (this half works with `migrator` alone,
--      so a migrator-only rebuild is still correct — db/README.md).
--   2. A backfill over the partitions that already exist, so the database
--      this migration runs against is repaired, not just future months.
-- A third half lives in the superuser hardening phase
-- (`db/hardening/0001_audit_event_trigger.sql`): a `ddl_command_end` event
-- trigger repairs any partition created by a path that bypasses the helper
-- (a manual CREATE TABLE ... PARTITION OF, or a pg_restore).
-- =====================================================================

SET LOCAL lock_timeout = '2s';

-- ---------------------------------------------------------------------
-- 1. The helper. Identical to the 1020 body plus the guard, so behaviour
--    other than the guard is unchanged: same name, same range, still
--    idempotent, still no DEFAULT partition.
-- ---------------------------------------------------------------------
CREATE OR REPLACE FUNCTION audit.ensure_month_partition(p_ts timestamptz)
RETURNS void
LANGUAGE plpgsql SECURITY DEFINER SET search_path = audit, public, pg_temp
AS $$
DECLARE
  v_start date := date_trunc('month', p_ts)::date;
  v_end   date := (date_trunc('month', p_ts) + interval '1 month')::date;
  v_name  text := 'audit_entry_' || to_char(v_start, 'YYYYMM');
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
                  WHERE n.nspname = 'audit' AND c.relname = v_name) THEN
    EXECUTE format(
      'CREATE TABLE audit.%I PARTITION OF audit.audit_entry FOR VALUES FROM (%L) TO (%L)',
      v_name, v_start, v_end);

    -- A TRUNCATE trigger is not inherited from the partitioned parent, so the
    -- guard has to be attached to the new partition itself.
    --
    -- DDL issued from inside a function only reaches `ddl_command_end` when the
    -- *outer* statement finishes, so the superuser repair trigger
    -- (db/hardening/0002_audit_guard_repair.sql) has not run yet at this
    -- point and a NOT EXISTS probe would always be false. PostgreSQL has no
    -- `CREATE TRIGGER IF NOT EXISTS`, so the duplicate is absorbed instead:
    -- whichever of the two paths wins, the partition ends up guarded once.
    BEGIN
      EXECUTE format(
        'CREATE TRIGGER audit_entry_no_truncate BEFORE TRUNCATE ON audit.%I '
        'FOR EACH STATEMENT EXECUTE FUNCTION audit.forbid_truncate()', v_name);
    EXCEPTION WHEN duplicate_object THEN
      NULL;
    END;
  END IF;
END $$;
REVOKE ALL ON FUNCTION audit.ensure_month_partition(timestamptz) FROM PUBLIC;

-- ---------------------------------------------------------------------
-- 2. Backfill: repair partitions created before this migration.
-- ---------------------------------------------------------------------
DO $$
DECLARE
  part    record;
  created int := 0;
BEGIN
  FOR part IN
    SELECT c.relname
      FROM pg_class c
      JOIN pg_namespace n  ON n.oid = c.relnamespace
      JOIN pg_inherits i   ON i.inhrelid = c.oid
      JOIN pg_class p      ON p.oid = i.inhparent
      JOIN pg_namespace pn ON pn.oid = p.relnamespace
     WHERE pn.nspname = 'audit' AND p.relname = 'audit_entry'
       AND NOT EXISTS (
             SELECT 1 FROM pg_trigger t
              WHERE t.tgrelid = c.oid
                AND t.tgname = 'audit_entry_no_truncate'
                AND NOT t.tgisinternal)
     ORDER BY c.relname
  LOOP
    EXECUTE format(
      'CREATE TRIGGER audit_entry_no_truncate BEFORE TRUNCATE ON audit.%I '
      'FOR EACH STATEMENT EXECUTE FUNCTION audit.forbid_truncate()',
      part.relname);
    created := created + 1;
  END LOOP;

  RAISE NOTICE 'audit partition guards: % partition(s) backfilled', created;
END $$;

-- ---------------------------------------------------------------------
-- 3. Assertion: zero audit relations without a TRUNCATE guard, and the
--    guard really is a TRUNCATE trigger (32 = TRUNCATE in pg_trigger.tgtype).
-- ---------------------------------------------------------------------
DO $$
DECLARE
  unguarded int;
  parent    int;
BEGIN
  SELECT count(*) INTO unguarded
    FROM pg_class c
    JOIN pg_namespace n ON n.oid = c.relnamespace
   WHERE n.nspname = 'audit'
     AND c.relkind = 'r'
     AND (c.relname = 'audit_entry'
          OR EXISTS (SELECT 1 FROM pg_inherits i JOIN pg_class p ON p.oid = i.inhparent
                      WHERE i.inhrelid = c.oid AND p.relname = 'audit_entry'))
     AND NOT EXISTS (
           SELECT 1 FROM pg_trigger t
            WHERE t.tgrelid = c.oid
              AND t.tgname = 'audit_entry_no_truncate'
              AND (t.tgtype & 32) = 32
              AND NOT t.tgisinternal);
  IF unguarded > 0 THEN
    RAISE EXCEPTION '% audit relation(s) still lack the TRUNCATE guard (§14.5)', unguarded;
  END IF;

  SELECT count(*) INTO parent
    FROM pg_trigger t
   WHERE t.tgrelid = 'audit.audit_entry'::regclass
     AND t.tgname = 'audit_entry_no_truncate'
     AND (t.tgtype & 32) = 32;
  IF parent <> 1 THEN
    RAISE EXCEPTION 'the parent TRUNCATE guard is missing (found %)', parent;
  END IF;

  RAISE NOTICE 'audit partition guards: every audit relation is TRUNCATE-guarded';
END $$;
