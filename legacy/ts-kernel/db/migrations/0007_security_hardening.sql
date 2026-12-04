-- =====================================================================
-- 0007_security_hardening  (runs as migrator)
--
-- Corrective migration for the Phase 0 security findings:
--   ISSUE-001  PostgreSQL grants EXECUTE on every new function to PUBLIC.
--   ISSUE-002  reporting_reader was granted INSERT on sample.item.
--   ISSUE-006  audit.verify_chain() ignored the chain state before p_from.
--
-- This migration only changes privileges and replaces verify_chain(). It does
-- not alter table definitions, RLS policies, roles, or data.
-- =====================================================================

-- ---------------------------------------------------------------------
-- ISSUE-001: revoke the implicit PUBLIC EXECUTE on every project function
-- and make the revocation the default for functions migrator creates later.
--
-- Explicit role grants are re-asserted below. Note that REVOKE ... ON ALL
-- FUNCTIONS also reports a warning for functions owned by postgres (the
-- superuser audit guards). Those functions are trigger/event-trigger
-- functions, not application call paths, and PostgreSQL only lets their
-- owner revoke their ACL; the warning is expected and harmless.
-- ---------------------------------------------------------------------
REVOKE EXECUTE ON ALL FUNCTIONS IN SCHEMA platform FROM PUBLIC;
REVOKE EXECUTE ON ALL FUNCTIONS IN SCHEMA audit    FROM PUBLIC;
REVOKE EXECUTE ON ALL FUNCTIONS IN SCHEMA messaging FROM PUBLIC;
REVOKE EXECUTE ON ALL FUNCTIONS IN SCHEMA kernel   FROM PUBLIC;
REVOKE EXECUTE ON ALL FUNCTIONS IN SCHEMA sample   FROM PUBLIC;

ALTER DEFAULT PRIVILEGES FOR ROLE migrator IN SCHEMA platform
  REVOKE EXECUTE ON FUNCTIONS FROM PUBLIC;
ALTER DEFAULT PRIVILEGES FOR ROLE migrator IN SCHEMA audit
  REVOKE EXECUTE ON FUNCTIONS FROM PUBLIC;
ALTER DEFAULT PRIVILEGES FOR ROLE migrator IN SCHEMA messaging
  REVOKE EXECUTE ON FUNCTIONS FROM PUBLIC;
ALTER DEFAULT PRIVILEGES FOR ROLE migrator IN SCHEMA kernel
  REVOKE EXECUTE ON FUNCTIONS FROM PUBLIC;
ALTER DEFAULT PRIVILEGES FOR ROLE migrator IN SCHEMA sample
  REVOKE EXECUTE ON FUNCTIONS FROM PUBLIC;

-- ---------------------------------------------------------------------
-- ISSUE-002: reporting_reader is a read-only role.
--
-- Catalog check before writing this migration found exactly one write grant
-- to reporting_reader: INSERT on sample.item. The broad write revoke below
-- also closes any equivalent grant that may have been added since, while the
-- SELECT grants on platform.tenant, audit.audit_entry and sample.item stay
-- untouched. The assertion makes a future accidental write grant fail the
-- migration instead of silently leaving the reporting role writable.
-- ---------------------------------------------------------------------
REVOKE INSERT, UPDATE, DELETE, TRUNCATE, REFERENCES, TRIGGER
  ON ALL TABLES IN SCHEMA sample, audit, platform
  FROM reporting_reader;
REVOKE INSERT, UPDATE, DELETE, TRUNCATE, REFERENCES, TRIGGER
  ON sample.item
  FROM reporting_reader;
REVOKE ALL PRIVILEGES ON ALL SEQUENCES IN SCHEMA sample FROM reporting_reader;

GRANT SELECT ON sample.item TO reporting_reader;

DO $$
DECLARE
  t record;
