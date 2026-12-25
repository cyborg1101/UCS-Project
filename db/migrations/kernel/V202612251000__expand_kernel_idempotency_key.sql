-- =====================================================================
-- V202612251000__expand_kernel_idempotency_key
-- PF-T10 / ums-idempotency (plan 5.9, 6.1; SAD v3.2 11.1, 12.2-12.3;
-- DEC-11 24 h TTL; DEC-PF-05 (a) one table per schema, Kernel copy first).
--
-- EXECUTOR: `migrator`.
-- Table: kernel.idempotency_key(tenant_id, key, request_hash, status,
-- response_status, response_body, created_at, expires_at), PK (tenant_id,key),
-- FORCE RLS with a tenant policy and an owner_all policy for the SECURITY
-- DEFINER purge function. app_kernel holds DML on the table; no other app role
-- and PUBLIC hold any privilege.
-- =====================================================================

SET LOCAL lock_timeout = '2s';

CREATE TABLE kernel.idempotency_key (
  tenant_id       uuid NOT NULL,
  key             text NOT NULL,
  request_hash    bytea NOT NULL CHECK (octet_length(request_hash) = 32),
  status          text NOT NULL CHECK (status IN ('pending', 'completed')),
  response_status integer,
  response_body   bytea,
  created_at      timestamptz NOT NULL DEFAULT now(),
  expires_at      timestamptz NOT NULL,
  PRIMARY KEY (tenant_id, key),
  CONSTRAINT idempotency_key_length CHECK (length(key) BETWEEN 1 AND 255),
  CONSTRAINT idempotency_key_completed CHECK (
    status = 'pending' OR (response_status IS NOT NULL AND response_body IS NOT NULL)
  )
);

ALTER TABLE kernel.idempotency_key ENABLE ROW LEVEL SECURITY;
ALTER TABLE kernel.idempotency_key FORCE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON kernel.idempotency_key
  USING (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid))
  WITH CHECK (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid));

CREATE POLICY owner_all ON kernel.idempotency_key
  TO owner_kernel
  USING (true)
  WITH CHECK (true);

CREATE INDEX idempotency_key_expires_at_idx
  ON kernel.idempotency_key (tenant_id, expires_at);

ALTER TABLE kernel.idempotency_key OWNER TO owner_kernel;

REVOKE ALL ON kernel.idempotency_key FROM PUBLIC;
GRANT SELECT, INSERT, UPDATE, DELETE ON kernel.idempotency_key TO app_kernel;

-- purge_expired: deletes at most p_batch rows whose expires_at <= p_now
-- (injected clock, IDM-06). Owner-rights function owned by owner_kernel; the
-- owner_all policy lets it see every tenant's expired rows.
CREATE FUNCTION kernel.purge_expired_idempotency(p_now timestamptz, p_batch integer)
RETURNS integer LANGUAGE sql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
  WITH doomed AS (
    SELECT tenant_id, key FROM kernel.idempotency_key
     WHERE expires_at <= p_now
     ORDER BY expires_at
     LIMIT greatest(p_batch, 0)
     FOR UPDATE SKIP LOCKED
  ), deleted AS (
    DELETE FROM kernel.idempotency_key k
     USING doomed d
     WHERE k.tenant_id = d.tenant_id AND k.key = d.key
    RETURNING 1
  )
  SELECT count(*)::integer FROM deleted
$$;
ALTER FUNCTION kernel.purge_expired_idempotency(timestamptz, integer) OWNER TO owner_kernel;
REVOKE ALL ON FUNCTION kernel.purge_expired_idempotency(timestamptz, integer) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION kernel.purge_expired_idempotency(timestamptz, integer) TO app_kernel;

-- migrator keeps schema control for later corrective migrations.
GRANT ALL ON ALL TABLES IN SCHEMA kernel TO migrator;
GRANT ALL ON ALL FUNCTIONS IN SCHEMA kernel TO migrator;

DO $$
DECLARE
  n int;
BEGIN
  IF EXISTS (
    SELECT 1 FROM pg_class c JOIN pg_namespace s ON s.oid = c.relnamespace
     WHERE s.nspname = 'kernel' AND c.relname = 'idempotency_key'
       AND (NOT c.relrowsecurity OR NOT c.relforcerowsecurity)
  ) THEN
    RAISE EXCEPTION 'kernel.idempotency_key without ENABLE+FORCE RLS (12.2)';
  END IF;

  IF has_function_privilege('public', 'kernel.purge_expired_idempotency(timestamptz, integer)'::regprocedure, 'EXECUTE') THEN
    RAISE EXCEPTION 'kernel.purge_expired_idempotency executable by PUBLIC';
  END IF;

  IF NOT EXISTS (
    SELECT 1 FROM pg_proc p JOIN pg_namespace s ON s.oid = p.pronamespace
     WHERE s.nspname = 'kernel' AND p.proname = 'purge_expired_idempotency'
       AND p.prosecdef
       AND EXISTS (
         SELECT 1 FROM unnest(coalesce(p.proconfig, ARRAY[]::text[])) c
          WHERE c LIKE 'search_path=%pg_temp'
       )
  ) THEN
    RAISE EXCEPTION 'kernel.purge_expired_idempotency must be a pinned owner-rights function';
  END IF;

  RAISE NOTICE 'platform kernel: idempotency_key table and purge function installed';
END $$;
