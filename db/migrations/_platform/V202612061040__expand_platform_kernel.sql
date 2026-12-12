-- =====================================================================
-- V202612061040__expand_platform_kernel
-- SAD v3.2 §9 (durable timer queue + its own outbox), §12.2 (FORCE RLS on
-- every business table), §13.2 (SKIP LOCKED instead of session locks).
--
-- EXECUTOR: `migrator`.
--
-- Ported from `legacy/ts-kernel/db/migrations/0008_kernel_timers.sql`:
--   * `app_sample` replaced by the sixteen `app_{schema}` roles (DEC-10);
--   * `sample`/`app_sample` grants dropped;
--   * the `platform.tenant` foreign key is re-pointed at `tenancy.tenant`
--     under the DEC-05 working value (SAD §6.1 places the tenant registry in
--     the `tenancy` module, not in `platform`). Both migrations land in the
--     same chain, so the reference is satisfied by ordering alone.
-- =====================================================================

SET LOCAL lock_timeout = '2s';

-- ---------------------------------------------------------------------
-- 1. The queue. A row is a *pending* job; publishing deletes a one-shot job
--    or advances a recurring one in the same transaction that inserts
--    kernel.job_due into kernel.outbox.
-- ---------------------------------------------------------------------
CREATE TABLE kernel.job_schedule (
  id                  uuid PRIMARY KEY,
  tenant_id           uuid NOT NULL REFERENCES tenancy.tenant(id),
  module              text NOT NULL,
  job_type            text NOT NULL,
  payload             jsonb NOT NULL DEFAULT '{}'::jsonb,
  unique_key          text,
  due_at              timestamptz NOT NULL,
  recurrence_interval interval,
  created_at          timestamptz NOT NULL DEFAULT now(),
  updated_at          timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT job_schedule_module_format CHECK (module ~ '^[a-z][a-z0-9_]*$'),
  CONSTRAINT job_schedule_type_format   CHECK (job_type ~ '^[a-z][a-z0-9_]*$'),
  CONSTRAINT job_schedule_recurrence_positive
    CHECK (recurrence_interval IS NULL OR recurrence_interval > interval '0')
);

-- Tenant-filtered listing / cancellation path.
CREATE INDEX job_schedule_tenant_due_idx ON kernel.job_schedule (tenant_id, due_at);
-- Cross-tenant scheduler scan. Deliberately not tenant-leading; the scheduler
-- span is documented in docs/where_we_are/what_is_built/rising_up/phase-0-remediation/db-01/reports/db-01-role-inventory.md.
CREATE INDEX job_schedule_due_idx ON kernel.job_schedule (due_at);
-- Idempotent scheduling: one pending job per (tenant, module, unique key).
CREATE UNIQUE INDEX job_schedule_unique_key_idx
  ON kernel.job_schedule (tenant_id, module, unique_key)
  WHERE unique_key IS NOT NULL;

ALTER TABLE kernel.job_schedule ENABLE ROW LEVEL SECURITY;
ALTER TABLE kernel.job_schedule FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON kernel.job_schedule
  USING  (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
          OR pg_has_role(current_user, 'owner_kernel', 'member'))
  WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
          OR pg_has_role(current_user, 'owner_kernel', 'member'));

-- ---------------------------------------------------------------------
-- 2. Kernel Outbox. Same shape as a module outbox, so the Relay needs no
--    special case.
-- ---------------------------------------------------------------------
CREATE TABLE kernel.outbox (
  id             uuid PRIMARY KEY,
  tenant_id      uuid NOT NULL,
  aggregate_type text NOT NULL,
  aggregate_id   uuid NOT NULL,
  aggregate_seq  bigint NOT NULL,
  event_type     text NOT NULL,
  event_version  int  NOT NULL DEFAULT 1,
  payload        jsonb NOT NULL,
  metadata       jsonb NOT NULL DEFAULT '{}'::jsonb,
  correlation_id text,
  causation_id   uuid,
  occurred_at    timestamptz NOT NULL DEFAULT now(),
  published_at   timestamptz,
  CONSTRAINT outbox_aggregate_seq_unique UNIQUE (aggregate_id, aggregate_seq)
);