BEGIN
  FOR t IN
    SELECT c.oid, n.nspname || '.' || c.relname AS qualified_name
      FROM pg_class c
      JOIN pg_namespace n ON n.oid = c.relnamespace
     WHERE n.nspname IN ('sample', 'audit', 'platform')
       AND c.relkind IN ('r', 'p')
  LOOP
    IF has_table_privilege('reporting_reader', t.oid, 'INSERT')
       OR has_table_privilege('reporting_reader', t.oid, 'UPDATE')
       OR has_table_privilege('reporting_reader', t.oid, 'DELETE')
       OR has_table_privilege('reporting_reader', t.oid, 'TRUNCATE')
       OR has_table_privilege('reporting_reader', t.oid, 'REFERENCES')
       OR has_table_privilege('reporting_reader', t.oid, 'TRIGGER')
    THEN
      RAISE EXCEPTION
        'ISSUE-002 regression: reporting_reader still has a write privilege on %',
        t.qualified_name
        USING ERRCODE = 'insufficient_privilege';
    END IF;
  END LOOP;
END $$;

-- ---------------------------------------------------------------------
-- ISSUE-006: verify a chain segment correctly.
--
-- A segment starting at p_from > 1 must validate the first row against the
-- stored hash at chain_pos = p_from - 1. The old implementation started with
-- an empty previous hash and also adopted the first row's chain_pos as the
-- expected position, so every mid-chain segment failed deterministically.
--
-- Contract:
--   * start = COALESCE(p_from, 1);
--   * start = 1 uses the empty previous hash; otherwise the prior row's
--     entry_hash is required, and its absence returns 'BROKEN:<start>';
--   * rows are visited in chain_pos order and must be contiguous;
--   * prev_hash and the recomputed sha256(prev || canonical_entry(row)) must
--     match the stored values;
--   * p_to < start returns 'OK';
--   * an empty range also returns 'OK' (documented as vacuous: there was
--     nothing to verify).
--
-- SECURITY DEFINER and search_path are unchanged; the owner remains migrator.
-- ---------------------------------------------------------------------
CREATE OR REPLACE FUNCTION audit.verify_chain(
  p_tenant uuid,
  p_from   bigint DEFAULT NULL,
  p_to     bigint DEFAULT NULL
) RETURNS text
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = audit, public
AS $$
DECLARE
  r       audit.audit_entry;
  v_start bigint := COALESCE(p_from, 1);
  v_prev  bytea;
  v_pos   bigint := v_start;
  v_exp   bytea;
BEGIN
  -- Inverted/empty requested range: nothing to check.
  IF p_to IS NOT NULL AND p_to < v_start THEN
    RETURN 'OK';
  END IF;

  IF v_start = 1 THEN
    v_prev := ''::bytea;
  ELSE
    SELECT ae.entry_hash
      INTO v_prev
      FROM audit.audit_entry ae
     WHERE ae.tenant_id IS NOT DISTINCT FROM p_tenant
       AND ae.chain_pos = v_start - 1
     ORDER BY ae.occurred_at DESC
     LIMIT 1;

    -- A segment cannot be verified without the anchor immediately before it.
    IF NOT FOUND OR v_prev IS NULL THEN
      RETURN 'BROKEN:' || v_start;
    END IF;
  END IF;

  FOR r IN
    SELECT *
      FROM audit.audit_entry
     WHERE tenant_id IS NOT DISTINCT FROM p_tenant
       AND chain_pos IS NOT NULL
       AND chain_pos >= v_start
       AND (p_to IS NULL OR chain_pos <= p_to)
     ORDER BY chain_pos
  LOOP
    IF r.chain_pos <> v_pos THEN
      RETURN 'BROKEN:' || v_pos;
    END IF;

    IF r.prev_hash IS DISTINCT FROM v_prev THEN
      RETURN 'BROKEN:' || r.chain_pos;
    END IF;

    v_exp := sha256(v_prev || convert_to(audit.canonical_entry(r), 'UTF8'));
    IF r.entry_hash IS DISTINCT FROM v_exp THEN
      RETURN 'BROKEN:' || r.chain_pos;
    END IF;

    v_prev := r.entry_hash;
    v_pos  := v_pos + 1;
  END LOOP;

  RETURN 'OK';
