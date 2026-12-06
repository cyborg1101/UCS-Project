-- =====================================================================
-- V202612061035__expand_tenancy_tenant
-- SAD v3.2 §6.1 (the tenant registry belongs to the `tenancy` module),
-- §12.3 (tenant isolation), §12.9 (no production seed inside the chain).
--
-- EXECUTOR: `migrator`.
--
-- DEC-05 working value (PENDING-CONFIRM): the tenant registry moves from
-- `platform.tenant` to `tenancy.tenant`. DB-01 finding F-02 records why this
-- is the knowledge-preserving choice: §6.1 names `tenancy` as the owning
-- module, and `platform` is the migration bookkeeping schema in §12.9, not a
-- data schema. Nothing outside this chain referenced `platform.tenant` other
-- than the kernel foreign key, which is re-pointed in
-- V202612061040__expand_platform_kernel.
--
-- DB-01 finding F-03 (correction, DB-04): the legacy table used
-- `ENABLE ROW LEVEL SECURITY` without FORCE and a `USING (true)` policy on
-- every command. `tenancy` is one of the sixteen business schemas, so §12.2
-- requires ENABLE **and** FORCE. The table keeps a permissive *read* policy,
-- because every session must resolve a tenant code to a tenant id before it
-- can set `app.tenant_id`; writes are restricted to `migrator`. FORCE makes
-- that restriction real for the table owner too, which is the point.
--
-- DB-08: the AA/BB development tenants are **not** inserted here. They live in
-- `db/seeds/dev/V202612061000__dev_tenants.sql`. §12.9: "no seeds in
-- production other than the first tenant and the Owner account through the
-- creation tool".
-- =====================================================================

SET LOCAL lock_timeout = '2s';

-- ---------------------------------------------------------------------
-- 1. The registry. `code` is the 2-letter public prefix that AC-039 uses in
--    the public identifier ({tenantCode}{base32(UUIDv7)}{hmac8}).
-- ---------------------------------------------------------------------
CREATE TABLE tenancy.tenant (
  id         uuid PRIMARY KEY,
  code       char(2) NOT NULL UNIQUE,
  name_ar    text NOT NULL,
  name_en    text,
  status     text NOT NULL DEFAULT 'ACTIVE',
  created_at timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT tenant_code_upper CHECK (code = upper(code)),
  CONSTRAINT tenant_status_known CHECK (status IN ('ACTIVE', 'SUSPENDED', 'ARCHIVED'))
);

ALTER TABLE tenancy.tenant ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenancy.tenant FORCE ROW LEVEL SECURITY;

-- Resolving a tenant is a precondition of setting app.tenant_id, so the read
-- policy cannot itself depend on app.tenant_id (that would be circular and
-- would make the first lookup impossible for every role).
CREATE POLICY tenant_directory_select ON tenancy.tenant
  FOR SELECT USING (true);

-- Only the migration role writes the registry. FORCE means this holds even
-- when the statement runs as the table owner.
CREATE POLICY tenant_directory_insert ON tenancy.tenant
  FOR INSERT WITH CHECK (pg_has_role(current_user, 'migrator', 'member'));

CREATE POLICY tenant_directory_update ON tenancy.tenant
  FOR UPDATE USING (pg_has_role(current_user, 'migrator', 'member'))
  WITH CHECK (pg_has_role(current_user, 'migrator', 'member'));

-- ---------------------------------------------------------------------
-- 2. Privileges. Read for every runtime role that must resolve a tenant;
--    write for migrator only.
-- ---------------------------------------------------------------------
REVOKE ALL ON tenancy.tenant FROM PUBLIC;
GRANT SELECT, INSERT, UPDATE ON tenancy.tenant TO migrator;
GRANT SELECT ON tenancy.tenant TO app_platform, reporting_reader, audit_reader;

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
    EXECUTE format('GRANT SELECT ON tenancy.tenant TO %I', 'app_' || s);
  END LOOP;
END $$;

ALTER TABLE tenancy.tenant OWNER TO owner_tenancy;

-- ---------------------------------------------------------------------
-- 3. Assertion: FORCE is on, PUBLIC has nothing, and no seed row exists.
-- ---------------------------------------------------------------------
DO $$
DECLARE
  n int;
BEGIN
  SELECT count(*) INTO n
    FROM pg_class c JOIN pg_namespace s ON s.oid = c.relnamespace
   WHERE s.nspname = 'tenancy' AND c.relname = 'tenant'
     AND (NOT c.relrowsecurity OR NOT c.relforcerowsecurity);
  IF n <> 0 THEN
    RAISE EXCEPTION 'tenancy.tenant is missing ENABLE+FORCE RLS (§12.2)';
  END IF;

  IF has_table_privilege('public', 'tenancy.tenant', 'SELECT') THEN
    RAISE EXCEPTION 'PUBLIC can still read tenancy.tenant';
  END IF;

  EXECUTE 'SELECT count(*) FROM tenancy.tenant' INTO n;
  IF n <> 0 THEN
    RAISE EXCEPTION 'the migration chain seeded % tenant row(s); seeds belong in db/seeds/dev (DB-08)', n;
  END IF;

  RAISE NOTICE 'tenancy.tenant: FORCE RLS on, directory readable, registry empty';
END $$;
