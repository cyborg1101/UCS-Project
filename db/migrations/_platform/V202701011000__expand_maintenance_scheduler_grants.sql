-- =====================================================================
-- V202701011000__expand_maintenance_scheduler_grants
-- PF-T16 / KRN-09, KRN-10: the jobs-role runner executes the platform
-- maintenance functions through the `app_kernel` pool (SAD §13.4: the `jobs`
-- role opens `app_kernel` and `app_identity`, never `app_relay` or `migrator`).
--
-- EXECUTOR: `migrator`.
--
-- V202612061020 / V202612061030 grant `audit.ensure_month_partition` and
-- `messaging.ensure_month_partition` to `migrator` only, and V202612261000 /
-- V202612291010 grant the messaging purge functions to `app_relay` only.
-- ISSUE-AUDIT-03 / ISSUE-AUDIT-12 (Medium, security review of PF-T11) record
-- that wiring a runtime scheduler to `migrator` violates SAD §12.2 least
-- privilege and that the fix is a forward migration granting EXECUTE to a
-- least-privilege runtime role. `app_kernel` is that role: the scheduler/jobs
-- pool (`DEC-PF-12`), not a member of any `owner_*` and without BYPASSRLS.
-- The functions are SECURITY DEFINER and pin `search_path`; these grants add
-- EXECUTE only and remove nothing.
-- =====================================================================

SET LOCAL lock_timeout = '2s';

GRANT EXECUTE ON FUNCTION audit.ensure_month_partition(timestamptz) TO app_kernel;
GRANT EXECUTE ON FUNCTION messaging.ensure_month_partition(timestamptz) TO app_kernel;
GRANT EXECUTE ON FUNCTION messaging.purge_event_dedup(timestamptz, int) TO app_kernel;
GRANT EXECUTE ON FUNCTION messaging.purge_event_log(timestamptz, int) TO app_kernel;
GRANT EXECUTE ON FUNCTION messaging.purge_outbox(text, timestamptz, int) TO app_kernel;
GRANT EXECUTE ON FUNCTION messaging.purge_dead_letter(text, timestamptz, int) TO app_kernel;
GRANT EXECUTE ON FUNCTION kernel.purge_dead_letter(timestamptz, int) TO app_kernel;

-- ---------------------------------------------------------------------
-- Assertion: app_kernel holds EXECUTE on exactly the seven maintenance
-- functions and PUBLIC holds none of them.
-- ---------------------------------------------------------------------
DO $$
DECLARE
  n int;
BEGIN
  SELECT count(*) INTO n
    FROM unnest(ARRAY[
      'audit.ensure_month_partition(timestamptz)',
      'messaging.ensure_month_partition(timestamptz)',
      'messaging.purge_event_dedup(timestamptz,int)',
      'messaging.purge_event_log(timestamptz,int)',
      'messaging.purge_outbox(text,timestamptz,int)',
      'messaging.purge_dead_letter(text,timestamptz,int)',
      'kernel.purge_dead_letter(timestamptz,int)'
    ]) AS f
   WHERE has_function_privilege('app_kernel', f::regprocedure, 'EXECUTE');
  IF n <> 7 THEN
    RAISE EXCEPTION 'app_kernel holds EXECUTE on % of 7 maintenance functions', n;
  END IF;

  SELECT count(*) INTO n
    FROM unnest(ARRAY[
      'audit.ensure_month_partition(timestamptz)',
      'messaging.ensure_month_partition(timestamptz)',
      'messaging.purge_event_dedup(timestamptz,int)',
      'messaging.purge_event_log(timestamptz,int)',
      'messaging.purge_outbox(text,timestamptz,int)',
      'messaging.purge_dead_letter(text,timestamptz,int)',
      'kernel.purge_dead_letter(timestamptz,int)'
    ]) AS f
   WHERE has_function_privilege('public', f::regprocedure, 'EXECUTE');
  IF n <> 0 THEN
    RAISE EXCEPTION '% maintenance function(s) executable by PUBLIC', n;
  END IF;

  RAISE NOTICE 'maintenance scheduler: maintenance functions executable by app_kernel';
END $$;