END $$;

-- ---------------------------------------------------------------------
-- ISSUE-001: re-assert the intended explicit grants now that PUBLIC has no
-- implicit EXECUTE. These are the same grants installed by 0004/0005/0006,
-- plus app_audit_chainer on verify_chain: k07 calls it as that role and was
-- previously relying on the PUBLIC grant.
-- ---------------------------------------------------------------------

-- audit
GRANT EXECUTE ON FUNCTION audit.append(text, text, uuid, text, jsonb, text)
  TO app_sample, app_relay;
GRANT EXECUTE ON FUNCTION audit.chain_pending(uuid, int)
  TO app_audit_chainer, migrator;
GRANT EXECUTE ON FUNCTION audit.verify_chain(uuid, bigint, bigint)
  TO reporting_reader, migrator, app_audit_chainer;
GRANT EXECUTE ON FUNCTION audit.canonical(jsonb)
  TO app_audit_chainer, reporting_reader, migrator;
GRANT EXECUTE ON FUNCTION audit.ensure_month_partition(timestamptz)
  TO migrator;

-- sample: outbox/aggregate helpers
GRANT EXECUTE ON FUNCTION sample.next_aggregate_seq(uuid, uuid) TO app_sample;
GRANT EXECUTE ON FUNCTION sample.outbox_fetch(int)              TO app_relay;
GRANT EXECUTE ON FUNCTION sample.outbox_ack(uuid[])             TO app_relay;
GRANT EXECUTE ON FUNCTION sample.dlq_replay_aggregate(text, uuid)
  TO app_sample, app_relay;
GRANT EXECUTE ON FUNCTION sample.dlq_skip(uuid, text)           TO app_sample, app_relay;
GRANT EXECUTE ON FUNCTION sample.parked_for_consumer(text)      TO app_sample, app_relay;

-- sample: consumer-state functions
GRANT EXECUTE ON FUNCTION
  sample.consumer_offset(text),
  sample.consumer_ensure(text, bigint),
  sample.consumer_advance(text, bigint),
  sample.consumer_rewind(text, bigint),
  sample.consumer_applied_seq(text, uuid),
  sample.consumer_seen(text, uuid),
  sample.consumer_record(text, uuid, uuid, uuid, bigint, bigint),
  sample.consumer_park(text, uuid, uuid, uuid, bigint, bigint, bigint),
  sample.consumer_is_parked(text, uuid),
  sample.consumer_is_dead(text, uuid, int),
  sample.consumer_release_followers(text, uuid, bigint),
  sample.consumer_dead_letter(text, uuid, uuid, uuid, bigint, jsonb, text, bigint),
  sample.consumer_dead_letters(text),
  sample.consumer_inbox_count(text)
  TO app_sample;

-- messaging
GRANT EXECUTE ON FUNCTION messaging.relay_batch(bigint, jsonb)  TO app_relay;
GRANT EXECUTE ON FUNCTION messaging.acquire_lease(text, int)    TO app_relay;
GRANT EXECUTE ON FUNCTION messaging.renew_lease(bigint, int)    TO app_relay;
GRANT EXECUTE ON FUNCTION messaging.release_lease(bigint)       TO app_relay;
GRANT EXECUTE ON FUNCTION messaging.read_subscribed(text, bigint, int)
  TO app_relay, app_sample;
GRANT EXECUTE ON FUNCTION messaging.subscribe(text, text)       TO app_relay, app_sample;
GRANT EXECUTE ON FUNCTION messaging.max_log_seq()               TO app_sample, app_relay;
GRANT EXECUTE ON FUNCTION messaging.outbox_unpublished_age(text) TO app_relay;
GRANT EXECUTE ON FUNCTION messaging.ensure_month_partition(timestamptz) TO migrator;

-- messaging.current_epoch() is unused by any application role. After the
-- PUBLIC revoke above it is intentionally owner-only (migrator). Do not grant
-- it unless a real caller is introduced.