CREATE INDEX outbox_unpublished_idx ON kernel.outbox (tenant_id, aggregate_id, aggregate_seq)
  WHERE published_at IS NULL;

ALTER TABLE kernel.outbox ENABLE ROW LEVEL SECURITY;
ALTER TABLE kernel.outbox FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON kernel.outbox
  USING  (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
          OR pg_has_role(current_user, 'owner_kernel', 'member'))
  WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
          OR pg_has_role(current_user, 'owner_kernel', 'member'));

-- ---------------------------------------------------------------------
-- 3. Per-job monotonic sequence, serialised by the aggregate row.
-- ---------------------------------------------------------------------
CREATE TABLE kernel.aggregate_sequence (
  aggregate_id uuid PRIMARY KEY,
  tenant_id    uuid NOT NULL,
  last_seq     bigint NOT NULL DEFAULT 0
);
CREATE INDEX aggregate_sequence_tenant_idx ON kernel.aggregate_sequence (tenant_id);

ALTER TABLE kernel.aggregate_sequence ENABLE ROW LEVEL SECURITY;
ALTER TABLE kernel.aggregate_sequence FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON kernel.aggregate_sequence
  USING  (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
          OR pg_has_role(current_user, 'owner_kernel', 'member'))
  WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
          OR pg_has_role(current_user, 'owner_kernel', 'member'));

-- ---------------------------------------------------------------------
-- 4. Functions.
-- ---------------------------------------------------------------------

-- Schedule (or idempotently re-schedule) a job for the *current* tenant.
-- The tenant comes from the transaction-local GUC, never from a parameter, so
-- an HTTP request cannot schedule work for another tenant.
CREATE OR REPLACE FUNCTION kernel.schedule_job(
  p_module      text,
  p_job_type    text,
  p_due_at      timestamptz,
  p_payload     jsonb DEFAULT '{}'::jsonb,
  p_recurrence  interval DEFAULT NULL,
  p_unique_key  text DEFAULT NULL
) RETURNS uuid LANGUAGE plpgsql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
DECLARE
  v_tenant uuid := NULLIF(current_setting('app.tenant_id', true), '')::uuid;
  v_id     uuid;
BEGIN
  IF v_tenant IS NULL THEN
    RAISE EXCEPTION 'kernel.schedule_job requires a tenant context'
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

  INSERT INTO kernel.job_schedule
    (id, tenant_id, module, job_type, payload, unique_key, due_at, recurrence_interval)
  VALUES
    (gen_random_uuid(), v_tenant, p_module, p_job_type,
     coalesce(p_payload, '{}'::jsonb), p_unique_key, p_due_at, p_recurrence)
  ON CONFLICT (tenant_id, module, unique_key) WHERE unique_key IS NOT NULL
  DO UPDATE SET
    due_at              = EXCLUDED.due_at,
    payload             = EXCLUDED.payload,
    recurrence_interval = EXCLUDED.recurrence_interval,
    updated_at          = now()
  RETURNING id INTO v_id;

  RETURN v_id;
END $$;
REVOKE ALL ON FUNCTION kernel.schedule_job(text, text, timestamptz, jsonb, interval, text) FROM PUBLIC;

-- Cancel only while still pending: a job already due is left for the
-- publisher, otherwise this would race the publisher's row lock.
CREATE OR REPLACE FUNCTION kernel.cancel_job(p_id uuid) RETURNS boolean LANGUAGE plpgsql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
BEGIN
  DELETE FROM kernel.job_schedule WHERE id = p_id AND due_at > now();
  RETURN FOUND;
END $$;
REVOKE ALL ON FUNCTION kernel.cancel_job(uuid) FROM PUBLIC;

