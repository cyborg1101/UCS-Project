-- =====================================================================
-- 0009_public_schema_hardening  (runs as migrator)
--
-- Forward-only corrective migration for the Phase 0 §3.4 audit
-- (SECURITY DEFINER functions and PostgreSQL schema privileges).
--
-- Findings confirmed against the live catalog, not against the migration
-- text:
--
--   F-3.4-a  `public` schema ACL is `{pg_database_owner=UC/PUBLIC}=U/PUBLIC`.
--            No migration in this repository ever revoked CREATE on schema
--            `public` from PUBLIC. The current absence of that privilege is
--            therefore an *inherited server default*, not a project
--            guarantee.
--
--            PostgreSQL 15 changed the default: `public` is owned by
--            pg_database_owner and CREATE is no longer granted to PUBLIC.
--            A cluster created at 15+ is safe by accident; a cluster
--            *upgraded* from 14 or earlier keeps the old ACL
--            (`=UC/pg_database_owner`), because pg_upgrade preserves
--            catalog ACLs. The supported floor here is 16+, so every fresh
--            install happens to be safe today — which is exactly the
--            assumption this migration removes. Revoking explicitly makes
--            the guarantee independent of install/upgrade history.
--
--   F-3.4-b  40 of the 42 project SECURITY DEFINER functions pin a
--            search_path that does not mention pg_temp. In PostgreSQL the
--            temporary schema is searched FIRST when it is absent from
--            search_path, so an unqualified relation reference inside a
--            SECURITY DEFINER body resolves to an attacker-created temp
--            table. This was reproduced on the live cluster before writing
--            this migration (a temp table shadowed a real table and the
--            definer function returned the attacker row).
--
--            All current bodies happen to qualify their relations, so no
--            exploit exists today. The danger is that safety rests on every
--            future author remembering to qualify: one unqualified
--            `FROM item` in a new definer function silently re-opens it.
--            Appending `pg_temp` explicitly to the END of search_path makes
--            temp resolution the last resort instead of the first, which is
--            the configuration PostgreSQL documents as safe.
--
-- Without the fix, function bodies also resolve unqualified helper calls
-- (gen_random_uuid / digest / hmac, all in `public` via pgcrypto) through
-- the same first-searched temp schema.
--
-- What this migration deliberately does NOT do:
--   * it does not rewrite function bodies (no blanket search/replace —
--     all existing relation references are already schema-qualified);
--   * it does not grant EXECUTE to anyone, and it does not touch any
--     existing EXECUTE/table grant (verified: ACLs are byte-identical
--     before and after the re-pin);
--   * it does not change owners, policies, RLS, or role attributes;
--   * it does not revoke USAGE on `public` (pgcrypto lives there and
--     unqualified helper calls still need it).
--
-- Every step is idempotent, so re-running against an already-hardened
-- database is a no-op.
-- =====================================================================

-- ---------------------------------------------------------------------
-- F-3.4-a: PUBLIC must not be able to create objects in `public`.
--
-- Authority to create stays with pg_database_owner (migrator is a member),
-- so migrations and test-template rebuilds keep working. USAGE stays.
-- ---------------------------------------------------------------------
REVOKE CREATE ON SCHEMA public FROM PUBLIC;

-- Belt-and-braces: an explicit revoke also neutralises any direct grant
-- that a hand-run statement may have added to a runtime role.
DO $$
DECLARE
  r text;
BEGIN
  FOREACH r IN ARRAY ARRAY[
    'app_sample', 'app_relay', 'app_audit_chainer', 'app_kernel',
    'reporting_reader'
  ]
  LOOP
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = r) THEN
      EXECUTE format('REVOKE CREATE ON SCHEMA public FROM %I', r);
    END IF;
  END LOOP;
END $$;

-- ---------------------------------------------------------------------
-- F-3.4-b: append pg_temp to the end of every SECURITY DEFINER search_path.
--
-- ALTER FUNCTION ... SET may only be issued by the function owner, and the
-- definer functions are distributed across five owner roles (migrator,
-- owner_kernel, owner_sample, relay_reader, consumer_reader). migrator is a
-- member of every owner role, so it switches to the owner for each
-- statement and switches back afterwards.
--
-- A function with no pinned search_path aborts the migration instead of
-- being skipped: silently leaving one behind would defeat the whole point.
-- ---------------------------------------------------------------------
DO $$
DECLARE
  fn    record;
  cfg   text;
  sp    text;
  total int := 0;
  done  int := 0;
