-- =====================================================================
-- V202701011020__expand_kernel_ensure_job_schedule
-- PF-T16 / KRN-09: idempotent registration of a recurring job schedule.
--
-- EXECUTOR: `migrator`.
--
-- `kernel.schedule_job` upserts and always rewrites `due_at`, so calling it on
-- every scheduler start would postpone an existing recurrence. The maintenance
-- scheduler needs "insert only when absent" for each tenant and job; app_kernel
-- holds no table privilege on `kernel.job_schedule` (least privilege, SAD
-- §12.2), so the check lives in an owner-rights SECURITY DEFINER function that
-- returns whether a new row was created.
--
-- The tenant comes from the transaction-local `app.tenant_id` GUC, never from a
-- parameter (same rule as `kernel.schedule_job`). EXECUTE is granted to
-- `app_kernel` only.
-- =====================================================================

SET LOCAL lock_timeout = '2s';

CREATE OR REPLACE FUNCTION kernel.ensure_job_schedule(
  p_module      text,
  p_job_type    text,
  p_due_at      timestamptz,
  p_payload     jsonb DEFAULT '{}'::jsonb,
  p_recurrence  interval DEFAULT NULL,
  p_unique_key  text DEFAULT NULL
) RETURNS boolean LANGUAGE plpgsql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
DECLARE
  v_tenant uuid := NULLIF(current_setting('app.tenant_id', true), '')::uuid;
  v_id     uuid;
BEGIN
  IF v_tenant IS NULL THEN
    RAISE EXCEPTION 'kernel.ensure_job_schedule requires a tenant context'
      USING ERRCODE = 'insufficient_privilege';
  END IF;
  IF p_module IS NULL OR p_module !~ '^[a-z][a-z0-9_]*$' THEN
    RAISE EXCEPTION 'invalid module name: %', p_module;
  END IF;
  IF p_job_type IS NULL OR p_job_type !~ '^[a-z][a-z0-9_]*$' THEN
    RAISE EXCEPTION 'invalid job type: %', p_job_type;
  END IF;
  IF p_due_at IS NULL THEN
    RAISE EXCEPTION 'due_at is required';
  END IF;
  IF p_recurrence IS NOT NULL AND p_recurrence <= interval '0' THEN
    RAISE EXCEPTION 'recurrence_interval must be positive';
  END IF;

  IF p_unique_key IS NULL THEN
    INSERT INTO kernel.job_schedule
      (id, tenant_id, module, job_type, payload, unique_key, due_at, recurrence_interval)
    VALUES
      (gen_random_uuid(), v_tenant, p_module, p_job_type,
       coalesce(p_payload, '{}'::jsonb), NULL, p_due_at, p_recurrence)
    RETURNING id INTO v_id;
    RETURN true;
  END IF;

  INSERT INTO kernel.job_schedule
    (id, tenant_id, module, job_type, payload, unique_key, due_at, recurrence_interval)
  VALUES
    (gen_random_uuid(), v_tenant, p_module, p_job_type,
     coalesce(p_payload, '{}'::jsonb), p_unique_key, p_due_at, p_recurrence)
  ON CONFLICT (tenant_id, module, unique_key) WHERE unique_key IS NOT NULL
  DO NOTHING
  RETURNING id INTO v_id;

  RETURN v_id IS NOT NULL;
END $$;

ALTER FUNCTION kernel.ensure_job_schedule(text, text, timestamptz, jsonb, interval, text)
  OWNER TO owner_kernel;
REVOKE ALL ON FUNCTION kernel.ensure_job_schedule(text, text, timestamptz, jsonb, interval, text)
  FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kernel.ensure_job_schedule(text, text, timestamptz, jsonb, interval, text)
  TO app_kernel;

-- ---------------------------------------------------------------------
-- Assertion: pinned owner-rights definer function of owner_kernel, EXECUTE
-- for app_kernel only, nothing for PUBLIC.
-- ---------------------------------------------------------------------
DO $$
BEGIN
  IF NOT EXISTS (
    SELECT 1 FROM pg_proc p JOIN pg_namespace s ON s.oid = p.pronamespace
     WHERE s.nspname = 'kernel' AND p.proname = 'ensure_job_schedule'
       AND p.prosecdef
       AND pg_get_userbyid(p.proowner) = 'owner_kernel'
       AND EXISTS (
         SELECT 1 FROM unnest(coalesce(p.proconfig, ARRAY[]::text[])) c
          WHERE c LIKE 'search_path=%pg_temp'
       )
  ) THEN
    RAISE EXCEPTION 'kernel.ensure_job_schedule is not a pinned owner_kernel definer function';
  END IF;

  IF has_function_privilege(
       'public',
       'kernel.ensure_job_schedule(text, text, timestamptz, jsonb, interval, text)',
       'EXECUTE') THEN
    RAISE EXCEPTION 'PUBLIC can execute kernel.ensure_job_schedule';
  END IF;

  IF NOT has_function_privilege(
           'app_kernel',
           'kernel.ensure_job_schedule(text, text, timestamptz, jsonb, interval, text)',
           'EXECUTE') THEN
    RAISE EXCEPTION 'app_kernel cannot execute kernel.ensure_job_schedule';
  END IF;

  RAISE NOTICE 'kernel.ensure_job_schedule: owner_kernel, EXECUTE for app_kernel only';
END $$;
