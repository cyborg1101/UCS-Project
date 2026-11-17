-- =====================================================================
-- superuser/0002_revoke_public_execute  (runs as superuser)
-- ISSUE-001: the two audit guard functions are owned by postgres, so the
-- migrator-run 0007 migration cannot revoke their implicit PUBLIC EXECUTE.
-- They are trigger/event-trigger functions and are never application call
-- paths, but the acceptance criterion is that no project function remains
-- executable by PUBLIC. This migration closes that last gap.
-- =====================================================================

REVOKE EXECUTE ON FUNCTION audit.forbid_truncate() FROM PUBLIC;
REVOKE EXECUTE ON FUNCTION audit.forbid_audit_drop() FROM PUBLIC;