BEGIN
  FOR fn IN
    SELECT p.oid::regprocedure::text                AS signature,
           pg_get_userbyid(p.proowner)              AS owner,
           array_to_string(p.proconfig, ',')        AS config
      FROM pg_proc p
      JOIN pg_namespace n ON n.oid = p.pronamespace
     WHERE p.prosecdef
       AND n.nspname IN ('sample', 'audit', 'messaging', 'kernel', 'platform')
     ORDER BY 1
  LOOP
    total := total + 1;
    cfg   := fn.config;

    IF cfg IS NULL OR cfg NOT LIKE '%search_path=%' THEN
      RAISE EXCEPTION
        'SECURITY DEFINER function % has no pinned search_path; refusing to continue',
        fn.signature;
    END IF;

    -- Already hardened? Nothing to do (idempotent re-run).
    IF cfg LIKE '%pg_temp%' THEN
      CONTINUE;
    END IF;

    -- "search_path=audit, public" -> "audit, public"
    sp := btrim(replace(split_part(cfg, 'search_path=', 2), '"', ''));
    IF sp = '' THEN
      RAISE EXCEPTION 'cannot derive search_path for %', fn.signature;
    END IF;

    EXECUTE format('SET LOCAL ROLE %I', fn.owner);
    EXECUTE format('ALTER FUNCTION %s SET search_path = %s, pg_temp',
                   fn.signature, sp);
    RESET ROLE;

    done := done + 1;
  END LOOP;

  RAISE NOTICE '0009: re-pinned % of % SECURITY DEFINER functions', done, total;
END $$;

-- ---------------------------------------------------------------------
-- F-3.4-c: messaging.outbox_unpublished_age builds SQL from a caller-supplied
-- schema name. format('%I') already quotes it, so this was never injectable,
-- but any lower-case identifier was accepted, which let app_relay measure
-- tables in schemas it could not otherwise read. Constrain the argument to
-- the identifier shape the worker actually uses and re-assert the safe
-- search_path in the same definition (CREATE OR REPLACE drops the previous
-- SET clause, so it must be restated here).
--
-- CREATE OR REPLACE keeps the owner and the existing EXECUTE grants.
-- ---------------------------------------------------------------------
CREATE OR REPLACE FUNCTION messaging.outbox_unpublished_age(p_schema text)
RETURNS interval
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = public, pg_temp
AS $$
DECLARE
  v_age interval;
BEGIN
  IF p_schema IS NULL OR p_schema !~ '^[a-z][a-z0-9_]*$' THEN
    RAISE EXCEPTION 'invalid schema name: %', p_schema
      USING ERRCODE = 'invalid_schema_name';
  END IF;

  EXECUTE format(
    'SELECT max(now() - occurred_at) FROM %I.outbox WHERE published_at IS NULL', p_schema)
    INTO v_age;
  RETURN coalesce(v_age, interval '0');
END
$$;

-- ---------------------------------------------------------------------
-- Assertions: fail the migration (and therefore the deploy) if any
-- invariant above did not actually take effect.
-- ---------------------------------------------------------------------
DO $$
DECLARE
  bad_create  int;
  bad_sp      int;
BEGIN
  IF has_schema_privilege('public', 'public', 'CREATE') THEN
    RAISE EXCEPTION 'PUBLIC still has CREATE on schema public';
  END IF;

  SELECT count(*) INTO bad_create
    FROM pg_roles r
   WHERE r.rolname IN ('app_sample', 'app_relay', 'app_audit_chainer',
                       'app_kernel', 'reporting_reader')
     AND has_schema_privilege(r.oid, 'public', 'CREATE');
  IF bad_create > 0 THEN
    RAISE EXCEPTION '% runtime role(s) still have CREATE on schema public', bad_create;
  END IF;

  SELECT count(*) INTO bad_sp
    FROM pg_proc p
    JOIN pg_namespace n ON n.oid = p.pronamespace
   WHERE p.prosecdef
     AND n.nspname IN ('sample', 'audit', 'messaging', 'kernel', 'platform')
     AND (p.proconfig IS NULL
          OR NOT EXISTS (
               SELECT 1 FROM unnest(p.proconfig) c
                WHERE c LIKE 'search_path=%pg_temp%'
                  AND c NOT LIKE '%pg_temp,%'      -- pg_temp must be LAST
             ));
  IF bad_sp > 0 THEN
    RAISE EXCEPTION '% SECURITY DEFINER function(s) still search pg_temp first', bad_sp;
  END IF;

  RAISE NOTICE '0009: public-schema hardening verified';
END $$;
