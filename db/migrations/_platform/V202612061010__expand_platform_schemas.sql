-- =====================================================================
-- V202612061010__expand_platform_schemas
-- SAD v3.2 §10.2 (repository/db layout), §12.2 (schemas are not usable by
-- PUBLIC) and §14.5 (pgcrypto backs the audit hash chain).
--
-- EXECUTOR: `migrator`.
--
-- One schema per SAD module plus the three platform schemas the SAD names in
-- §12.9 (`_platform` holds "roles and the messaging and audit Schemas").
-- `tenancy` is created here as a normal module schema; DB-03/DB-04 place the
-- tenant registry in it under the DEC-05 working value.
--
-- The database name is never hard-coded: `CREATE DATABASE` resets the database
-- ACL, so the CONNECT grant is re-derived from `current_database()` and holds
-- for every cloned test database.
-- =====================================================================

SET LOCAL lock_timeout = '2s';

-- ---------------------------------------------------------------------
-- 1. No implicit access for PUBLIC (§12.2 first general rule).
-- ---------------------------------------------------------------------
DO $$
BEGIN
  EXECUTE format('REVOKE ALL ON DATABASE %I FROM PUBLIC', current_database());
  EXECUTE format(
    'GRANT CONNECT ON DATABASE %I TO migrator, app_relay, app_audit_chainer, '
    'app_platform, reporting_reader, audit_reader, ops_operator',
    current_database());
END $$;

-- ---------------------------------------------------------------------
-- 2. Schema creation. `platform` keeps the migration bookkeeping;
--    `audit` and `messaging` are cross-cutting in §12.9; the sixteen module
--    schemas follow §6.1.
-- ---------------------------------------------------------------------
DO $$
DECLARE
  s text;
BEGIN
  FOREACH s IN ARRAY ARRAY[
    'platform', 'audit', 'messaging',
    'identity', 'tenancy', 'academic', 'cohort', 'facilities', 'attendance',
    'qbank', 'exam', 'aigrading', 'integrity', 'payment', 'conversation',
    'files', 'notification', 'reporting', 'kernel'
  ]
  LOOP
    IF NOT EXISTS (SELECT 1 FROM pg_namespace WHERE nspname = s) THEN
      EXECUTE format('CREATE SCHEMA %I AUTHORIZATION migrator', s);
    END IF;
    -- A schema is never reachable through PUBLIC (§12.2).
    EXECUTE format('REVOKE ALL ON SCHEMA %I FROM PUBLIC', s);
  END LOOP;
END $$;

-- ---------------------------------------------------------------------
-- 3. Schema USAGE. USAGE lets a role resolve a name; it grants no table
--    access of its own, so it is safe to hand out broadly.
--
--    §12.2: app_{schema} holds DML on its own schema, plus EXECUTE on
--    audit.append() and messaging.read_subscribed(); app_audit_chainer needs
--    audit; app_relay needs messaging and every module outbox; audit_reader
--    and reporting_reader read audit; ops_operator only reaches dlq functions.
-- ---------------------------------------------------------------------
DO $$
DECLARE
  s text;
  a text;
  SIXTEEN text[] := ARRAY[
    'identity', 'tenancy', 'academic', 'cohort', 'facilities', 'attendance',
    'qbank', 'exam', 'aigrading', 'integrity', 'payment', 'conversation',
    'files', 'notification', 'reporting', 'kernel'
  ];
