-- =====================================================================
-- 0008_kernel_timers  (runs as migrator)
-- K-12: kernel timer queue and its own Outbox.
--
-- Design:
--   * kernel.job_schedule is the durable queue. A row is a *pending* job;
--     publishing deletes a one-shot job or advances a recurring one in the
--     same transaction that inserts kernel.job_due into kernel.outbox.
--   * kernel.publish_due_jobs() selects due rows FOR UPDATE SKIP LOCKED, so
--     two schedulers can run concurrently and each due job is published once.
--   * kernel.outbox is drained by the existing Relay (`RELAY_SCHEMAS`), using
--     the same outbox_fetch/outbox_ack contract as every module.
--   * The Kernel never executes module work: it only emits kernel.job_due.
-- =====================================================================

CREATE SCHEMA IF NOT EXISTS kernel AUTHORIZATION migrator;

-- app_kernel is the scheduler role. Modules schedule through the
-- SECURITY DEFINER functions, so they need schema USAGE and EXECUTE only.
GRANT USAGE ON SCHEMA kernel TO app_sample, app_kernel, app_relay, owner_kernel, relay_reader;
-- PostgreSQL requires the *new* object owner to hold CREATE on the schema
-- before ALTER ... OWNER TO can transfer ownership.
GRANT USAGE, CREATE ON SCHEMA kernel TO owner_kernel, relay_reader;

-- CREATE DATABASE resets the database ACL, so the grant is re-asserted per
-- database rather than hard-coding "ucs" (tests clone into private databases).
DO $$
BEGIN
  EXECUTE format('GRANT CONNECT ON DATABASE %I TO app_kernel', current_database());
END $$;

-- ---------------------------------------------------------------------
-- K12-T01: the queue itself.
-- ---------------------------------------------------------------------
CREATE TABLE kernel.job_schedule (
  id                  uuid PRIMARY KEY,
  tenant_id           uuid NOT NULL REFERENCES platform.tenant(id),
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
-- Cross-tenant scheduler scan. Deliberately not tenant-leading; see
-- tools/ci/check-indexes.ts for the documented exemption.
CREATE INDEX job_schedule_due_idx ON kernel.job_schedule (due_at);
-- Idempotent scheduling: one pending job per (tenant, module, unique key).
CREATE UNIQUE INDEX job_schedule_unique_key_idx
  ON kernel.job_schedule (tenant_id, module, unique_key)
  WHERE unique_key IS NOT NULL;

ALTER TABLE kernel.job_schedule ENABLE ROW LEVEL SECURITY;
ALTER TABLE kernel.job_schedule FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON kernel.job_schedule
  USING  (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
          OR pg_has_role(current_user, 'relay_reader', 'member'))
  WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
          OR pg_has_role(current_user, 'relay_reader', 'member'));

-- ---------------------------------------------------------------------
-- Kernel Outbox (K12-T02/T04). Same shape as a module outbox, so the Relay
-- needs no special case.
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
          OR pg_has_role(current_user, 'relay_reader', 'member'))
  WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
          OR pg_has_role(current_user, 'relay_reader', 'member'));

-- Per-job monotonic sequence, serialised by the aggregate row (K08-T04).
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
          OR pg_has_role(current_user, 'relay_reader', 'member'))
  WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid
          OR pg_has_role(current_user, 'relay_reader', 'member'));

-- =====================================================================
-- Functions
-- =====================================================================

-- K12-T01: schedule (or idempotently re-schedule) a job for the *current*
-- tenant. Tenant comes from the transaction-local GUC, never from a caller
-- parameter, so an HTTP request cannot schedule work for another tenant.
CREATE OR REPLACE FUNCTION kernel.schedule_job(
  p_module      text,
  p_job_type    text,
  p_due_at      timestamptz,
  p_payload     jsonb DEFAULT '{}'::jsonb,
  p_recurrence  interval DEFAULT NULL,
  p_unique_key  text DEFAULT NULL
) RETURNS uuid
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = kernel, public
AS $$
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

-- K12-T05: cancel only while still pending. A job already due is left for the
-- publisher; deleting it here would race the publisher's row lock.
CREATE OR REPLACE FUNCTION kernel.cancel_job(p_id uuid)
RETURNS boolean
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = kernel, public
AS $$
BEGIN
  DELETE FROM kernel.job_schedule WHERE id = p_id AND due_at > now();
  RETURN FOUND;
END $$;

-- K12-T04 helper: monotonic per-job sequence.
CREATE OR REPLACE FUNCTION kernel.next_aggregate_seq(p_aggregate_id uuid, p_tenant_id uuid)
RETURNS bigint
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = kernel, public
AS $$
DECLARE
  v_seq bigint;
BEGIN
  INSERT INTO kernel.aggregate_sequence (aggregate_id, tenant_id, last_seq)
  VALUES (p_aggregate_id, p_tenant_id, 1)
  ON CONFLICT (aggregate_id) DO UPDATE
    SET last_seq = kernel.aggregate_sequence.last_seq + 1
  RETURNING last_seq INTO v_seq;
  RETURN v_seq;
END $$;

