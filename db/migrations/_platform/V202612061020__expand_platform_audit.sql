-- =====================================================================
-- V202612061020__expand_platform_audit
-- SAD v3.2 §14.5 (append-only audit with a per-tenant hash chain), §12.9
-- (bottom of the file: audit lives under `_platform`), §12.2 (SECURITY
-- DEFINER pinning + REVOKE FROM PUBLIC).
--
-- EXECUTOR: `migrator`.
--
-- Ported from `legacy/ts-kernel/db/migrations/0005_audit.sql` with the
-- corrections recorded in docs/where_we_are/what_is_built/rising_up/phase-0-remediation/db-01/reports/db-01-role-inventory.md:
--   * `sample`/`app_sample` grants are gone (DEC-10): the audit surface is
--     granted to the sixteen `app_{schema}` roles instead.
--   * every SECURITY DEFINER body pins `search_path = {schema}, public,
--     pg_temp`. The trailing `pg_temp` is the DEC-13 working value: SAD
--     §12.2's literal `pg_catalog, {schema}` re-opens temp-table shadowing
--     (SD-01), so the knowledge-preserving option is kept and marked
--     PENDING-CONFIRM.
--   * the chain bodies qualify every relation, so `{schema}` on the path is
--     for extension resolution only and adds no privilege.
-- =====================================================================

SET LOCAL lock_timeout = '2s';

-- ---------------------------------------------------------------------
-- 1. Monthly partition helper. Called by audit.append() before every insert,
--    so a row dated into a month with no partition never fails, and rows are
--    never stranded in DEFAULT (which would block a later ATTACH).
-- ---------------------------------------------------------------------
CREATE OR REPLACE FUNCTION audit.ensure_month_partition(p_ts timestamptz) RETURNS void LANGUAGE plpgsql SECURITY DEFINER SET search_path = audit, public, pg_temp AS $$
DECLARE
  v_start date := date_trunc('month', p_ts)::date;
  v_end   date := (date_trunc('month', p_ts) + interval '1 month')::date;
  v_name  text := 'audit_entry_' || to_char(v_start, 'YYYYMM');
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
                  WHERE n.nspname = 'audit' AND c.relname = v_name) THEN
    EXECUTE format(
      'CREATE TABLE audit.%I PARTITION OF audit.audit_entry FOR VALUES FROM (%L) TO (%L)',
      v_name, v_start, v_end);
  END IF;
END $$;
REVOKE ALL ON FUNCTION audit.ensure_month_partition(timestamptz) FROM PUBLIC;

-- ---------------------------------------------------------------------
-- 2. The log itself (§14.5 shape). Partitioned by `occurred_at`, so the
--    primary key has to carry the partition key.
-- ---------------------------------------------------------------------
CREATE TABLE audit.audit_entry (
  seq            bigint GENERATED ALWAYS AS IDENTITY,
  occurred_at    timestamptz NOT NULL DEFAULT now(),
  tenant_id      uuid,
  actor_id       uuid,
  actor_role     text,
  action         text NOT NULL,
  resource_type  text,
  resource_id    uuid,
  purpose        text,
  correlation_id text,
  details        jsonb,
  chain_pos      bigint,
  prev_hash      bytea,
  entry_hash     bytea,
  PRIMARY KEY (occurred_at, seq)
) PARTITION BY RANGE (occurred_at);

-- Indexes lead with the chain key so chain_pending() never sorts.
CREATE INDEX audit_entry_chain_idx ON audit.audit_entry (tenant_id, seq) WHERE chain_pos IS NULL;
CREATE INDEX audit_entry_tenant_idx ON audit.audit_entry (tenant_id, occurred_at DESC);

-- ---------------------------------------------------------------------
-- 3. Canonical form. jsonb normalises key order, so its text form is a
--    stable, order-independent serialisation.
-- ---------------------------------------------------------------------
CREATE OR REPLACE FUNCTION audit.canonical(p jsonb) RETURNS text LANGUAGE sql IMMUTABLE AS $$
  SELECT coalesce(p, 'null'::jsonb)::text
$$;

