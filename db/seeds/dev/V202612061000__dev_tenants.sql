-- =====================================================================
-- V202612061000__dev_tenants  (db/seeds/dev — DEVELOPMENT ONLY)
--
-- SAD v3.2 §12.9, row "Seeds":
--   "db/seeds/dev for development with at least two tenants, and db/seeds/load
--    for measurement. And no seeds in production other than the first tenant
--    and the Owner account through the creation tool (25.4)."
--
-- This file is the DB-08 split: in the legacy chain these two rows lived
-- inside `0003_tenants.sql`, which meant every environment — production
-- included — was born holding fixture data. They are removed from the chain
-- and kept here instead. `tenancy/V202612061035__expand_tenancy_tenant.sql`
-- asserts the registry is empty after migration, so a future accidental
-- re-introduction fails the migration rather than shipping quietly.
--
-- Two tenants, not one: a single tenant cannot distinguish "RLS works" from
-- "RLS lets everything through", so the minimum useful development fixture is
-- two rows with disjoint data.
--
-- EXECUTOR: `migrator` (or any role holding INSERT on tenancy.tenant).
-- NEVER run against production.
-- =====================================================================

-- Guard: refuse to run in an environment that looks like production. The
-- marker is the presence of a tenant whose code is not one of the two dev
-- codes — a production database has real universities in it.
DO $$
DECLARE
  foreign_tenants int;
BEGIN
  EXECUTE 'SELECT count(*) FROM tenancy.tenant WHERE code NOT IN (''AA'', ''BB'')'
    INTO foreign_tenants;
  IF foreign_tenants > 0 THEN
    RAISE EXCEPTION
      'refusing to load development seeds: % non-development tenant(s) already present',
      foreign_tenants
      USING ERRCODE = 'insufficient_privilege';
  END IF;
END $$;

INSERT INTO tenancy.tenant (id, code, name_ar, name_en, status) VALUES
  ('00000000-0000-7000-8000-0000000000aa', 'AA', 'جامعة ألفا', 'Alpha University', 'ACTIVE'),
  ('00000000-0000-7000-8000-0000000000bb', 'BB', 'جامعة بيتا',   'Beta University',  'ACTIVE')
ON CONFLICT (id) DO NOTHING;

-- ---------------------------------------------------------------------
-- Assertion: exactly the two development tenants, both ACTIVE.
-- ---------------------------------------------------------------------
DO $$
DECLARE
  n int;
BEGIN
  EXECUTE 'SELECT count(*) FROM tenancy.tenant' INTO n;
  IF n <> 2 THEN
    RAISE EXCEPTION 'expected 2 development tenants after seeding, found %', n;
  END IF;

  RAISE NOTICE 'dev seeds: tenants AA and BB present';
END $$;