CREATE OR REPLACE FUNCTION kernel.next_aggregate_seq(p_aggregate_id uuid, p_tenant_id uuid) RETURNS bigint LANGUAGE plpgsql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
DECLARE
  v_seq bigint;
BEGIN
  INSERT INTO kernel.aggregate_sequence (aggregate_id, tenant_id, last_seq)
  VALUES (p_aggregate_id, p_tenant_id, 1)
  ON CONFLICT (aggregate_id) DO UPDATE SET last_seq = kernel.aggregate_sequence.last_seq + 1
  RETURNING last_seq INTO v_seq;
  RETURN v_seq;
END $$;
REVOKE ALL ON FUNCTION kernel.next_aggregate_seq(uuid, uuid) FROM PUBLIC;

-- Publish every due job exactly once. FOR UPDATE SKIP LOCKED gives mutual
-- exclusion between schedulers; the outbox insert and the schedule move
-- commit or roll back together, so a crash can never publish without
-- advancing, nor advance without publishing.
CREATE OR REPLACE FUNCTION kernel.publish_due_jobs(p_limit int DEFAULT 100, p_worker text DEFAULT NULL)
RETURNS int LANGUAGE plpgsql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
DECLARE
  r       kernel.job_schedule;
  v_seq   bigint;
  v_count int := 0;
BEGIN
  IF p_limit IS NULL OR p_limit <= 0 THEN
    RETURN 0;
  END IF;

  FOR r IN
    SELECT * FROM kernel.job_schedule
     WHERE due_at <= now()
     ORDER BY due_at, id
     LIMIT p_limit
     FOR UPDATE SKIP LOCKED
  LOOP
    v_seq := kernel.next_aggregate_seq(r.id, r.tenant_id);

    INSERT INTO kernel.outbox (
      id, tenant_id, aggregate_type, aggregate_id, aggregate_seq, event_type,
      event_version, payload, metadata, correlation_id, causation_id, occurred_at
    ) VALUES (
      gen_random_uuid(), r.tenant_id, 'job', r.id, v_seq, 'kernel.job_due',
      1,
      jsonb_build_object(
        'jobId', r.id,
        'module', r.module,
        'jobType', r.job_type,
        'payload', r.payload
      ),
      jsonb_build_object('scheduled_at', r.due_at, 'worker', p_worker),
      NULL, NULL, now()
    );

    IF r.recurrence_interval IS NOT NULL THEN
      UPDATE kernel.job_schedule SET due_at = r.due_at + r.recurrence_interval,
             updated_at = now()
       WHERE id = r.id;
    ELSE
      DELETE FROM kernel.job_schedule WHERE id = r.id;
    END IF;

    v_count := v_count + 1;
  END LOOP;

  RETURN v_count;
END $$;
REVOKE ALL ON FUNCTION kernel.publish_due_jobs(int, text) FROM PUBLIC;

-- Relay read path, identical contract to a module outbox.
CREATE OR REPLACE FUNCTION kernel.outbox_fetch(p_limit int) RETURNS TABLE (
  id uuid, tenant_id uuid, aggregate_type text, aggregate_id uuid,
  aggregate_seq bigint, event_type text, event_version int,
  payload jsonb, metadata jsonb, correlation_id text, causation_id uuid,
  occurred_at timestamptz
) LANGUAGE sql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
  SELECT o.id, o.tenant_id, o.aggregate_type, o.aggregate_id,
         o.aggregate_seq, o.event_type, o.event_version,
         o.payload, o.metadata, o.correlation_id, o.causation_id, o.occurred_at
    FROM kernel.outbox o
   WHERE o.published_at IS NULL
   ORDER BY o.aggregate_id, o.aggregate_seq
   LIMIT p_limit
   FOR UPDATE SKIP LOCKED
$$;
REVOKE ALL ON FUNCTION kernel.outbox_fetch(int) FROM PUBLIC;