CREATE OR REPLACE FUNCTION audit.canonical_entry(r audit.audit_entry) RETURNS text LANGUAGE sql IMMUTABLE AS $$
  SELECT audit.canonical(jsonb_build_object(
    'seq', r.seq,
    'occurred_at', to_char(r.occurred_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"'),
    'tenant_id', r.tenant_id,
    'actor_id', r.actor_id,
    'actor_role', r.actor_role,
    'action', r.action,
    'resource_type', r.resource_type,
    'resource_id', r.resource_id,
    'purpose', r.purpose,
    'correlation_id', r.correlation_id,
    'details', r.details
  ))
$$;

-- ---------------------------------------------------------------------
-- 4. Append inside the caller's transaction. SECURITY DEFINER so no app role
--    ever receives INSERT on the table (§12.2).
-- ---------------------------------------------------------------------
CREATE OR REPLACE FUNCTION audit.append(
  p_action        text,
  p_resource_type text DEFAULT NULL,
  p_resource_id   uuid DEFAULT NULL,
  p_purpose       text DEFAULT NULL,
  p_details       jsonb DEFAULT NULL,
  p_actor_role    text DEFAULT NULL
) RETURNS bigint LANGUAGE plpgsql SECURITY DEFINER SET search_path = audit, public, pg_temp AS $$
DECLARE
  v_tenant uuid := NULLIF(current_setting('app.tenant_id', true), '')::uuid;
  v_actor  uuid := NULLIF(current_setting('app.user_id', true), '')::uuid;
  v_corr   text := NULLIF(current_setting('app.correlation_id', true), '');
  v_seq    bigint;
BEGIN
  IF p_action IS NULL OR btrim(p_action) = '' THEN
    RAISE EXCEPTION 'audit.append requires an action';
  END IF;

  PERFORM audit.ensure_month_partition(now());

  INSERT INTO audit.audit_entry
    (tenant_id, actor_id, actor_role, action, resource_type, resource_id,
     purpose, correlation_id, details)
  VALUES
    (v_tenant, v_actor, p_actor_role, p_action, p_resource_type, p_resource_id,
     p_purpose, v_corr, p_details)
  RETURNING seq INTO v_seq;

  RETURN v_seq;
END $$;
REVOKE ALL ON FUNCTION audit.append(text, text, uuid, text, jsonb, text) FROM PUBLIC;

-- ---------------------------------------------------------------------
-- 5. Seal pending entries into the hash chain. One advisory xact lock per
--    chain serialises concurrent runs; only NULL-chain rows are touched.
-- ---------------------------------------------------------------------
CREATE OR REPLACE FUNCTION audit.chain_pending(p_tenant uuid, p_limit int DEFAULT 1000)
RETURNS int LANGUAGE plpgsql SECURITY DEFINER SET search_path = audit, public, pg_temp AS $$
DECLARE
  r        audit.audit_entry;
  v_prev   bytea;
  v_pos    bigint;
  v_count  int := 0;
  v_key    bigint;
BEGIN
  -- One lock per chain: the tenant uuid, or the owner chain when NULL.
  v_key := hashtextextended('audit.chain:' || coalesce(p_tenant::text, 'OWNER'), 0);
  PERFORM pg_advisory_xact_lock(v_key);

  SELECT entry_hash, chain_pos INTO v_prev, v_pos
    FROM audit.audit_entry
   WHERE tenant_id IS NOT DISTINCT FROM p_tenant AND chain_pos IS NOT NULL
   ORDER BY chain_pos DESC
   LIMIT 1;

  IF NOT FOUND THEN
    v_prev := ''::bytea;
    v_pos  := 0;
  END IF;

  -- Mark this session as the chainer so the mutation guard permits the fill.
  PERFORM set_config('audit.chaining', 'on', true);

  FOR r IN
    SELECT * FROM audit.audit_entry
     WHERE tenant_id IS NOT DISTINCT FROM p_tenant AND chain_pos IS NULL
     ORDER BY seq
     LIMIT p_limit
     FOR UPDATE
  LOOP
    v_pos := v_pos + 1;
    UPDATE audit.audit_entry SET chain_pos = v_pos,
           prev_hash  = v_prev,
           entry_hash = sha256(v_prev || convert_to(audit.canonical_entry(r), 'UTF8'))
     WHERE occurred_at = r.occurred_at AND seq = r.seq
     RETURNING entry_hash INTO v_prev;

    v_count := v_count + 1;
  END LOOP;

  PERFORM set_config('audit.chaining', 'off', true);
  RETURN v_count;
END $$;
REVOKE ALL ON FUNCTION audit.chain_pending(uuid, int) FROM PUBLIC;

-- ---------------------------------------------------------------------
-- 6. Verify a chain segment. A segment starting above 1 must validate its
--    first row against the stored hash at chain_pos = start - 1.
--    (ISSUE-006 fix, carried forward from 0007.)
-- ---------------------------------------------------------------------
CREATE OR REPLACE FUNCTION audit.verify_chain(
  p_tenant uuid,
  p_from   bigint DEFAULT NULL,
  p_to     bigint DEFAULT NULL
) RETURNS text LANGUAGE plpgsql SECURITY DEFINER SET search_path = audit, public, pg_temp AS $$
DECLARE
  r       audit.audit_entry;
  v_start bigint := COALESCE(p_from, 1);
  v_prev  bytea;
  v_pos   bigint := v_start;
  v_exp   bytea;
BEGIN
  -- Inverted or empty requested range: nothing to check.
  IF p_to IS NOT NULL AND p_to < v_start THEN
    RETURN 'OK';
  END IF;

  IF v_start = 1 THEN
    v_prev := ''::bytea;
  ELSE
    SELECT ae.entry_hash INTO v_prev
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
    SELECT * FROM audit.audit_entry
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
REVOKE ALL ON FUNCTION audit.verify_chain(uuid, bigint, bigint) FROM PUBLIC;

-- ---------------------------------------------------------------------
-- 7. Append-only guard. UPDATE is allowed only while a chainer fills the
--    three chain columns from NULL; everything else is refused for every
--    role, including the owner.
-- ---------------------------------------------------------------------
CREATE OR REPLACE FUNCTION audit.forbid_mutation() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  IF TG_OP = 'UPDATE'
     AND current_setting('audit.chaining', true) = 'on'
     AND OLD.chain_pos IS NULL
     AND NEW.chain_pos IS NOT NULL
     AND (to_jsonb(OLD) - 'chain_pos' - 'prev_hash' - 'entry_hash')
       = (to_jsonb(NEW) - 'chain_pos' - 'prev_hash' - 'entry_hash')
  THEN
    RETURN NEW;
  END IF;

  RAISE EXCEPTION 'audit.audit_entry is append-only (% rejected)', TG_OP
    USING ERRCODE = 'insufficient_privilege';
END $$;

CREATE TRIGGER audit_entry_immutable
  BEFORE UPDATE OR DELETE ON audit.audit_entry
  FOR EACH ROW EXECUTE FUNCTION audit.forbid_mutation();

-- ---------------------------------------------------------------------
-- 8. Read isolation. ENABLE without FORCE is deliberate and is the DB-01
--    finding F-01: the chain functions are SECURITY DEFINER owned by
--    `migrator` and must read every tenant's unsealed rows. Tamper
--    protection does not rest on RLS at all — it rests on the immutable and
--    truncate guards, which fire for owners and superusers alike. §12.2's
--    FORCE rule is about tenant-scoped *business* tables; the audit log is
--    cross-tenant by construction.
-- ---------------------------------------------------------------------
ALTER TABLE audit.audit_entry ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON audit.audit_entry
  USING (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid);

-- ---------------------------------------------------------------------
-- 9. Privileges: no table access for application roles, functions only.
-- ---------------------------------------------------------------------
REVOKE ALL ON audit.audit_entry FROM PUBLIC;
GRANT SELECT, INSERT, UPDATE ON audit.audit_entry TO migrator;
GRANT SELECT ON audit.audit_entry TO reporting_reader, audit_reader;

GRANT EXECUTE ON FUNCTION audit.canonical(jsonb) TO app_audit_chainer, audit_reader, reporting_reader, migrator;
GRANT EXECUTE ON FUNCTION audit.canonical_entry(audit.audit_entry) TO migrator;
GRANT EXECUTE ON FUNCTION audit.ensure_month_partition(timestamptz) TO migrator;
GRANT EXECUTE ON FUNCTION audit.chain_pending(uuid, int) TO app_audit_chainer, migrator;
GRANT EXECUTE ON FUNCTION audit.verify_chain(uuid, bigint, bigint) TO app_audit_chainer, audit_reader, reporting_reader, migrator;

-- Blanket closure (ISSUE-001). PostgreSQL grants EXECUTE on every new function
-- to PUBLIC implicitly, so per-function REVOKEs alone leave helpers such as
-- audit.canonical(), audit.canonical_entry() and the trigger function
-- audit.forbid_mutation() reachable by PUBLIC. The explicit GRANTs above are
-- issued first and are not affected by this statement.
REVOKE EXECUTE ON ALL FUNCTIONS IN SCHEMA audit FROM PUBLIC;

-- §12.2: every app_{schema} role may call audit.append().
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
    EXECUTE format(
      'GRANT EXECUTE ON FUNCTION audit.append(text, text, uuid, text, jsonb, text) TO %I',
      'app_' || s);
  END LOOP;
END $$;

-- ---------------------------------------------------------------------
-- 10. Seed the current and next month, then assert the guard is live.
-- ---------------------------------------------------------------------
SELECT audit.ensure_month_partition(now());
SELECT audit.ensure_month_partition(now() + interval '1 month');

DO $$
DECLARE
  n int;
BEGIN
  SELECT count(*) INTO n
    FROM pg_proc p JOIN pg_namespace n2 ON n2.oid = p.pronamespace
   WHERE n2.nspname = 'audit' AND p.prosecdef
     AND NOT EXISTS (
       SELECT 1 FROM unnest(coalesce(p.proconfig, ARRAY[]::text[])) c
        WHERE c LIKE 'search_path=%pg_temp'
     );
  IF n > 0 THEN
    RAISE EXCEPTION '% audit definer function(s) without a pinned pg_temp search_path', n;
  END IF;

  -- Only the parent carries tgparentid = 0; the partitions receive clones.
  SELECT count(*) INTO n FROM pg_trigger
   WHERE tgname = 'audit_entry_immutable' AND tgparentid = 0;
  IF n <> 1 THEN
    RAISE EXCEPTION 'append-only trigger is not installed on the parent (found %)', n;
  END IF;

  RAISE NOTICE 'platform audit: chain functions pinned, immutable guard live';
END $$;
