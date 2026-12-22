-- =====================================================================
-- V202612061200__expand_app_role_connect
-- SAD v3.2 §12.2: `app_{schema}` (16 roles) is LOGIN through PgBouncer, and
-- the general rule is `REVOKE ALL ... FROM PUBLIC`.
--
-- V202612061010 revoked PUBLIC on the database and granted CONNECT to the
-- service roles, but omitted the sixteen `app_{schema}` roles, so an
-- application role could not open a connection at all. Exposed by PF-T02
-- TK-01/TK-02 against a real PostgreSQL 17 instance (permission denied for
-- database: User does not have CONNECT privilege).
--
-- EXECUTOR: `migrator`.
-- =====================================================================

SET LOCAL lock_timeout = '2s';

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
      'GRANT CONNECT ON DATABASE %I TO %I',
      current_database(), 'app_' || s);
  END LOOP;
END $$;

-- Assertion: every app_{schema} role can CONNECT on this database.
DO $$
DECLARE
  missing int;
BEGIN
  SELECT count(*) INTO missing
    FROM (VALUES
      ('identity'), ('tenancy'), ('academic'), ('cohort'), ('facilities'),
      ('attendance'), ('qbank'), ('exam'), ('aigrading'), ('integrity'),
      ('payment'), ('conversation'), ('files'), ('notification'),
      ('reporting'), ('kernel')
    ) AS t(schema_name)
   WHERE NOT has_database_privilege(
     'app_' || schema_name, current_database(), 'CONNECT');
  IF missing <> 0 THEN
    RAISE EXCEPTION '% app_{schema} role(s) still cannot CONNECT', missing;
  END IF;

  RAISE NOTICE 'app roles: CONNECT granted to all 16 module roles';
END $$;
