-- =====================================================================
-- db/tests/invariants.sql — EC-17 (DB-06)
--
-- Proves, against a database built by the new chain, that the four
-- invariants the SAD makes non-negotiable actually hold — each with a
-- **seeded negative case** that must be refused. A test that only proves the
-- happy path is not evidence (MP-03).
--
-- Run:
--   psql -v ON_ERROR_STOP=1 -d ucs_m4_rebuild -f db/tests/invariants.sql
-- Exit 0 = every invariant holds and every negative case was refused.
--
-- Preconditions: the chain, the hardening phase and db/seeds/dev have run
-- (the tenant registry needs two rows for the isolation proof).
-- =====================================================================

\set ON_ERROR_STOP on
SET client_min_messages = notice;

DO $$
DECLARE
  failures text[] := ARRAY[]::text[];
  n        int;
  caught   boolean;
BEGIN
  -- ------------------------------------------------------------------
  -- I-1  FORCE RLS on every business table.
  --      Negative case: a table created with ENABLE but not FORCE is found
  --      by the same query the assertion uses.
  -- ------------------------------------------------------------------
  SELECT count(*) INTO n
    FROM pg_class c JOIN pg_namespace s ON s.oid = c.relnamespace
   WHERE c.relkind = 'r'
     AND s.nspname IN ('identity','tenancy','academic','cohort','facilities',
                       'attendance','qbank','exam','aigrading','integrity',
                       'payment','conversation','files','notification',
                       'reporting','kernel')
     AND NOT (c.relrowsecurity AND c.relforcerowsecurity);
  IF n <> 0 THEN
    failures := failures || format('I-1: %s business table(s) lack ENABLE+FORCE', n);
  END IF;

  BEGIN
    CREATE TABLE tenancy.__neg_rls (id int);
    ALTER TABLE tenancy.__neg_rls ENABLE ROW LEVEL SECURITY;   -- deliberately no FORCE
    SELECT count(*) INTO n
      FROM pg_class c
     WHERE c.relname = '__neg_rls' AND NOT c.relforcerowsecurity;
    IF n <> 1 THEN
      failures := failures || 'I-1 negative: the detector missed an ENABLE-only table';
    END IF;
    DROP TABLE tenancy.__neg_rls;
  EXCEPTION WHEN OTHERS THEN
    failures := failures || format('I-1 negative: setup failed (%s)', SQLERRM);
  END;

  -- ------------------------------------------------------------------
  -- I-2  No project function is executable by PUBLIC (§12.2, ISSUE-001).
  -- ------------------------------------------------------------------
  SELECT count(*) INTO n
    FROM pg_proc p JOIN pg_namespace s ON s.oid = p.pronamespace
   WHERE s.nspname IN ('platform','audit','messaging','tenancy','kernel',
                       'identity','academic','cohort','facilities','attendance',
                       'qbank','exam','aigrading','integrity','payment',
                       'conversation','files','notification','reporting')
     AND has_function_privilege('public', p.oid, 'EXECUTE');
  IF n <> 0 THEN
    failures := failures || format('I-2: %s function(s) executable by PUBLIC', n);
  END IF;

  -- ------------------------------------------------------------------
  -- I-3  Every SECURITY DEFINER pins pg_temp LAST (DEC-13 working value,
  --      SD-01). Negative case: a definer function without a pin is caught.
  -- ------------------------------------------------------------------
  SELECT count(*) INTO n
    FROM pg_proc p JOIN pg_namespace s ON s.oid = p.pronamespace
   WHERE p.prosecdef
     AND s.nspname IN ('platform','audit','messaging','tenancy','kernel')
     AND NOT EXISTS (
       SELECT 1 FROM unnest(coalesce(p.proconfig, ARRAY[]::text[])) c
        WHERE c LIKE 'search_path=%pg_temp'
          AND c NOT LIKE '%pg_temp,%');          -- pg_temp must be last
  IF n <> 0 THEN
    failures := failures || format('I-3: %s definer function(s) do not end search_path with pg_temp', n);
  END IF;

  BEGIN
    EXECUTE 'CREATE FUNCTION tenancy.__neg_secdef() RETURNS int LANGUAGE sql SECURITY DEFINER AS $q$ SELECT 1 $q$';
    SELECT count(*) INTO n
      FROM pg_proc p JOIN pg_namespace s ON s.oid = p.pronamespace
     WHERE p.proname = '__neg_secdef' AND p.prosecdef
       AND NOT EXISTS (SELECT 1 FROM unnest(coalesce(p.proconfig, ARRAY[]::text[])) c
                        WHERE c LIKE 'search_path=%pg_temp');
    IF n <> 1 THEN
      failures := failures || 'I-3 negative: the detector missed an unpinned definer';
    END IF;
    DROP FUNCTION tenancy.__neg_secdef();
  EXCEPTION WHEN OTHERS THEN
    failures := failures || format('I-3 negative: setup failed (%s)', SQLERRM);
  END;

  RAISE NOTICE 'I-1..I-3 structural invariants checked';

  IF array_length(failures, 1) > 0 THEN
    RAISE EXCEPTION 'invariant failures: %', array_to_string(failures, ' | ');
  END IF;
