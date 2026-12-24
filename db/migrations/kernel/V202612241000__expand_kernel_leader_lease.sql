-- =====================================================================
-- V202612241000__expand_kernel_leader_lease
-- SAD v3.2 §13.2 (epoch-fenced leader leases; no session locks or
-- LISTEN/NOTIFY), §12.2 (FORCE RLS on every business table) and
-- DEC-PF-12 / ADR-49 (the audit chainer lease lives in `kernel.leader_lease`
-- via the scheduler's `app_kernel` pool).
--
-- EXECUTOR: `migrator`.
--
-- `kernel.leader_lease` is a global (not tenant-scoped) table keyed by the
-- lease name, so there is no `tenant_id` column or tenant-leading index; the
-- owner-only policy keeps every row private to `owner_kernel`, and app roles
-- reach it only through the three SECURITY DEFINER functions below.
-- =====================================================================

SET LOCAL lock_timeout = '2s';

-- ---------------------------------------------------------------------
-- 1. The lease table. `epoch` is bumped on every successful acquire and
--    fences a previous holder out: renew/release check the epoch, and a
--    live lease cannot be taken over by another holder.
-- ---------------------------------------------------------------------
CREATE TABLE kernel.leader_lease (
  name        text PRIMARY KEY,
  epoch       bigint NOT NULL DEFAULT 0,
  owner       text,
  acquired_at timestamptz,
  expires_at  timestamptz,
  CONSTRAINT leader_lease_name_format
    CHECK (name ~ '^[a-z][a-z0-9_.-]{0,63}$'),
  CONSTRAINT leader_lease_owner_format
    CHECK (owner IS NULL OR owner ~ '^[^[:space:]]{1,128}$')
);

ALTER TABLE kernel.leader_lease ENABLE ROW LEVEL SECURITY;
ALTER TABLE kernel.leader_lease FORCE ROW LEVEL SECURITY;
CREATE POLICY owner_only ON kernel.leader_lease
  USING  (pg_has_role(current_user, 'owner_kernel', 'member'))
  WITH CHECK (pg_has_role(current_user, 'owner_kernel', 'member'));

-- ---------------------------------------------------------------------
-- 2. Lease functions. All three are SECURITY DEFINER so `app_kernel`
--    never needs a table grant; each pins its search_path per DEC-13.
-- ---------------------------------------------------------------------

-- Acquire (or take over an expired) lease. Returns the new epoch, or NULL
-- when another live holder owns the lease.
CREATE OR REPLACE FUNCTION kernel.acquire_lease(
  p_name        text,
  p_holder      text,
  p_ttl_seconds int
) RETURNS bigint LANGUAGE plpgsql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
DECLARE
  v_epoch bigint;
BEGIN
  IF p_name IS NULL OR p_name !~ '^[a-z][a-z0-9_.-]{0,63}$' THEN
    RAISE EXCEPTION 'invalid lease name'
      USING ERRCODE = 'invalid_parameter_value';
  END IF;
  IF p_holder IS NULL OR p_holder !~ '^[^[:space:]]{1,128}$' THEN
    RAISE EXCEPTION 'invalid lease holder'
      USING ERRCODE = 'invalid_parameter_value';
  END IF;
  IF p_ttl_seconds IS NULL OR p_ttl_seconds <= 0 THEN
    RAISE EXCEPTION 'lease ttl must be positive'
      USING ERRCODE = 'invalid_parameter_value';
  END IF;

  INSERT INTO kernel.leader_lease (name, epoch, owner, acquired_at, expires_at)
  VALUES (p_name, 1, p_holder, now(), now() + make_interval(secs => p_ttl_seconds))
  ON CONFLICT (name) DO UPDATE SET
         epoch       = kernel.leader_lease.epoch + 1,
         owner       = EXCLUDED.owner,
         acquired_at = EXCLUDED.acquired_at,
         expires_at  = EXCLUDED.expires_at
   WHERE kernel.leader_lease.expires_at IS NULL
      OR kernel.leader_lease.expires_at < now()
      OR kernel.leader_lease.owner = p_holder
  RETURNING epoch INTO v_epoch;

  RETURN v_epoch;
END $$;
REVOKE ALL ON FUNCTION kernel.acquire_lease(text, text, int) FROM PUBLIC;

-- Renew while the epoch is current and the lease has not expired.
CREATE OR REPLACE FUNCTION kernel.renew_lease(
  p_name        text,
  p_epoch       bigint,
  p_ttl_seconds int
) RETURNS boolean LANGUAGE sql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
  WITH r AS (
    UPDATE kernel.leader_lease SET
           expires_at = now() + make_interval(secs => p_ttl_seconds)
     WHERE name = p_name
       AND epoch = p_epoch
       AND owner IS NOT NULL
       AND expires_at > now()
     RETURNING 1
  )
  SELECT EXISTS (SELECT 1 FROM r)
$$;
REVOKE ALL ON FUNCTION kernel.renew_lease(text, bigint, int) FROM PUBLIC;

-- Release while the epoch is current. False means the caller was fenced.
CREATE OR REPLACE FUNCTION kernel.release_lease(
  p_name  text,
  p_epoch bigint
) RETURNS boolean LANGUAGE sql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
  WITH r AS (
    UPDATE kernel.leader_lease SET expires_at = now()
     WHERE name = p_name
       AND epoch = p_epoch
     RETURNING 1
  )
  SELECT EXISTS (SELECT 1 FROM r)
$$;
REVOKE ALL ON FUNCTION kernel.release_lease(text, bigint) FROM PUBLIC;

-- ---------------------------------------------------------------------
-- 3. Ownership and explicit EXECUTE surface (§12.2): owner_kernel owns the
--    table and functions; only `app_kernel` (and `migrator` for schema
--    control) holds EXECUTE; no app role holds table privileges.
-- ---------------------------------------------------------------------
ALTER TABLE kernel.leader_lease OWNER TO owner_kernel;

ALTER FUNCTION kernel.acquire_lease(text, text, int) OWNER TO owner_kernel;
ALTER FUNCTION kernel.renew_lease(text, bigint, int) OWNER TO owner_kernel;
ALTER FUNCTION kernel.release_lease(text, bigint) OWNER TO owner_kernel;

REVOKE ALL ON kernel.leader_lease FROM PUBLIC;

GRANT EXECUTE ON FUNCTION kernel.acquire_lease(text, text, int) TO app_kernel;
GRANT EXECUTE ON FUNCTION kernel.renew_lease(text, bigint, int)   TO app_kernel;
GRANT EXECUTE ON FUNCTION kernel.release_lease(text, bigint)      TO app_kernel;

-- migrator keeps schema control for later corrective migrations.
GRANT ALL ON ALL TABLES IN SCHEMA kernel TO migrator;
GRANT ALL ON ALL FUNCTIONS IN SCHEMA kernel TO migrator;

-- ---------------------------------------------------------------------
-- 4. Assertions: FORCE RLS on the new table, no PUBLIC-executable kernel
--    function, lease functions pinned to the DEC-13 search_path.
-- ---------------------------------------------------------------------
DO $$
DECLARE
  n int;
BEGIN
  IF EXISTS (
    SELECT 1 FROM pg_class c JOIN pg_namespace s ON s.oid = c.relnamespace
     WHERE s.nspname = 'kernel' AND c.relname = 'leader_lease'
       AND (NOT c.relrowsecurity OR NOT c.relforcerowsecurity)
  ) THEN
    RAISE EXCEPTION 'kernel.leader_lease without ENABLE+FORCE RLS (§12.2)';
  END IF;

  SELECT count(*) INTO n
    FROM pg_proc p JOIN pg_namespace s ON s.oid = p.pronamespace
   WHERE s.nspname = 'kernel' AND has_function_privilege('public', p.oid, 'EXECUTE');
  IF n > 0 THEN
    RAISE EXCEPTION '% kernel function(s) still executable by PUBLIC', n;
  END IF;

  SELECT count(*) INTO n
    FROM pg_proc p JOIN pg_namespace s ON s.oid = p.pronamespace
   WHERE s.nspname = 'kernel' AND p.prosecdef
     AND p.proname IN ('acquire_lease', 'renew_lease', 'release_lease')
     AND NOT EXISTS (
       SELECT 1 FROM unnest(coalesce(p.proconfig, ARRAY[]::text[])) c
        WHERE c LIKE 'search_path=%pg_temp'
     );
  IF n > 0 THEN
    RAISE EXCEPTION '% lease function(s) without a pinned pg_temp path', n;
  END IF;

  RAISE NOTICE 'platform kernel: leader_lease and lease functions installed';
END $$;