CREATE OR REPLACE FUNCTION kernel.outbox_ack(p_ids uuid[]) RETURNS int LANGUAGE sql SECURITY DEFINER SET search_path = kernel, public, pg_temp AS $$
  WITH ack AS (
    UPDATE kernel.outbox SET published_at = now()
     WHERE id = ANY(p_ids) AND published_at IS NULL
     RETURNING 1
  )
  SELECT count(*)::int FROM ack
$$;
REVOKE ALL ON FUNCTION kernel.outbox_ack(uuid[]) FROM PUBLIC;

-- ---------------------------------------------------------------------
-- 5. Ownership. owner_kernel owns the tables (NOLOGIN). The cross-tenant
--    publisher and relay functions are owned by owner_kernel too: the legacy
--    chain handed them to a dedicated `relay_reader`, which §12.2 does not
--    define (§12.2 gives app_relay EXECUTE and no table rights, which the
--    grants below already provide without a second owner role).
-- ---------------------------------------------------------------------
ALTER TABLE kernel.job_schedule       OWNER TO owner_kernel;
ALTER TABLE kernel.outbox             OWNER TO owner_kernel;
ALTER TABLE kernel.aggregate_sequence OWNER TO owner_kernel;

ALTER FUNCTION kernel.schedule_job(text, text, timestamptz, jsonb, interval, text) OWNER TO owner_kernel;
ALTER FUNCTION kernel.cancel_job(uuid) OWNER TO owner_kernel;
ALTER FUNCTION kernel.next_aggregate_seq(uuid, uuid) OWNER TO owner_kernel;
ALTER FUNCTION kernel.publish_due_jobs(int, text) OWNER TO owner_kernel;
ALTER FUNCTION kernel.outbox_fetch(int) OWNER TO owner_kernel;
ALTER FUNCTION kernel.outbox_ack(uuid[]) OWNER TO owner_kernel;

-- migrator keeps schema control for later corrective migrations.
GRANT ALL ON ALL TABLES IN SCHEMA kernel TO migrator;
GRANT ALL ON ALL FUNCTIONS IN SCHEMA kernel TO migrator;

-- ---------------------------------------------------------------------
-- 6. Explicit EXECUTE surface.
-- ---------------------------------------------------------------------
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
      'GRANT EXECUTE ON FUNCTION kernel.schedule_job(text, text, timestamptz, jsonb, interval, text) TO %I',
      'app_' || s);
    EXECUTE format('GRANT EXECUTE ON FUNCTION kernel.cancel_job(uuid) TO %I', 'app_' || s);
  END LOOP;
END $$;

GRANT EXECUTE ON FUNCTION kernel.publish_due_jobs(int, text) TO app_kernel;
GRANT EXECUTE ON FUNCTION kernel.outbox_fetch(int)           TO app_relay, app_kernel;
GRANT EXECUTE ON FUNCTION kernel.outbox_ack(uuid[])          TO app_relay, app_kernel;

-- ---------------------------------------------------------------------
-- 7. Assertion: FORCE RLS on every kernel table, nothing PUBLIC-executable.
-- ---------------------------------------------------------------------
DO $$
DECLARE
  n int;
BEGIN
  SELECT count(*) INTO n
    FROM pg_class c JOIN pg_namespace s ON s.oid = c.relnamespace
   WHERE s.nspname = 'kernel' AND c.relkind = 'r'
     AND (NOT c.relrowsecurity OR NOT c.relforcerowsecurity);
  IF n > 0 THEN
    RAISE EXCEPTION '% kernel table(s) without ENABLE+FORCE RLS (§12.2)', n;
  END IF;

  SELECT count(*) INTO n
    FROM pg_proc p JOIN pg_namespace s ON s.oid = p.pronamespace
   WHERE s.nspname = 'kernel' AND has_function_privilege('public', p.oid, 'EXECUTE');
  IF n > 0 THEN
    RAISE EXCEPTION '% kernel function(s) still executable by PUBLIC', n;
  END IF;

  RAISE NOTICE 'platform kernel: queue, outbox and sequences installed';
END $$;
