-- =====================================================================
-- V202612061000__expand_platform_roles
-- SAD v3.2 §12.2 (the role table) and §13.1 (CONNECTION LIMIT = pool_size).
--
-- EXECUTOR: a cluster-level superuser bootstrap step, not `migrator`.
-- CREATE ROLE and ALTER ROLE on another role require CREATEROLE or superuser,
-- and `migrator` is deliberately NOCREATEROLE: §12.2 keeps role birth out of
-- the application path, and §12.9 orders role creation *before* the migrator
-- task that follows it. db/README.md records this executor requirement.
--
-- DEC-10 working value (PENDING-CONFIRM): `owner_sample`, `app_sample`,
-- `relay_reader` and `consumer_reader` are NOT recreated here. They exist only
-- to serve the `sample` schema, which is not one of the sixteen SAD modules
-- and stays quarantined in `legacy/ts-kernel/` under DEC-04. §12.2 defines
-- `owner_{schema}` and `app_{schema}` instead, and those are what this file
-- creates. Removing them changes no SAD object because no SAD object ever
-- referenced `sample`.
--
-- Attributes are non-negotiable across the whole table (§12.2 general rules):
-- NOSUPERUSER, NOCREATEDB, NOCREATEROLE and NOBYPASSRLS on every role.
-- =====================================================================

SET lock_timeout = '2s';

-- ---------------------------------------------------------------------
-- 1. Service roles: the ones not named after a business schema.
-- ---------------------------------------------------------------------
DO $$
DECLARE
  r record;
BEGIN
  FOR r IN
    SELECT * FROM (VALUES
      -- name,               canlogin, connlimit (§13.4 pool_size)
      ('migrator',           true,      8),
      ('app_relay',          true,      1),
      ('app_audit_chainer',  true,      1),
      ('app_platform',       true,      2),
      ('reporting_reader',   true,      3),
      ('audit_reader',       true,      3),
      ('ops_operator',       true,      3)
    ) AS t(name, canlogin, connlimit)
  LOOP
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = r.name) THEN
      EXECUTE format(
        'CREATE ROLE %I %s CONNECTION LIMIT %s',
        r.name,
        CASE WHEN r.canlogin THEN 'LOGIN' ELSE 'NOLOGIN' END,
        r.connlimit
      );
    END IF;
  END LOOP;
END $$;

-- ---------------------------------------------------------------------
-- 2. The sixteen module pairs (§12.2): owner_{schema} NOLOGIN owns the
--    tables and functions, app_{schema} LOGIN holds DML on its own schema.
--    CONNECTION LIMIT is the §13.4 pool_size of the matching role.
-- ---------------------------------------------------------------------
DO $$
DECLARE
  m record;
BEGIN
  FOR m IN
    SELECT * FROM (VALUES
      ('identity',      7),
      ('tenancy',       3),
      ('academic',      2),
      ('cohort',        3),
      ('facilities',    3),
      ('attendance',    3),
      ('qbank',         3),
      ('exam',         14),
      ('aigrading',     3),
      ('integrity',     7),
      ('payment',       3),
      ('conversation',  3),
      ('files',         3),
      ('notification',  3),
      ('reporting',     1),
      ('kernel',        4)
    ) AS t(schema_name, pool_size)
  LOOP
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'owner_' || m.schema_name) THEN
      EXECUTE format('CREATE ROLE %I NOLOGIN', 'owner_' || m.schema_name);
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'app_' || m.schema_name) THEN
      EXECUTE format('CREATE ROLE %I LOGIN CONNECTION LIMIT %s',
                     'app_' || m.schema_name, m.pool_size);
    END IF;
  END LOOP;
END $$;

-- ---------------------------------------------------------------------
-- 3. Re-assert the attributes on every project role, so a role that already
--    existed with a wrong attribute is corrected rather than trusted.
-- ---------------------------------------------------------------------
DO $$
DECLARE
  r record;
BEGIN
  FOR r IN
    SELECT rolname FROM pg_roles
     WHERE rolname = 'migrator'
        OR rolname LIKE 'owner\_%'
        OR rolname LIKE 'app\_%'
        OR rolname IN ('reporting_reader', 'audit_reader', 'ops_operator')
  LOOP
    EXECUTE format(
      'ALTER ROLE %I NOSUPERUSER NOBYPASSRLS NOCREATEDB NOCREATEROLE',
      r.rolname
    );
  END LOOP;
END $$;

-- ---------------------------------------------------------------------
-- 4. `migrator` impersonates the module owners (§12.2: "Impersonates owner_*").
--    Membership is what lets a migrator-run statement create an object that
--    the NOLOGIN owner will own.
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
    EXECUTE format('GRANT %I TO migrator', 'owner_' || s);
  END LOOP;
END $$;

-- ---------------------------------------------------------------------
-- 5. Assertion: the two invariants that make every other grant meaningful.
-- ---------------------------------------------------------------------
DO $$
DECLARE
  bad int;
BEGIN
  SELECT count(*) INTO bad
    FROM pg_roles
   WHERE (rolname = 'migrator'
          OR rolname LIKE 'owner\_%'
          OR rolname LIKE 'app\_%'
          OR rolname IN ('reporting_reader', 'audit_reader', 'ops_operator'))
     AND (rolsuper OR rolbypassrls OR rolcreatedb OR rolcreaterole);
  IF bad > 0 THEN
    RAISE EXCEPTION '% project role(s) carry SUPERUSER/BYPASSRLS/CREATEDB/CREATEROLE', bad;
  END IF;

  SELECT count(*) INTO bad
    FROM pg_roles
   WHERE (rolname LIKE 'owner\_%' OR rolname IN ('owner_identity'))
     AND rolcanlogin;
  IF bad > 0 THEN
    RAISE EXCEPTION '% owner_* role(s) can log in (§12.2 requires NOLOGIN)', bad;
  END IF;

  RAISE NOTICE 'platform roles: attributes and NOLOGIN owners verified';
END $$;