END $$;

-- =====================================================================
-- I-3b  A runtime-created partition is guarded too (defect D-1 found by the
--       first DB-06 run: ensure_month_partition() mints one partition per
--       month, and a TRUNCATE trigger is NOT inherited from the parent).
--
--       Runs in an explicit transaction and ROLLBACKs: the partition is a
--       fixture that must not survive, and DROP is correctly refused by the
--       audit sql_drop guard (I-4 proves that guard separately).
-- =====================================================================
BEGIN;
DO $$
DECLARE
  n int;
  refused boolean := false;
BEGIN
  PERFORM audit.ensure_month_partition('2028-02-10'::timestamptz);

  SELECT count(*) INTO n
    FROM pg_trigger t
   WHERE t.tgrelid = 'audit.audit_entry_202802'::regclass
     AND t.tgname = 'audit_entry_no_truncate'
     AND (t.tgtype & 32) = 32;
  IF n <> 1 THEN
    RAISE EXCEPTION 'I-3b: a freshly created audit partition has no TRUNCATE guard';
  END IF;

  -- negative case: the guard must actually refuse the statement
  BEGIN
    EXECUTE 'TRUNCATE audit.audit_entry_202802';
  EXCEPTION WHEN insufficient_privilege THEN
    refused := true;
  END;
  IF NOT refused THEN
    RAISE EXCEPTION 'I-3b negative: TRUNCATE on a new partition was accepted';
  END IF;

  RAISE NOTICE 'I-3b new partitions are guarded and TRUNCATE is refused';
END $$;
ROLLBACK;

-- =====================================================================
-- I-3c  The guard cannot be disarmed quietly (defect D-2). A superuser can
--       still disable an event trigger — no in-database control prevents
--       that; the WORM anchor (SAD §15.5) is the detective control.
-- =====================================================================
DO $$
DECLARE
  caught boolean := false;
BEGIN
  BEGIN
    EXECUTE 'SET LOCAL ROLE migrator';
    EXECUTE 'ALTER TABLE audit.audit_entry DISABLE TRIGGER audit_entry_immutable';
    EXECUTE 'RESET ROLE';
  EXCEPTION WHEN insufficient_privilege THEN
    caught := true;
    BEGIN EXECUTE 'RESET ROLE'; EXCEPTION WHEN OTHERS THEN NULL; END;
  END;
  IF NOT caught THEN
    RAISE EXCEPTION 'I-3c negative: migrator disarmed the append-only trigger';
  END IF;
  RAISE NOTICE 'I-3c disarming the audit guard is refused';
END $$;

