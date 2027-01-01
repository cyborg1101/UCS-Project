-- =====================================================================
-- V202701011010__expand_kernel_cancel_job_tenant
-- PF-T16 / K-12 (K12-T01.2): `kernel.cancel_job(uuid)` must be scoped to the
-- caller's tenant.
--
-- EXECUTOR: `migrator`.
--
-- `V202612061040__expand_platform_kernel` transferred `kernel.cancel_job` to
-- `owner_kernel`, and the `tenant_isolation` policy of `kernel.job_schedule`
-- carries `OR pg_has_role(current_user, 'owner_kernel', 'member')` so the
-- cross-tenant publisher can read every tenant's queue. A SECURITY DEFINER
-- function owned by `owner_kernel` therefore bypasses the tenant policy, and
-- `cancel_job` deleted any tenant's pending job by id (legacy 0008 scoped the
-- bypass to `relay_reader`, which did not own `cancel_job`). The legacy oracle
-- test K12-T01.2 requires cancellation scoped to the owning tenant.
--
-- Forward-only correction (SAD §12.9; DBM-06 documented redefinition, recorded
-- in `ums-migrate`): the function now requires the `app.tenant_id` context, as
-- `kernel.schedule_job` already does, and deletes only that tenant's row.
-- =====================================================================

SET LOCAL lock_timeout = '2s';

CREATE OR REPLACE FUNCTION kernel.cancel_job(p_id uuid) RETURNS boolean
LANGUAGE plpgsql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
DECLARE
  v_tenant uuid := NULLIF(current_setting('app.tenant_id', true), '')::uuid;
BEGIN
  IF v_tenant IS NULL THEN
    RAISE EXCEPTION 'kernel.cancel_job requires a tenant context'
      USING ERRCODE = 'insufficient_privilege';
  END IF;
  DELETE FROM kernel.job_schedule
   WHERE id = p_id
     AND tenant_id = v_tenant
     AND due_at > now();
  RETURN FOUND;
END $$;

ALTER FUNCTION kernel.cancel_job(uuid) OWNER TO owner_kernel;
REVOKE ALL ON FUNCTION kernel.cancel_job(uuid) FROM PUBLIC;

-- ---------------------------------------------------------------------
-- Assertion: the corrected function is still a pinned owner-rights definer
-- function of owner_kernel and PUBLIC cannot execute it.
-- ---------------------------------------------------------------------
DO $$
BEGIN
  IF NOT EXISTS (
    SELECT 1 FROM pg_proc p JOIN pg_namespace s ON s.oid = p.pronamespace
     WHERE s.nspname = 'kernel' AND p.proname = 'cancel_job'
       AND p.prosecdef
       AND pg_get_userbyid(p.proowner) = 'owner_kernel'
       AND EXISTS (
         SELECT 1 FROM unnest(coalesce(p.proconfig, ARRAY[]::text[])) c
          WHERE c LIKE 'search_path=%pg_temp'
       )
  ) THEN
    RAISE EXCEPTION 'kernel.cancel_job is not a pinned owner_kernel definer function';
  END IF;

  IF has_function_privilege('public', 'kernel.cancel_job(uuid)', 'EXECUTE') THEN
    RAISE EXCEPTION 'PUBLIC can execute kernel.cancel_job';
  END IF;

  RAISE NOTICE 'kernel.cancel_job: tenant scoped, owner_kernel, no PUBLIC execute';
END $$;