-- K12-T02/T03/T04: publish every due job exactly once.
--
-- The caller runs this inside one transaction. FOR UPDATE SKIP LOCKED gives
-- mutual exclusion between schedulers; inserting the Outbox row and moving the
-- schedule forward (or deleting it) commit or roll back together, so a crash
-- can never publish without advancing, nor advance without publishing.
CREATE OR REPLACE FUNCTION kernel.publish_due_jobs(
  p_limit  int DEFAULT 100,
  p_worker text DEFAULT NULL
) RETURNS int
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = kernel, public
AS $$
DECLARE
  r         kernel.job_schedule;
  v_seq     bigint;
  v_count   int := 0;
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
      UPDATE kernel.job_schedule
         SET due_at = r.due_at + r.recurrence_interval,
             updated_at = now()
       WHERE id = r.id;
    ELSE
      DELETE FROM kernel.job_schedule WHERE id = r.id;
    END IF;

    v_count := v_count + 1;
  END LOOP;

  RETURN v_count;
END $$;

-- Relay read path, identical contract to a module outbox.
CREATE OR REPLACE FUNCTION kernel.outbox_fetch(p_limit int)
RETURNS TABLE (
  id uuid, tenant_id uuid, aggregate_type text, aggregate_id uuid,
  aggregate_seq bigint, event_type text, event_version int,
  payload jsonb, metadata jsonb, correlation_id text, causation_id uuid,
  occurred_at timestamptz
)
LANGUAGE sql
SECURITY DEFINER
SET search_path = kernel, public
AS $$
  SELECT o.id, o.tenant_id, o.aggregate_type, o.aggregate_id,
         o.aggregate_seq, o.event_type, o.event_version,
         o.payload, o.metadata, o.correlation_id, o.causation_id, o.occurred_at
    FROM kernel.outbox o
   WHERE o.published_at IS NULL
   ORDER BY o.aggregate_id, o.aggregate_seq
   LIMIT p_limit
   FOR UPDATE SKIP LOCKED
$$;

CREATE OR REPLACE FUNCTION kernel.outbox_ack(p_ids uuid[])
RETURNS int
LANGUAGE sql
SECURITY DEFINER
SET search_path = kernel, public
AS $$
  WITH ack AS (
    UPDATE kernel.outbox SET published_at = now()
     WHERE id = ANY(p_ids) AND published_at IS NULL
     RETURNING 1
  )
  SELECT count(*)::int FROM ack
$$;

-- ---------------------------------------------------------------------
-- Ownership. owner_kernel owns the tables (NOLOGIN); relay_reader owns the
-- cross-tenant publisher functions, mirroring the module relay functions.
-- ---------------------------------------------------------------------
ALTER TABLE kernel.job_schedule       OWNER TO owner_kernel;
ALTER TABLE kernel.outbox             OWNER TO owner_kernel;
ALTER TABLE kernel.aggregate_sequence OWNER TO owner_kernel;

ALTER FUNCTION kernel.schedule_job(text, text, timestamp with time zone, jsonb, interval, text)
  OWNER TO owner_kernel;
ALTER FUNCTION kernel.cancel_job(uuid) OWNER TO owner_kernel;
ALTER FUNCTION kernel.next_aggregate_seq(uuid, uuid) OWNER TO relay_reader;
ALTER FUNCTION kernel.publish_due_jobs(int, text) OWNER TO relay_reader;
ALTER FUNCTION kernel.outbox_fetch(int) OWNER TO relay_reader;
ALTER FUNCTION kernel.outbox_ack(uuid[]) OWNER TO relay_reader;

-- relay_reader is NOLOGIN and only reachable through the functions above.
GRANT SELECT, INSERT, UPDATE, DELETE ON kernel.outbox             TO relay_reader;
GRANT SELECT, UPDATE, DELETE        ON kernel.job_schedule        TO relay_reader;
GRANT SELECT, INSERT, UPDATE        ON kernel.aggregate_sequence  TO relay_reader;

-- Migrator keeps schema-level control for later corrective migrations.
GRANT ALL ON SCHEMA kernel TO migrator;
GRANT ALL ON ALL TABLES IN SCHEMA kernel TO migrator;

-- Explicit EXECUTE surface (0007 already revoked PUBLIC by default).
REVOKE ALL ON FUNCTION kernel.schedule_job(text, text, timestamp with time zone, jsonb, interval, text) FROM PUBLIC;
REVOKE ALL ON FUNCTION kernel.cancel_job(uuid) FROM PUBLIC;
REVOKE ALL ON FUNCTION kernel.next_aggregate_seq(uuid, uuid) FROM PUBLIC;
REVOKE ALL ON FUNCTION kernel.publish_due_jobs(int, text) FROM PUBLIC;
REVOKE ALL ON FUNCTION kernel.outbox_fetch(int) FROM PUBLIC;
REVOKE ALL ON FUNCTION kernel.outbox_ack(uuid[]) FROM PUBLIC;

GRANT EXECUTE ON FUNCTION
  kernel.schedule_job(text, text, timestamp with time zone, jsonb, interval, text)
  TO app_sample, app_kernel;
GRANT EXECUTE ON FUNCTION kernel.cancel_job(uuid) TO app_sample, app_kernel;
GRANT EXECUTE ON FUNCTION kernel.publish_due_jobs(int, text) TO app_kernel;
GRANT EXECUTE ON FUNCTION kernel.outbox_fetch(int) TO app_relay;
GRANT EXECUTE ON FUNCTION kernel.outbox_ack(uuid[]) TO app_relay;