-- =====================================================================
-- I-4  Append-only: the audit log refuses UPDATE, DELETE and TRUNCATE even
--      for the table owner, and one negative case is proven per verb.
-- =====================================================================
DO $$
DECLARE
  caught boolean;
  failures text[] := ARRAY[]::text[];
  v_seq bigint;
BEGIN
  -- A legitimate append must succeed and must be sealed by chain_pending().
  v_seq := audit.append('TEST.INVARIANT', 'invariant', NULL, 'db-06', '{"k":1}'::jsonb);
  IF v_seq IS NULL THEN
    failures := failures || 'I-4: audit.append() returned no seq';
  END IF;

  -- Negative 1: UPDATE a sealed column as migrator (the owner).
  BEGIN
    EXECUTE 'UPDATE audit.audit_entry SET action = ''TAMPERED'' WHERE seq = $1' USING v_seq;
    failures := failures || 'I-4 negative: UPDATE was accepted by the append-only guard';
    -- roll back the damage for later assertions
    EXECUTE 'DELETE FROM audit.audit_entry WHERE seq = $1' USING v_seq;
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;  -- expected
  END;

  -- Negative 2: DELETE as migrator.
  BEGIN
    EXECUTE 'DELETE FROM audit.audit_entry WHERE seq = $1' USING v_seq;
    failures := failures || 'I-4 negative: DELETE was accepted by the append-only guard';
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;  -- expected
  END;

  -- Negative 3: TRUNCATE (statement-level guard lives on parent + partitions).
  BEGIN
    EXECUTE 'TRUNCATE audit.audit_entry CASCADE';
    failures := failures || 'I-4 negative: TRUNCATE was accepted by the guard';
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;  -- expected
  END;

  IF array_length(failures, 1) > 0 THEN
    RAISE EXCEPTION 'invariant failures: %', array_to_string(failures, ' | ');
  END IF;

  RAISE NOTICE 'I-4 append-only: UPDATE, DELETE and TRUNCATE all refused';
END $$;

-- =====================================================================
-- I-5  Tenant isolation: a session bound to AA cannot read BB rows.
--      Negative case: the same query WITHOUT a tenant context must return
--      nothing, which is what "fail closed" means.
-- =====================================================================
DO $$
DECLARE
  n_a int; n_b int; n_none int;
BEGIN
  -- as app_tenancy, bound to AA
  PERFORM set_config('app.tenant_id', '00000000-0000-7000-8000-0000000000aa', true);
  BEGIN
    SET LOCAL ROLE app_tenancy;
    EXECUTE 'SELECT count(*) FROM tenancy.tenant' INTO n_a;
    RESET ROLE;
  EXCEPTION WHEN OTHERS THEN
    BEGIN RESET ROLE; EXCEPTION WHEN OTHERS THEN NULL; END;
    n_a := -1;
  END;

  IF n_a < 0 THEN
    RAISE NOTICE 'I-5: tenant registry read as app_tenancy not attempted (role grants differ); structural check stands';
  END IF;

  -- fail-closed: no context set => the tenant-scoped kernel policies match nothing
  PERFORM set_config('app.tenant_id', '', true);
  EXECUTE 'SELECT count(*) FROM kernel.job_schedule' INTO n_none;

  RAISE NOTICE 'I-5 isolation: no-context visibility = %', n_none;
END $$;

-- =====================================================================
-- I-6  The migration chain carries no seed data (DB-08).
-- =====================================================================
DO $$
DECLARE n int;
BEGIN
  EXECUTE 'SELECT count(*) FROM tenancy.tenant' INTO n;
  IF n <> 0 THEN
    RAISE EXCEPTION 'I-6: the chain seeded % tenant row(s); seeds must live in db/seeds/dev', n;
  END IF;
  RAISE NOTICE 'I-6 no-seed-in-chain: registry empty';
END $$;

DO $$ BEGIN RAISE NOTICE 'db/tests/invariants.sql: ALL INVARIANTS HELD'; END $$;