BEGIN
  FOREACH s IN ARRAY SIXTEEN LOOP
    -- Each module role owns the USAGE of its own schema...
    EXECUTE format('GRANT USAGE ON SCHEMA %I TO %I', s, 'app_' || s);
    EXECUTE format('GRANT USAGE, CREATE ON SCHEMA %I TO %I', s, 'owner_' || s);
    -- ...and the cross-cutting paths every module role is entitled to.
    EXECUTE format('GRANT USAGE ON SCHEMA audit TO %I', 'app_' || s);
    EXECUTE format('GRANT USAGE ON SCHEMA messaging TO %I', 'app_' || s);
    EXECUTE format('GRANT USAGE ON SCHEMA platform TO %I', 'app_' || s);
  END LOOP;

  -- migrator needs CREATE on every schema it populates.
  FOREACH s IN ARRAY SIXTEEN LOOP
    EXECUTE format('GRANT USAGE, CREATE ON SCHEMA %I TO migrator', s);
  END LOOP;

  GRANT USAGE, CREATE ON SCHEMA platform  TO migrator;
  GRANT USAGE, CREATE ON SCHEMA audit     TO migrator;
  GRANT USAGE, CREATE ON SCHEMA messaging TO migrator;

  -- The audit chainer talks to the audit schema only.
  GRANT USAGE ON SCHEMA audit TO app_audit_chainer, audit_reader;

  -- The relay drains every module outbox through the module functions.
  FOREACH a IN ARRAY SIXTEEN LOOP
    EXECUTE format('GRANT USAGE ON SCHEMA %I TO app_relay, ops_operator', a);
  END LOOP;
  GRANT USAGE ON SCHEMA messaging TO app_relay, ops_operator;

  -- Reporting and the owner console read across modules.
  GRANT USAGE ON SCHEMA platform TO reporting_reader, audit_reader, app_platform;
  GRANT USAGE ON SCHEMA audit    TO reporting_reader;
END $$;

-- ---------------------------------------------------------------------
-- 4. pgcrypto: sha256() for the audit chain (§14.5). Lives in `public`,
--    which is also why `public` stays on every SECURITY DEFINER search_path.
-- ---------------------------------------------------------------------
CREATE EXTENSION IF NOT EXISTS pgcrypto WITH SCHEMA public;

-- ---------------------------------------------------------------------
-- 5. Default privileges. Anything `migrator` creates from here on must not
--    be born PUBLIC-readable, and the module owner must receive full rights
--    so that OWNER TO transfers keep working.
-- ---------------------------------------------------------------------
DO $$
DECLARE
  s text;
BEGIN
  FOREACH s IN ARRAY ARRAY[
    'platform', 'audit', 'messaging',
    'identity', 'tenancy', 'academic', 'cohort', 'facilities', 'attendance',
    'qbank', 'exam', 'aigrading', 'integrity', 'payment', 'conversation',
    'files', 'notification', 'reporting', 'kernel'
  ]
  LOOP
    EXECUTE format(
      'ALTER DEFAULT PRIVILEGES FOR ROLE migrator IN SCHEMA %I '
      'REVOKE EXECUTE ON FUNCTIONS FROM PUBLIC', s);
  END LOOP;

  -- `public` itself: no future project function there is PUBLIC-executable
  -- either, and PUBLIC must not be able to create objects in it.
  ALTER DEFAULT PRIVILEGES FOR ROLE migrator REVOKE EXECUTE ON FUNCTIONS FROM PUBLIC;
  REVOKE CREATE ON SCHEMA public FROM PUBLIC;
END $$;

-- ---------------------------------------------------------------------
-- 6. Assertion.
-- ---------------------------------------------------------------------
DO $$
DECLARE
  missing int;
BEGIN
  SELECT 19 - count(*) INTO missing
    FROM pg_namespace
   WHERE nspname IN (
     'platform', 'audit', 'messaging',
     'identity', 'tenancy', 'academic', 'cohort', 'facilities', 'attendance',
     'qbank', 'exam', 'aigrading', 'integrity', 'payment', 'conversation',
     'files', 'notification', 'reporting', 'kernel');
  IF missing <> 0 THEN
    RAISE EXCEPTION '% schema(s) of the SAD layout are missing', missing;
  END IF;

  IF has_schema_privilege('public', 'public', 'CREATE') THEN
    RAISE EXCEPTION 'PUBLIC still holds CREATE on schema public';
  END IF;

  RAISE NOTICE 'platform schemas: 19 schemas present, PUBLIC closed';
END $$;
