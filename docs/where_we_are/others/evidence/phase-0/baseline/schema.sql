--
-- PostgreSQL database dump
--


-- Dumped from database version 17.11 (Debian 17.11-0+deb13u1)
-- Dumped by pg_dump version 17.11 (Debian 17.11-0+deb13u1)

SET statement_timeout = 0;
SET lock_timeout = 0;
SET idle_in_transaction_session_timeout = 0;
SET transaction_timeout = 0;
SET client_encoding = 'UTF8';
SET standard_conforming_strings = on;
SELECT pg_catalog.set_config('search_path', '', false);
SET check_function_bodies = false;
SET xmloption = content;
SET client_min_messages = warning;
SET row_security = off;

--
-- Name: audit; Type: SCHEMA; Schema: -; Owner: -
--

CREATE SCHEMA audit;


--
-- Name: kernel; Type: SCHEMA; Schema: -; Owner: -
--

CREATE SCHEMA kernel;


--
-- Name: messaging; Type: SCHEMA; Schema: -; Owner: -
--

CREATE SCHEMA messaging;


--
-- Name: platform; Type: SCHEMA; Schema: -; Owner: -
--

CREATE SCHEMA platform;


--
-- Name: sample; Type: SCHEMA; Schema: -; Owner: -
--

CREATE SCHEMA sample;


--
-- Name: pgcrypto; Type: EXTENSION; Schema: -; Owner: -
--

CREATE EXTENSION IF NOT EXISTS pgcrypto WITH SCHEMA public;


--
-- Name: EXTENSION pgcrypto; Type: COMMENT; Schema: -; Owner: -
--

COMMENT ON EXTENSION pgcrypto IS 'cryptographic functions';


--
-- Name: append(text, text, uuid, text, jsonb, text); Type: FUNCTION; Schema: audit; Owner: -
--

CREATE FUNCTION audit.append(p_action text, p_resource_type text DEFAULT NULL::text, p_resource_id uuid DEFAULT NULL::uuid, p_purpose text DEFAULT NULL::text, p_details jsonb DEFAULT NULL::jsonb, p_actor_role text DEFAULT NULL::text) RETURNS bigint
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'audit', 'public', 'pg_temp'
    AS $$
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


--
-- Name: canonical(jsonb); Type: FUNCTION; Schema: audit; Owner: -
--

CREATE FUNCTION audit.canonical(p jsonb) RETURNS text
    LANGUAGE sql IMMUTABLE
    AS $$ SELECT coalesce(p, 'null'::jsonb)::text $$;


SET default_tablespace = '';

--
-- Name: audit_entry; Type: TABLE; Schema: audit; Owner: -
--

CREATE TABLE audit.audit_entry (
    seq bigint NOT NULL,
    occurred_at timestamp with time zone DEFAULT now() NOT NULL,
    tenant_id uuid,
    actor_id uuid,
    actor_role text,
    action text NOT NULL,
    resource_type text,
    resource_id uuid,
    purpose text,
    correlation_id text,
    details jsonb,
    chain_pos bigint,
    prev_hash bytea,
    entry_hash bytea
)
PARTITION BY RANGE (occurred_at);


--
-- Name: canonical_entry(audit.audit_entry); Type: FUNCTION; Schema: audit; Owner: -
--

CREATE FUNCTION audit.canonical_entry(r audit.audit_entry) RETURNS text
    LANGUAGE sql IMMUTABLE
    AS $$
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


--
-- Name: chain_pending(uuid, integer); Type: FUNCTION; Schema: audit; Owner: -
--

CREATE FUNCTION audit.chain_pending(p_tenant uuid, p_limit integer DEFAULT 1000) RETURNS integer
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'audit', 'public', 'pg_temp'
    AS $$
DECLARE
  r        audit.audit_entry;
  v_prev   bytea;
  v_pos    bigint;
  v_count  int := 0;
  v_key    bigint;
BEGIN
  -- One lock per chain: tenant uuid, or the global/owner chain when NULL.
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
    UPDATE audit.audit_entry
       SET chain_pos  = v_pos,
           prev_hash  = v_prev,
           entry_hash = sha256(v_prev || convert_to(audit.canonical_entry(r), 'UTF8'))
     WHERE occurred_at = r.occurred_at AND seq = r.seq
     RETURNING entry_hash INTO v_prev;

    v_count := v_count + 1;
  END LOOP;

  PERFORM set_config('audit.chaining', 'off', true);
  RETURN v_count;
END $$;


--
-- Name: ensure_month_partition(timestamp with time zone); Type: FUNCTION; Schema: audit; Owner: -
--

CREATE FUNCTION audit.ensure_month_partition(p_ts timestamp with time zone) RETURNS void
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'audit', 'public', 'pg_temp'
    AS $$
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


--
-- Name: forbid_audit_drop(); Type: FUNCTION; Schema: audit; Owner: -
--

CREATE FUNCTION audit.forbid_audit_drop() RETURNS event_trigger
    LANGUAGE plpgsql
    AS $$
DECLARE
  obj record;
BEGIN
  FOR obj IN SELECT * FROM pg_event_trigger_dropped_objects() LOOP
    IF obj.schema_name = 'audit' THEN
      RAISE EXCEPTION 'audit schema is protected: dropping % is refused', obj.object_identity
        USING ERRCODE = 'insufficient_privilege';
    END IF;
  END LOOP;
END $$;


--
-- Name: forbid_mutation(); Type: FUNCTION; Schema: audit; Owner: -
--

CREATE FUNCTION audit.forbid_mutation() RETURNS trigger
    LANGUAGE plpgsql
    AS $$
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


--
-- Name: forbid_truncate(); Type: FUNCTION; Schema: audit; Owner: -
--

CREATE FUNCTION audit.forbid_truncate() RETURNS trigger
    LANGUAGE plpgsql
    AS $$
BEGIN
  RAISE EXCEPTION 'audit.audit_entry is append-only (TRUNCATE rejected)'
    USING ERRCODE = 'insufficient_privilege';
END $$;


--
-- Name: verify_chain(uuid, bigint, bigint); Type: FUNCTION; Schema: audit; Owner: -
--

CREATE FUNCTION audit.verify_chain(p_tenant uuid, p_from bigint DEFAULT NULL::bigint, p_to bigint DEFAULT NULL::bigint) RETURNS text
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'audit', 'public', 'pg_temp'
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


--
-- Name: cancel_job(uuid); Type: FUNCTION; Schema: kernel; Owner: -
--

CREATE FUNCTION kernel.cancel_job(p_id uuid) RETURNS boolean
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'kernel', 'public', 'pg_temp'
    AS $$
BEGIN
  DELETE FROM kernel.job_schedule WHERE id = p_id AND due_at > now();
  RETURN FOUND;
END $$;


--
-- Name: next_aggregate_seq(uuid, uuid); Type: FUNCTION; Schema: kernel; Owner: -
--

CREATE FUNCTION kernel.next_aggregate_seq(p_aggregate_id uuid, p_tenant_id uuid) RETURNS bigint
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'kernel', 'public', 'pg_temp'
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


--
-- Name: outbox_ack(uuid[]); Type: FUNCTION; Schema: kernel; Owner: -
--

CREATE FUNCTION kernel.outbox_ack(p_ids uuid[]) RETURNS integer
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'kernel', 'public', 'pg_temp'
    AS $$
  WITH ack AS (
    UPDATE kernel.outbox SET published_at = now()
     WHERE id = ANY(p_ids) AND published_at IS NULL
     RETURNING 1
  )
  SELECT count(*)::int FROM ack
$$;


--
-- Name: outbox_fetch(integer); Type: FUNCTION; Schema: kernel; Owner: -
--

CREATE FUNCTION kernel.outbox_fetch(p_limit integer) RETURNS TABLE(id uuid, tenant_id uuid, aggregate_type text, aggregate_id uuid, aggregate_seq bigint, event_type text, event_version integer, payload jsonb, metadata jsonb, correlation_id text, causation_id uuid, occurred_at timestamp with time zone)
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'kernel', 'public', 'pg_temp'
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


--
-- Name: publish_due_jobs(integer, text); Type: FUNCTION; Schema: kernel; Owner: -
--

CREATE FUNCTION kernel.publish_due_jobs(p_limit integer DEFAULT 100, p_worker text DEFAULT NULL::text) RETURNS integer
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'kernel', 'public', 'pg_temp'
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


--
-- Name: schedule_job(text, text, timestamp with time zone, jsonb, interval, text); Type: FUNCTION; Schema: kernel; Owner: -
--

CREATE FUNCTION kernel.schedule_job(p_module text, p_job_type text, p_due_at timestamp with time zone, p_payload jsonb DEFAULT '{}'::jsonb, p_recurrence interval DEFAULT NULL::interval, p_unique_key text DEFAULT NULL::text) RETURNS uuid
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'kernel', 'public', 'pg_temp'
    AS $_$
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
END $_$;


--
-- Name: acquire_lease(text, integer); Type: FUNCTION; Schema: messaging; Owner: -
--

CREATE FUNCTION messaging.acquire_lease(p_owner text, p_ttl_seconds integer DEFAULT 15) RETURNS bigint
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'messaging', 'public', 'pg_temp'
    AS $$
DECLARE
  v_epoch bigint;
BEGIN
  UPDATE messaging.writer_lease
     SET epoch = epoch + 1,
         owner = p_owner,
         acquired_at = now(),
         expires_at = now() + make_interval(secs => p_ttl_seconds)
   WHERE id = 1
     AND (expires_at IS NULL OR expires_at < now() OR owner = p_owner)
  RETURNING epoch INTO v_epoch;

  RETURN v_epoch;  -- NULL when another live leader holds the lease
END $$;


--
-- Name: current_epoch(); Type: FUNCTION; Schema: messaging; Owner: -
--

CREATE FUNCTION messaging.current_epoch() RETURNS bigint
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'messaging', 'public', 'pg_temp'
    AS $$
  SELECT epoch FROM messaging.writer_lease WHERE id = 1
$$;


--
-- Name: ensure_month_partition(timestamp with time zone); Type: FUNCTION; Schema: messaging; Owner: -
--

CREATE FUNCTION messaging.ensure_month_partition(p_ts timestamp with time zone) RETURNS void
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'messaging', 'public', 'pg_temp'
    AS $$
DECLARE
  v_start date := date_trunc('month', p_ts)::date;
  v_end   date := (date_trunc('month', p_ts) + interval '1 month')::date;
  v_name  text := 'event_log_' || to_char(v_start, 'YYYYMM');
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
                  WHERE n.nspname = 'messaging' AND c.relname = v_name) THEN
    EXECUTE format(
      'CREATE TABLE messaging.%I PARTITION OF messaging.event_log FOR VALUES FROM (%L) TO (%L)',
      v_name, v_start, v_end);
  END IF;
END $$;


--
-- Name: max_log_seq(); Type: FUNCTION; Schema: messaging; Owner: -
--

CREATE FUNCTION messaging.max_log_seq() RETURNS bigint
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'messaging', 'public', 'pg_temp'
    AS $$
  SELECT coalesce(max(log_seq), 0) FROM messaging.event_log
$$;


--
-- Name: outbox_unpublished_age(text); Type: FUNCTION; Schema: messaging; Owner: -
--

CREATE FUNCTION messaging.outbox_unpublished_age(p_schema text) RETURNS interval
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'public', 'pg_temp'
    AS $_$
DECLARE
  v_age interval;
BEGIN
  IF p_schema IS NULL OR p_schema !~ '^[a-z][a-z0-9_]*$' THEN
    RAISE EXCEPTION 'invalid schema name: %', p_schema
      USING ERRCODE = 'invalid_schema_name';
  END IF;

  EXECUTE format(
    'SELECT max(now() - occurred_at) FROM %I.outbox WHERE published_at IS NULL', p_schema)
    INTO v_age;
  RETURN coalesce(v_age, interval '0');
END
$_$;


--
-- Name: read_subscribed(text, bigint, integer); Type: FUNCTION; Schema: messaging; Owner: -
--

CREATE FUNCTION messaging.read_subscribed(p_consumer text, p_after bigint, p_limit integer) RETURNS TABLE(log_seq bigint, event_id uuid, tenant_id uuid, producer text, event_type text, event_version integer, aggregate_type text, aggregate_id uuid, aggregate_seq bigint, payload jsonb, correlation_id text, causation_id uuid, occurred_at timestamp with time zone)
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'messaging', 'public', 'pg_temp'
    AS $$
  SELECT e.log_seq, e.event_id, e.tenant_id, e.producer, e.event_type,
         e.event_version, e.aggregate_type, e.aggregate_id, e.aggregate_seq,
         e.payload, e.correlation_id, e.causation_id, e.occurred_at
    FROM messaging.event_log e
   WHERE e.log_seq > p_after
     AND EXISTS (SELECT 1 FROM messaging.subscription s
                  WHERE s.consumer = p_consumer AND s.event_type = e.event_type)
   ORDER BY e.log_seq
   LIMIT p_limit
$$;


--
-- Name: relay_batch(bigint, jsonb); Type: FUNCTION; Schema: messaging; Owner: -
--

CREATE FUNCTION messaging.relay_batch(p_epoch bigint, p_events jsonb) RETURNS integer
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'messaging', 'public', 'pg_temp'
    AS $$
DECLARE
  v_lease   messaging.writer_lease;
  v_seq     bigint;
  v_count   int := 0;
  e         jsonb;
  v_inserted int;
BEGIN
  -- FOR UPDATE serialises every would-be writer and makes fencing exact.
  SELECT * INTO v_lease FROM messaging.writer_lease WHERE id = 1 FOR UPDATE;

  IF v_lease.epoch <> p_epoch THEN
    RAISE EXCEPTION 'stale epoch % (current %)', p_epoch, v_lease.epoch
      USING ERRCODE = 'serialization_failure';
  END IF;
  IF v_lease.expires_at IS NULL OR v_lease.expires_at < now() THEN
    RAISE EXCEPTION 'writer lease expired'
      USING ERRCODE = 'serialization_failure';
  END IF;

  PERFORM messaging.ensure_month_partition(now());

  FOR e IN SELECT * FROM jsonb_array_elements(p_events) LOOP
    INSERT INTO messaging.event_dedup (event_id, log_seq)
    VALUES ((e->>'event_id')::uuid, 0)
    ON CONFLICT (event_id) DO NOTHING;
    GET DIAGNOSTICS v_inserted = ROW_COUNT;

    IF v_inserted = 0 THEN
      CONTINUE;  -- already appended by an earlier delivery
    END IF;

    UPDATE messaging.log_counter SET last_seq = last_seq + 1
     WHERE id = 1 RETURNING last_seq INTO v_seq;

    INSERT INTO messaging.event_log (
      log_seq, event_id, tenant_id, producer, event_type, event_version,
      aggregate_type, aggregate_id, aggregate_seq, payload, metadata,
      correlation_id, causation_id, occurred_at)
    VALUES (
      v_seq,
      (e->>'event_id')::uuid,
      (e->>'tenant_id')::uuid,
      e->>'producer',
      e->>'event_type',
      coalesce((e->>'event_version')::int, 1),
      e->>'aggregate_type',
      (e->>'aggregate_id')::uuid,
      (e->>'aggregate_seq')::bigint,
      e->'payload',
      coalesce(e->'metadata', '{}'::jsonb),
      e->>'correlation_id',
      (e->>'causation_id')::uuid,
      (e->>'occurred_at')::timestamptz);

    UPDATE messaging.event_dedup SET log_seq = v_seq WHERE event_id = (e->>'event_id')::uuid;
    v_count := v_count + 1;
  END LOOP;

  RETURN v_count;
END $$;


--
-- Name: release_lease(bigint); Type: FUNCTION; Schema: messaging; Owner: -
--

CREATE FUNCTION messaging.release_lease(p_epoch bigint) RETURNS void
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'messaging', 'public', 'pg_temp'
    AS $$
  UPDATE messaging.writer_lease SET expires_at = now() WHERE id = 1 AND epoch = p_epoch
$$;


--
-- Name: renew_lease(bigint, integer); Type: FUNCTION; Schema: messaging; Owner: -
--

CREATE FUNCTION messaging.renew_lease(p_epoch bigint, p_ttl_seconds integer DEFAULT 15) RETURNS boolean
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'messaging', 'public', 'pg_temp'
    AS $$
  WITH r AS (
    UPDATE messaging.writer_lease
       SET expires_at = now() + make_interval(secs => p_ttl_seconds)
     WHERE id = 1 AND epoch = p_epoch AND expires_at > now()
     RETURNING 1
  )
  SELECT EXISTS (SELECT 1 FROM r)
$$;


--
-- Name: subscribe(text, text); Type: FUNCTION; Schema: messaging; Owner: -
--

CREATE FUNCTION messaging.subscribe(p_consumer text, p_event_type text) RETURNS void
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'messaging', 'public', 'pg_temp'
    AS $$
  INSERT INTO messaging.subscription (consumer, event_type)
  VALUES (p_consumer, p_event_type) ON CONFLICT DO NOTHING
$$;


--
-- Name: consumer_advance(text, bigint); Type: FUNCTION; Schema: sample; Owner: -
--

CREATE FUNCTION sample.consumer_advance(p_consumer text, p_log_seq bigint) RETURNS void
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'sample', 'public', 'pg_temp'
    AS $$
  UPDATE sample.offset SET log_seq = p_log_seq, updated_at = now()
   WHERE consumer = p_consumer AND log_seq < p_log_seq
$$;


--
-- Name: consumer_applied_seq(text, uuid); Type: FUNCTION; Schema: sample; Owner: -
--

CREATE FUNCTION sample.consumer_applied_seq(p_consumer text, p_aggregate_id uuid) RETURNS bigint
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'sample', 'public', 'pg_temp'
    AS $$
  SELECT max(aggregate_seq) FROM sample.inbox
   WHERE consumer = p_consumer AND aggregate_id = p_aggregate_id
$$;


--
-- Name: consumer_dead_letter(text, uuid, uuid, uuid, bigint, jsonb, text, bigint); Type: FUNCTION; Schema: sample; Owner: -
--

CREATE FUNCTION sample.consumer_dead_letter(p_consumer text, p_event_id uuid, p_tenant_id uuid, p_aggregate_id uuid, p_aggregate_seq bigint, p_payload jsonb, p_error text, p_log_seq bigint) RETURNS integer
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'sample', 'public', 'pg_temp'
    AS $$
DECLARE
  v_attempts int;
BEGIN
  INSERT INTO sample.dead_letter
    (id, consumer, event_id, tenant_id, aggregate_id, aggregate_seq,
     payload, error, attempts, log_seq)
  VALUES (gen_random_uuid(), p_consumer, p_event_id, p_tenant_id, p_aggregate_id,
          p_aggregate_seq, p_payload, p_error, 1, p_log_seq)
  ON CONFLICT (consumer, event_id)
  DO UPDATE SET attempts = sample.dead_letter.attempts + 1,
                error = p_error, log_seq = p_log_seq
  RETURNING attempts INTO v_attempts;
  RETURN v_attempts;
END $$;


--
-- Name: consumer_dead_letters(text); Type: FUNCTION; Schema: sample; Owner: -
--

CREATE FUNCTION sample.consumer_dead_letters(p_consumer text) RETURNS TABLE(id uuid, event_id uuid, tenant_id uuid, aggregate_id uuid, aggregate_seq bigint, attempts integer, log_seq bigint, error text, skipped_reason text, created_at timestamp with time zone)
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'sample', 'public', 'pg_temp'
    AS $$
  SELECT d.id, d.event_id, d.tenant_id, d.aggregate_id, d.aggregate_seq,
         d.attempts, d.log_seq, d.error, d.skipped_reason, d.created_at
    FROM sample.dead_letter d
   WHERE d.consumer = p_consumer
   ORDER BY d.created_at
$$;


--
-- Name: consumer_ensure(text, bigint); Type: FUNCTION; Schema: sample; Owner: -
--

CREATE FUNCTION sample.consumer_ensure(p_consumer text, p_start_seq bigint DEFAULT 0) RETURNS void
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'sample', 'public', 'pg_temp'
    AS $$
  INSERT INTO sample.offset (consumer, log_seq) VALUES (p_consumer, p_start_seq)
  ON CONFLICT (consumer) DO NOTHING
$$;


--
-- Name: consumer_inbox_count(text); Type: FUNCTION; Schema: sample; Owner: -
--

CREATE FUNCTION sample.consumer_inbox_count(p_consumer text) RETURNS bigint
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'sample', 'public', 'pg_temp'
    AS $$
  SELECT count(*) FROM sample.inbox WHERE consumer = p_consumer
$$;


--
-- Name: consumer_is_dead(text, uuid, integer); Type: FUNCTION; Schema: sample; Owner: -
--

CREATE FUNCTION sample.consumer_is_dead(p_consumer text, p_event_id uuid, p_max_attempts integer) RETURNS boolean
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'sample', 'public', 'pg_temp'
    AS $$
  SELECT EXISTS (SELECT 1 FROM sample.dead_letter
                  WHERE consumer = p_consumer
                    AND event_id = p_event_id
                    AND (attempts >= p_max_attempts OR skipped_reason IS NOT NULL))
$$;


--
-- Name: consumer_is_parked(text, uuid); Type: FUNCTION; Schema: sample; Owner: -
--

CREATE FUNCTION sample.consumer_is_parked(p_consumer text, p_event_id uuid) RETURNS boolean
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'sample', 'public', 'pg_temp'
    AS $$
  SELECT EXISTS (SELECT 1 FROM sample.parked_event
                  WHERE consumer = p_consumer AND event_id = p_event_id)
$$;


--
-- Name: consumer_offset(text); Type: FUNCTION; Schema: sample; Owner: -
--

CREATE FUNCTION sample.consumer_offset(p_consumer text) RETURNS bigint
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'sample', 'public', 'pg_temp'
    AS $$
  SELECT coalesce((SELECT log_seq FROM sample.offset WHERE consumer = p_consumer), 0)
$$;


--
-- Name: consumer_park(text, uuid, uuid, uuid, bigint, bigint, bigint); Type: FUNCTION; Schema: sample; Owner: -
--

CREATE FUNCTION sample.consumer_park(p_consumer text, p_event_id uuid, p_tenant_id uuid, p_aggregate_id uuid, p_aggregate_seq bigint, p_expected_seq bigint, p_log_seq bigint) RETURNS void
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'sample', 'public', 'pg_temp'
    AS $$
  INSERT INTO sample.parked_event
    (consumer, event_id, tenant_id, aggregate_id, aggregate_seq, expected_seq, log_seq)
  VALUES (p_consumer, p_event_id, p_tenant_id, p_aggregate_id, p_aggregate_seq, p_expected_seq, p_log_seq)
  ON CONFLICT (consumer, event_id) DO NOTHING
$$;


--
-- Name: consumer_record(text, uuid, uuid, uuid, bigint, bigint); Type: FUNCTION; Schema: sample; Owner: -
--

CREATE FUNCTION sample.consumer_record(p_consumer text, p_event_id uuid, p_tenant_id uuid, p_aggregate_id uuid, p_aggregate_seq bigint, p_log_seq bigint) RETURNS boolean
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'sample', 'public', 'pg_temp'
    AS $$
BEGIN
  INSERT INTO sample.inbox (consumer, event_id, tenant_id, aggregate_id, aggregate_seq)
  VALUES (p_consumer, p_event_id, p_tenant_id, p_aggregate_id, p_aggregate_seq)
  ON CONFLICT (consumer, event_id) DO NOTHING;

  PERFORM sample.consumer_advance(p_consumer, p_log_seq);
  RETURN TRUE;
END $$;


--
-- Name: consumer_release_followers(text, uuid, bigint); Type: FUNCTION; Schema: sample; Owner: -
--

CREATE FUNCTION sample.consumer_release_followers(p_consumer text, p_aggregate_id uuid, p_after_seq bigint) RETURNS bigint
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'sample', 'public', 'pg_temp'
    AS $$
DECLARE
  v_min bigint;
BEGIN
  SELECT min(log_seq) INTO v_min FROM sample.parked_event
   WHERE consumer = p_consumer AND aggregate_id = p_aggregate_id AND aggregate_seq > p_after_seq;

  IF v_min IS NULL THEN
    RETURN NULL;
  END IF;

  DELETE FROM sample.parked_event
   WHERE consumer = p_consumer AND aggregate_id = p_aggregate_id AND aggregate_seq > p_after_seq;

  RETURN v_min;
END $$;


--
-- Name: consumer_rewind(text, bigint); Type: FUNCTION; Schema: sample; Owner: -
--

CREATE FUNCTION sample.consumer_rewind(p_consumer text, p_log_seq bigint) RETURNS void
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'sample', 'public', 'pg_temp'
    AS $$
  UPDATE sample.offset SET log_seq = p_log_seq, updated_at = now()
   WHERE consumer = p_consumer
$$;


--
-- Name: consumer_seen(text, uuid); Type: FUNCTION; Schema: sample; Owner: -
--

CREATE FUNCTION sample.consumer_seen(p_consumer text, p_event_id uuid) RETURNS boolean
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'sample', 'public', 'pg_temp'
    AS $$
  SELECT EXISTS (SELECT 1 FROM sample.inbox
                  WHERE consumer = p_consumer AND event_id = p_event_id)
$$;


--
-- Name: dlq_replay_aggregate(text, uuid); Type: FUNCTION; Schema: sample; Owner: -
--

CREATE FUNCTION sample.dlq_replay_aggregate(p_consumer text, p_aggregate_id uuid) RETURNS integer
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'sample', 'public', 'pg_temp'
    AS $$
DECLARE
  v_min_log bigint;
  v_count   int;
BEGIN
  SELECT min(log_seq) INTO v_min_log
    FROM sample.dead_letter
   WHERE consumer = p_consumer AND aggregate_id = p_aggregate_id AND skipped_reason IS NULL;

  IF v_min_log IS NULL THEN
    RETURN 0;
  END IF;

  WITH cleared AS (
    DELETE FROM sample.dead_letter
     WHERE consumer = p_consumer AND aggregate_id = p_aggregate_id AND skipped_reason IS NULL
     RETURNING 1
  )
  SELECT count(*)::int INTO v_count FROM cleared;

  -- K09-T09: rewind so the re-queued events are actually re-read, in log_seq
  -- order, after the fix.
  UPDATE sample.offset
     SET log_seq = v_min_log - 1, updated_at = now()
   WHERE consumer = p_consumer AND log_seq >= v_min_log;

  -- The aggregate is released, so anything previously parked for it is stale.
  DELETE FROM sample.parked_event
   WHERE consumer = p_consumer AND aggregate_id = p_aggregate_id;

  PERFORM audit.append('MESSAGING.DLQ_REPLAY', 'aggregate', p_aggregate_id, NULL,
                       jsonb_build_object('consumer', p_consumer, 'replayed', v_count));
  RETURN v_count;
END $$;


--
-- Name: dlq_skip(uuid, text); Type: FUNCTION; Schema: sample; Owner: -
--

CREATE FUNCTION sample.dlq_skip(p_id uuid, p_reason text) RETURNS void
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'sample', 'public', 'pg_temp'
    AS $$
BEGIN
  IF p_reason IS NULL OR length(btrim(p_reason)) = 0 THEN
    RAISE EXCEPTION 'dlq_skip requires a reason';
  END IF;
  UPDATE sample.dead_letter
     SET skipped_reason = p_reason
   WHERE id = p_id;
  IF NOT FOUND THEN
    RAISE EXCEPTION 'dead_letter % not found', p_id;
  END IF;
  -- K09-T10: skipping a dead letter is an operator override and must be
  -- attributable, so it appends to the audit chain in the same transaction.
  PERFORM audit.append('MESSAGING.DLQ_SKIP', 'dead_letter', p_id, NULL,
                       jsonb_build_object('reason', p_reason));
END $$;


--
-- Name: next_aggregate_seq(uuid, uuid); Type: FUNCTION; Schema: sample; Owner: -
--

CREATE FUNCTION sample.next_aggregate_seq(p_aggregate_id uuid, p_tenant_id uuid) RETURNS bigint
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path TO 'sample', 'public', 'pg_temp'
    AS $$
DECLARE
  v_seq bigint;
BEGIN
  INSERT INTO sample.aggregate_sequence (aggregate_id, tenant_id, last_seq)
  VALUES (p_aggregate_id, p_tenant_id, 1)
  ON CONFLICT (aggregate_id) DO UPDATE
    SET last_seq = sample.aggregate_sequence.last_seq + 1
  RETURNING last_seq INTO v_seq;
  RETURN v_seq;
END $$;


--
-- Name: outbox_ack(uuid[]); Type: FUNCTION; Schema: sample; Owner: -
--

CREATE FUNCTION sample.outbox_ack(p_ids uuid[]) RETURNS integer
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'sample', 'public', 'pg_temp'
    AS $$
  WITH ack AS (
    UPDATE sample.outbox SET published_at = now()
     WHERE id = ANY(p_ids) AND published_at IS NULL
     RETURNING 1
  )
  SELECT count(*)::int FROM ack
$$;


--
-- Name: outbox_fetch(integer); Type: FUNCTION; Schema: sample; Owner: -
--

CREATE FUNCTION sample.outbox_fetch(p_limit integer) RETURNS TABLE(id uuid, tenant_id uuid, aggregate_type text, aggregate_id uuid, aggregate_seq bigint, event_type text, event_version integer, payload jsonb, metadata jsonb, correlation_id text, causation_id uuid, occurred_at timestamp with time zone)
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'sample', 'public', 'pg_temp'
    AS $$
  SELECT o.id, o.tenant_id, o.aggregate_type, o.aggregate_id,
         o.aggregate_seq, o.event_type, o.event_version,
         o.payload, o.metadata, o.correlation_id, o.causation_id, o.occurred_at
    FROM sample.outbox o
   WHERE o.published_at IS NULL
   ORDER BY o.aggregate_id, o.aggregate_seq
   LIMIT p_limit
   FOR UPDATE SKIP LOCKED
$$;


--
-- Name: parked_for_consumer(text); Type: FUNCTION; Schema: sample; Owner: -
--

CREATE FUNCTION sample.parked_for_consumer(p_consumer text) RETURNS TABLE(consumer text, aggregate_id uuid, aggregate_seq bigint, expected_seq bigint, parked_at timestamp with time zone, age_seconds numeric)
    LANGUAGE sql SECURITY DEFINER
    SET search_path TO 'sample', 'public', 'pg_temp'
    AS $$
  SELECT p.consumer, p.aggregate_id, p.aggregate_seq, p.expected_seq, p.parked_at,
         extract(epoch FROM now() - p.parked_at) AS age_seconds
    FROM sample.parked_event p
   WHERE p.consumer = p_consumer
   ORDER BY p.parked_at
$$;


SET default_table_access_method = heap;

--
-- Name: audit_entry_202612; Type: TABLE; Schema: audit; Owner: -
--

CREATE TABLE audit.audit_entry_202612 (
    seq bigint NOT NULL,
    occurred_at timestamp with time zone DEFAULT now() NOT NULL,
    tenant_id uuid,
    actor_id uuid,
    actor_role text,
    action text NOT NULL,
    resource_type text,
    resource_id uuid,
    purpose text,
    correlation_id text,
    details jsonb,
    chain_pos bigint,
    prev_hash bytea,
    entry_hash bytea
);


--
-- Name: audit_entry_202701; Type: TABLE; Schema: audit; Owner: -
--

CREATE TABLE audit.audit_entry_202701 (
    seq bigint NOT NULL,
    occurred_at timestamp with time zone DEFAULT now() NOT NULL,
    tenant_id uuid,
    actor_id uuid,
    actor_role text,
    action text NOT NULL,
    resource_type text,
    resource_id uuid,
    purpose text,
    correlation_id text,
    details jsonb,
    chain_pos bigint,
    prev_hash bytea,
    entry_hash bytea
);


--
-- Name: audit_entry_seq_seq; Type: SEQUENCE; Schema: audit; Owner: -
--

ALTER TABLE audit.audit_entry ALTER COLUMN seq ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME audit.audit_entry_seq_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);


--
-- Name: aggregate_sequence; Type: TABLE; Schema: kernel; Owner: -
--

CREATE TABLE kernel.aggregate_sequence (
    aggregate_id uuid NOT NULL,
    tenant_id uuid NOT NULL,
    last_seq bigint DEFAULT 0 NOT NULL
);

ALTER TABLE ONLY kernel.aggregate_sequence FORCE ROW LEVEL SECURITY;


--
-- Name: job_schedule; Type: TABLE; Schema: kernel; Owner: -
--

CREATE TABLE kernel.job_schedule (
    id uuid NOT NULL,
    tenant_id uuid NOT NULL,
    module text NOT NULL,
    job_type text NOT NULL,
    payload jsonb DEFAULT '{}'::jsonb NOT NULL,
    unique_key text,
    due_at timestamp with time zone NOT NULL,
    recurrence_interval interval,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT job_schedule_module_format CHECK ((module ~ '^[a-z][a-z0-9_]*$'::text)),
    CONSTRAINT job_schedule_recurrence_positive CHECK (((recurrence_interval IS NULL) OR (recurrence_interval > '00:00:00'::interval))),
    CONSTRAINT job_schedule_type_format CHECK ((job_type ~ '^[a-z][a-z0-9_]*$'::text))
);

ALTER TABLE ONLY kernel.job_schedule FORCE ROW LEVEL SECURITY;


--
-- Name: outbox; Type: TABLE; Schema: kernel; Owner: -
--

CREATE TABLE kernel.outbox (
    id uuid NOT NULL,
    tenant_id uuid NOT NULL,
    aggregate_type text NOT NULL,
    aggregate_id uuid NOT NULL,
    aggregate_seq bigint NOT NULL,
    event_type text NOT NULL,
    event_version integer DEFAULT 1 NOT NULL,
    payload jsonb NOT NULL,
    metadata jsonb DEFAULT '{}'::jsonb NOT NULL,
    correlation_id text,
    causation_id uuid,
    occurred_at timestamp with time zone DEFAULT now() NOT NULL,
    published_at timestamp with time zone
);

ALTER TABLE ONLY kernel.outbox FORCE ROW LEVEL SECURITY;


--
-- Name: event_dedup; Type: TABLE; Schema: messaging; Owner: -
--

CREATE TABLE messaging.event_dedup (
    event_id uuid NOT NULL,
    log_seq bigint NOT NULL,
    inserted_at timestamp with time zone DEFAULT now() NOT NULL
);


--
-- Name: event_log; Type: TABLE; Schema: messaging; Owner: -
--

CREATE TABLE messaging.event_log (
    log_seq bigint NOT NULL,
    event_id uuid NOT NULL,
    tenant_id uuid NOT NULL,
    producer text NOT NULL,
    event_type text NOT NULL,
    event_version integer DEFAULT 1 NOT NULL,
    aggregate_type text,
    aggregate_id uuid,
    aggregate_seq bigint,
    payload jsonb NOT NULL,
    metadata jsonb DEFAULT '{}'::jsonb NOT NULL,
    correlation_id text,
    causation_id uuid,
    occurred_at timestamp with time zone NOT NULL,
    recorded_at timestamp with time zone DEFAULT now() NOT NULL
)
PARTITION BY RANGE (recorded_at);


--
-- Name: event_log_202612; Type: TABLE; Schema: messaging; Owner: -
--

CREATE TABLE messaging.event_log_202612 (
    log_seq bigint NOT NULL,
    event_id uuid NOT NULL,
    tenant_id uuid NOT NULL,
    producer text NOT NULL,
    event_type text NOT NULL,
    event_version integer DEFAULT 1 NOT NULL,
    aggregate_type text,
    aggregate_id uuid,
    aggregate_seq bigint,
    payload jsonb NOT NULL,
    metadata jsonb DEFAULT '{}'::jsonb NOT NULL,
    correlation_id text,
    causation_id uuid,
    occurred_at timestamp with time zone NOT NULL,
    recorded_at timestamp with time zone DEFAULT now() NOT NULL
);


--
-- Name: event_log_202701; Type: TABLE; Schema: messaging; Owner: -
--

CREATE TABLE messaging.event_log_202701 (
    log_seq bigint NOT NULL,
    event_id uuid NOT NULL,
    tenant_id uuid NOT NULL,
    producer text NOT NULL,
    event_type text NOT NULL,
    event_version integer DEFAULT 1 NOT NULL,
    aggregate_type text,
    aggregate_id uuid,
    aggregate_seq bigint,
    payload jsonb NOT NULL,
    metadata jsonb DEFAULT '{}'::jsonb NOT NULL,
    correlation_id text,
    causation_id uuid,
    occurred_at timestamp with time zone NOT NULL,
    recorded_at timestamp with time zone DEFAULT now() NOT NULL
);


--
-- Name: log_counter; Type: TABLE; Schema: messaging; Owner: -
--

CREATE TABLE messaging.log_counter (
    id integer DEFAULT 1 NOT NULL,
    last_seq bigint DEFAULT 0 NOT NULL,
    CONSTRAINT log_counter_id_check CHECK ((id = 1))
);


--
-- Name: subscription; Type: TABLE; Schema: messaging; Owner: -
--

CREATE TABLE messaging.subscription (
    consumer text NOT NULL,
    event_type text NOT NULL
);


--
-- Name: writer_lease; Type: TABLE; Schema: messaging; Owner: -
--

CREATE TABLE messaging.writer_lease (
    id integer DEFAULT 1 NOT NULL,
    epoch bigint DEFAULT 0 NOT NULL,
    owner text,
    acquired_at timestamp with time zone,
    expires_at timestamp with time zone,
    CONSTRAINT writer_lease_id_check CHECK ((id = 1))
);


--
-- Name: tenant; Type: TABLE; Schema: platform; Owner: -
--

CREATE TABLE platform.tenant (
    id uuid NOT NULL,
    code character(2) NOT NULL,
    name_ar text NOT NULL,
    name_en text,
    status text DEFAULT 'ACTIVE'::text NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT tenant_code_upper CHECK (((code)::text = upper((code)::text)))
);


--
-- Name: schema_migrations; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.schema_migrations (
    version text NOT NULL,
    applied_at timestamp with time zone DEFAULT now() NOT NULL,
    checksum text NOT NULL
);


--
-- Name: aggregate_sequence; Type: TABLE; Schema: sample; Owner: -
--

CREATE TABLE sample.aggregate_sequence (
    aggregate_id uuid NOT NULL,
    tenant_id uuid NOT NULL,
    last_seq bigint DEFAULT 0 NOT NULL
);

ALTER TABLE ONLY sample.aggregate_sequence FORCE ROW LEVEL SECURITY;


--
-- Name: dead_letter; Type: TABLE; Schema: sample; Owner: -
--

CREATE TABLE sample.dead_letter (
    id uuid NOT NULL,
    consumer text NOT NULL,
    event_id uuid NOT NULL,
    tenant_id uuid NOT NULL,
    aggregate_id uuid,
    aggregate_seq bigint,
    payload jsonb,
    error text NOT NULL,
    attempts integer DEFAULT 0 NOT NULL,
    log_seq bigint,
    skipped_reason text,
    created_at timestamp with time zone DEFAULT now() NOT NULL
);

ALTER TABLE ONLY sample.dead_letter FORCE ROW LEVEL SECURITY;


--
-- Name: idempotency_key; Type: TABLE; Schema: sample; Owner: -
--

CREATE TABLE sample.idempotency_key (
    tenant_id uuid NOT NULL,
    user_id uuid NOT NULL,
    key text NOT NULL,
    request_hash text NOT NULL,
    status text DEFAULT 'IN_PROGRESS'::text NOT NULL,
    response jsonb,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    expires_at timestamp with time zone DEFAULT (now() + '48:00:00'::interval) NOT NULL
);

ALTER TABLE ONLY sample.idempotency_key FORCE ROW LEVEL SECURITY;


--
-- Name: inbox; Type: TABLE; Schema: sample; Owner: -
--

CREATE TABLE sample.inbox (
    consumer text NOT NULL,
    event_id uuid NOT NULL,
    tenant_id uuid NOT NULL,
    aggregate_id uuid,
    aggregate_seq bigint,
    processed_at timestamp with time zone DEFAULT now() NOT NULL
);

ALTER TABLE ONLY sample.inbox FORCE ROW LEVEL SECURITY;


--
-- Name: item; Type: TABLE; Schema: sample; Owner: -
--

CREATE TABLE sample.item (
    id uuid NOT NULL,
    tenant_id uuid NOT NULL,
    public_id text NOT NULL,
    name text NOT NULL,
    seq bigint NOT NULL,
    created_by uuid,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL
);

ALTER TABLE ONLY sample.item FORCE ROW LEVEL SECURITY;


--
-- Name: offset; Type: TABLE; Schema: sample; Owner: -
--

CREATE TABLE sample."offset" (
    consumer text NOT NULL,
    tenant_id uuid,
    log_seq bigint DEFAULT 0 NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL
);

ALTER TABLE ONLY sample."offset" FORCE ROW LEVEL SECURITY;


--
-- Name: outbox; Type: TABLE; Schema: sample; Owner: -
--

CREATE TABLE sample.outbox (
    id uuid NOT NULL,
    tenant_id uuid NOT NULL,
    aggregate_type text NOT NULL,
    aggregate_id uuid NOT NULL,
    aggregate_seq bigint NOT NULL,
    event_type text NOT NULL,
    event_version integer DEFAULT 1 NOT NULL,
    payload jsonb NOT NULL,
    metadata jsonb DEFAULT '{}'::jsonb NOT NULL,
    correlation_id text,
    causation_id uuid,
    occurred_at timestamp with time zone DEFAULT now() NOT NULL,
    published_at timestamp with time zone
);

ALTER TABLE ONLY sample.outbox FORCE ROW LEVEL SECURITY;


--
-- Name: parked_event; Type: TABLE; Schema: sample; Owner: -
--

CREATE TABLE sample.parked_event (
    consumer text NOT NULL,
    event_id uuid NOT NULL,
    tenant_id uuid NOT NULL,
    aggregate_id uuid NOT NULL,
    aggregate_seq bigint NOT NULL,
    expected_seq bigint NOT NULL,
    log_seq bigint NOT NULL,
    parked_at timestamp with time zone DEFAULT now() NOT NULL
);

ALTER TABLE ONLY sample.parked_event FORCE ROW LEVEL SECURITY;


--
-- Name: audit_entry_202612; Type: TABLE ATTACH; Schema: audit; Owner: -
--

ALTER TABLE ONLY audit.audit_entry ATTACH PARTITION audit.audit_entry_202612 FOR VALUES FROM ('2026-12-01 00:00:00+00') TO ('2027-01-01 00:00:00+00');


--
-- Name: audit_entry_202701; Type: TABLE ATTACH; Schema: audit; Owner: -
--

ALTER TABLE ONLY audit.audit_entry ATTACH PARTITION audit.audit_entry_202701 FOR VALUES FROM ('2027-01-01 00:00:00+00') TO ('2027-02-01 00:00:00+00');


--
-- Name: event_log_202612; Type: TABLE ATTACH; Schema: messaging; Owner: -
--

ALTER TABLE ONLY messaging.event_log ATTACH PARTITION messaging.event_log_202612 FOR VALUES FROM ('2026-12-01 00:00:00+00') TO ('2027-01-01 00:00:00+00');


--
-- Name: event_log_202701; Type: TABLE ATTACH; Schema: messaging; Owner: -
--

ALTER TABLE ONLY messaging.event_log ATTACH PARTITION messaging.event_log_202701 FOR VALUES FROM ('2027-01-01 00:00:00+00') TO ('2027-02-01 00:00:00+00');


--
-- Name: audit_entry audit_entry_pkey; Type: CONSTRAINT; Schema: audit; Owner: -
--

ALTER TABLE ONLY audit.audit_entry
    ADD CONSTRAINT audit_entry_pkey PRIMARY KEY (occurred_at, seq);


--
-- Name: audit_entry_202612 audit_entry_202612_pkey; Type: CONSTRAINT; Schema: audit; Owner: -
--

ALTER TABLE ONLY audit.audit_entry_202612
    ADD CONSTRAINT audit_entry_202612_pkey PRIMARY KEY (occurred_at, seq);


--
-- Name: audit_entry_202701 audit_entry_202701_pkey; Type: CONSTRAINT; Schema: audit; Owner: -
--

ALTER TABLE ONLY audit.audit_entry_202701
    ADD CONSTRAINT audit_entry_202701_pkey PRIMARY KEY (occurred_at, seq);


--
-- Name: aggregate_sequence aggregate_sequence_pkey; Type: CONSTRAINT; Schema: kernel; Owner: -
--

ALTER TABLE ONLY kernel.aggregate_sequence
    ADD CONSTRAINT aggregate_sequence_pkey PRIMARY KEY (aggregate_id);


--
-- Name: job_schedule job_schedule_pkey; Type: CONSTRAINT; Schema: kernel; Owner: -
--

ALTER TABLE ONLY kernel.job_schedule
    ADD CONSTRAINT job_schedule_pkey PRIMARY KEY (id);


--
-- Name: outbox outbox_aggregate_seq_unique; Type: CONSTRAINT; Schema: kernel; Owner: -
--

ALTER TABLE ONLY kernel.outbox
    ADD CONSTRAINT outbox_aggregate_seq_unique UNIQUE (aggregate_id, aggregate_seq);


--
-- Name: outbox outbox_pkey; Type: CONSTRAINT; Schema: kernel; Owner: -
--

ALTER TABLE ONLY kernel.outbox
    ADD CONSTRAINT outbox_pkey PRIMARY KEY (id);


--
-- Name: event_dedup event_dedup_pkey; Type: CONSTRAINT; Schema: messaging; Owner: -
--

ALTER TABLE ONLY messaging.event_dedup
    ADD CONSTRAINT event_dedup_pkey PRIMARY KEY (event_id);


--
-- Name: event_log event_log_pkey; Type: CONSTRAINT; Schema: messaging; Owner: -
--

ALTER TABLE ONLY messaging.event_log
    ADD CONSTRAINT event_log_pkey PRIMARY KEY (recorded_at, log_seq);


--
-- Name: event_log_202612 event_log_202612_pkey; Type: CONSTRAINT; Schema: messaging; Owner: -
--

ALTER TABLE ONLY messaging.event_log_202612
    ADD CONSTRAINT event_log_202612_pkey PRIMARY KEY (recorded_at, log_seq);


--
-- Name: event_log_202701 event_log_202701_pkey; Type: CONSTRAINT; Schema: messaging; Owner: -
--

ALTER TABLE ONLY messaging.event_log_202701
    ADD CONSTRAINT event_log_202701_pkey PRIMARY KEY (recorded_at, log_seq);


--
-- Name: log_counter log_counter_pkey; Type: CONSTRAINT; Schema: messaging; Owner: -
--

ALTER TABLE ONLY messaging.log_counter
    ADD CONSTRAINT log_counter_pkey PRIMARY KEY (id);


--
-- Name: subscription subscription_pkey; Type: CONSTRAINT; Schema: messaging; Owner: -
--

ALTER TABLE ONLY messaging.subscription
    ADD CONSTRAINT subscription_pkey PRIMARY KEY (consumer, event_type);


--
-- Name: writer_lease writer_lease_pkey; Type: CONSTRAINT; Schema: messaging; Owner: -
--

ALTER TABLE ONLY messaging.writer_lease
    ADD CONSTRAINT writer_lease_pkey PRIMARY KEY (id);


--
-- Name: tenant tenant_code_key; Type: CONSTRAINT; Schema: platform; Owner: -
--

ALTER TABLE ONLY platform.tenant
    ADD CONSTRAINT tenant_code_key UNIQUE (code);


--
-- Name: tenant tenant_pkey; Type: CONSTRAINT; Schema: platform; Owner: -
--

ALTER TABLE ONLY platform.tenant
    ADD CONSTRAINT tenant_pkey PRIMARY KEY (id);


--
-- Name: schema_migrations schema_migrations_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.schema_migrations
    ADD CONSTRAINT schema_migrations_pkey PRIMARY KEY (version);


--
-- Name: aggregate_sequence aggregate_sequence_pkey; Type: CONSTRAINT; Schema: sample; Owner: -
--

ALTER TABLE ONLY sample.aggregate_sequence
    ADD CONSTRAINT aggregate_sequence_pkey PRIMARY KEY (aggregate_id);


--
-- Name: dead_letter dead_letter_pkey; Type: CONSTRAINT; Schema: sample; Owner: -
--

ALTER TABLE ONLY sample.dead_letter
    ADD CONSTRAINT dead_letter_pkey PRIMARY KEY (id);


--
-- Name: dead_letter dlq_unique; Type: CONSTRAINT; Schema: sample; Owner: -
--

ALTER TABLE ONLY sample.dead_letter
    ADD CONSTRAINT dlq_unique UNIQUE (consumer, event_id);


--
-- Name: idempotency_key idempotency_key_pkey; Type: CONSTRAINT; Schema: sample; Owner: -
--

ALTER TABLE ONLY sample.idempotency_key
    ADD CONSTRAINT idempotency_key_pkey PRIMARY KEY (tenant_id, user_id, key);


--
-- Name: inbox inbox_pkey; Type: CONSTRAINT; Schema: sample; Owner: -
--

ALTER TABLE ONLY sample.inbox
    ADD CONSTRAINT inbox_pkey PRIMARY KEY (consumer, event_id);


--
-- Name: item item_pkey; Type: CONSTRAINT; Schema: sample; Owner: -
--

ALTER TABLE ONLY sample.item
    ADD CONSTRAINT item_pkey PRIMARY KEY (id);


--
-- Name: item item_public_id_unique; Type: CONSTRAINT; Schema: sample; Owner: -
--

ALTER TABLE ONLY sample.item
    ADD CONSTRAINT item_public_id_unique UNIQUE (tenant_id, public_id);


--
-- Name: offset offset_pkey; Type: CONSTRAINT; Schema: sample; Owner: -
--

ALTER TABLE ONLY sample."offset"
    ADD CONSTRAINT offset_pkey PRIMARY KEY (consumer);


--
-- Name: outbox outbox_aggregate_seq_unique; Type: CONSTRAINT; Schema: sample; Owner: -
--

ALTER TABLE ONLY sample.outbox
    ADD CONSTRAINT outbox_aggregate_seq_unique UNIQUE (aggregate_id, aggregate_seq);


--
-- Name: outbox outbox_pkey; Type: CONSTRAINT; Schema: sample; Owner: -
--

ALTER TABLE ONLY sample.outbox
    ADD CONSTRAINT outbox_pkey PRIMARY KEY (id);


--
-- Name: parked_event parked_event_pkey; Type: CONSTRAINT; Schema: sample; Owner: -
--

ALTER TABLE ONLY sample.parked_event
    ADD CONSTRAINT parked_event_pkey PRIMARY KEY (consumer, event_id);


--
-- Name: audit_entry_tenant_idx; Type: INDEX; Schema: audit; Owner: -
--

CREATE INDEX audit_entry_tenant_idx ON ONLY audit.audit_entry USING btree (tenant_id, occurred_at DESC);


--
-- Name: audit_entry_202612_tenant_id_occurred_at_idx; Type: INDEX; Schema: audit; Owner: -
--

CREATE INDEX audit_entry_202612_tenant_id_occurred_at_idx ON audit.audit_entry_202612 USING btree (tenant_id, occurred_at DESC);


--
-- Name: audit_entry_chain_idx; Type: INDEX; Schema: audit; Owner: -
--

CREATE INDEX audit_entry_chain_idx ON ONLY audit.audit_entry USING btree (tenant_id, seq) WHERE (chain_pos IS NULL);


--
-- Name: audit_entry_202612_tenant_id_seq_idx; Type: INDEX; Schema: audit; Owner: -
--

CREATE INDEX audit_entry_202612_tenant_id_seq_idx ON audit.audit_entry_202612 USING btree (tenant_id, seq) WHERE (chain_pos IS NULL);


--
-- Name: audit_entry_202701_tenant_id_occurred_at_idx; Type: INDEX; Schema: audit; Owner: -
--

CREATE INDEX audit_entry_202701_tenant_id_occurred_at_idx ON audit.audit_entry_202701 USING btree (tenant_id, occurred_at DESC);


--
-- Name: audit_entry_202701_tenant_id_seq_idx; Type: INDEX; Schema: audit; Owner: -
--

CREATE INDEX audit_entry_202701_tenant_id_seq_idx ON audit.audit_entry_202701 USING btree (tenant_id, seq) WHERE (chain_pos IS NULL);


--
-- Name: aggregate_sequence_tenant_idx; Type: INDEX; Schema: kernel; Owner: -
--

CREATE INDEX aggregate_sequence_tenant_idx ON kernel.aggregate_sequence USING btree (tenant_id);


--
-- Name: job_schedule_due_idx; Type: INDEX; Schema: kernel; Owner: -
--

CREATE INDEX job_schedule_due_idx ON kernel.job_schedule USING btree (due_at);


--
-- Name: job_schedule_tenant_due_idx; Type: INDEX; Schema: kernel; Owner: -
--

CREATE INDEX job_schedule_tenant_due_idx ON kernel.job_schedule USING btree (tenant_id, due_at);


--
-- Name: job_schedule_unique_key_idx; Type: INDEX; Schema: kernel; Owner: -
--

CREATE UNIQUE INDEX job_schedule_unique_key_idx ON kernel.job_schedule USING btree (tenant_id, module, unique_key) WHERE (unique_key IS NOT NULL);


--
-- Name: outbox_unpublished_idx; Type: INDEX; Schema: kernel; Owner: -
--

CREATE INDEX outbox_unpublished_idx ON kernel.outbox USING btree (tenant_id, aggregate_id, aggregate_seq) WHERE (published_at IS NULL);


--
-- Name: event_log_type_idx; Type: INDEX; Schema: messaging; Owner: -
--

CREATE INDEX event_log_type_idx ON ONLY messaging.event_log USING btree (event_type, log_seq);


--
-- Name: event_log_202612_event_type_log_seq_idx; Type: INDEX; Schema: messaging; Owner: -
--

CREATE INDEX event_log_202612_event_type_log_seq_idx ON messaging.event_log_202612 USING btree (event_type, log_seq);


--
-- Name: event_log_agg_idx; Type: INDEX; Schema: messaging; Owner: -
--

CREATE INDEX event_log_agg_idx ON ONLY messaging.event_log USING btree (tenant_id, aggregate_id, aggregate_seq);


--
-- Name: event_log_202612_tenant_id_aggregate_id_aggregate_seq_idx; Type: INDEX; Schema: messaging; Owner: -
--

CREATE INDEX event_log_202612_tenant_id_aggregate_id_aggregate_seq_idx ON messaging.event_log_202612 USING btree (tenant_id, aggregate_id, aggregate_seq);


--
-- Name: event_log_tenant_idx; Type: INDEX; Schema: messaging; Owner: -
--

CREATE INDEX event_log_tenant_idx ON ONLY messaging.event_log USING btree (tenant_id, log_seq);


--
-- Name: event_log_202612_tenant_id_log_seq_idx; Type: INDEX; Schema: messaging; Owner: -
--

CREATE INDEX event_log_202612_tenant_id_log_seq_idx ON messaging.event_log_202612 USING btree (tenant_id, log_seq);


--
-- Name: event_log_202701_event_type_log_seq_idx; Type: INDEX; Schema: messaging; Owner: -
--

CREATE INDEX event_log_202701_event_type_log_seq_idx ON messaging.event_log_202701 USING btree (event_type, log_seq);


--
-- Name: event_log_202701_tenant_id_aggregate_id_aggregate_seq_idx; Type: INDEX; Schema: messaging; Owner: -
--

CREATE INDEX event_log_202701_tenant_id_aggregate_id_aggregate_seq_idx ON messaging.event_log_202701 USING btree (tenant_id, aggregate_id, aggregate_seq);


--
-- Name: event_log_202701_tenant_id_log_seq_idx; Type: INDEX; Schema: messaging; Owner: -
--

CREATE INDEX event_log_202701_tenant_id_log_seq_idx ON messaging.event_log_202701 USING btree (tenant_id, log_seq);


--
-- Name: aggregate_sequence_tenant_idx; Type: INDEX; Schema: sample; Owner: -
--

CREATE INDEX aggregate_sequence_tenant_idx ON sample.aggregate_sequence USING btree (tenant_id);


--
-- Name: dead_letter_aggregate_idx; Type: INDEX; Schema: sample; Owner: -
--

CREATE INDEX dead_letter_aggregate_idx ON sample.dead_letter USING btree (tenant_id, aggregate_id);


--
-- Name: dead_letter_tenant_idx; Type: INDEX; Schema: sample; Owner: -
--

CREATE INDEX dead_letter_tenant_idx ON sample.dead_letter USING btree (tenant_id, created_at DESC);


--
-- Name: inbox_tenant_idx; Type: INDEX; Schema: sample; Owner: -
--

CREATE INDEX inbox_tenant_idx ON sample.inbox USING btree (tenant_id, processed_at DESC);


--
-- Name: item_tenant_created_idx; Type: INDEX; Schema: sample; Owner: -
--

CREATE INDEX item_tenant_created_idx ON sample.item USING btree (tenant_id, created_at DESC);


--
-- Name: item_tenant_seq_idx; Type: INDEX; Schema: sample; Owner: -
--

CREATE INDEX item_tenant_seq_idx ON sample.item USING btree (tenant_id, seq);


--
-- Name: offset_tenant_idx; Type: INDEX; Schema: sample; Owner: -
--

CREATE INDEX offset_tenant_idx ON sample."offset" USING btree (tenant_id);


--
-- Name: outbox_unpublished_idx; Type: INDEX; Schema: sample; Owner: -
--

CREATE INDEX outbox_unpublished_idx ON sample.outbox USING btree (tenant_id, aggregate_id, aggregate_seq) WHERE (published_at IS NULL);


--
-- Name: parked_event_agg_idx; Type: INDEX; Schema: sample; Owner: -
--

CREATE INDEX parked_event_agg_idx ON sample.parked_event USING btree (consumer, aggregate_id, aggregate_seq);


--
-- Name: parked_event_tenant_idx; Type: INDEX; Schema: sample; Owner: -
--

CREATE INDEX parked_event_tenant_idx ON sample.parked_event USING btree (tenant_id, parked_at);


--
-- Name: audit_entry_202612_pkey; Type: INDEX ATTACH; Schema: audit; Owner: -
--

ALTER INDEX audit.audit_entry_pkey ATTACH PARTITION audit.audit_entry_202612_pkey;


--
-- Name: audit_entry_202612_tenant_id_occurred_at_idx; Type: INDEX ATTACH; Schema: audit; Owner: -
--

ALTER INDEX audit.audit_entry_tenant_idx ATTACH PARTITION audit.audit_entry_202612_tenant_id_occurred_at_idx;


--
-- Name: audit_entry_202612_tenant_id_seq_idx; Type: INDEX ATTACH; Schema: audit; Owner: -
--

ALTER INDEX audit.audit_entry_chain_idx ATTACH PARTITION audit.audit_entry_202612_tenant_id_seq_idx;


--
-- Name: audit_entry_202701_pkey; Type: INDEX ATTACH; Schema: audit; Owner: -
--

ALTER INDEX audit.audit_entry_pkey ATTACH PARTITION audit.audit_entry_202701_pkey;


--
-- Name: audit_entry_202701_tenant_id_occurred_at_idx; Type: INDEX ATTACH; Schema: audit; Owner: -
--

ALTER INDEX audit.audit_entry_tenant_idx ATTACH PARTITION audit.audit_entry_202701_tenant_id_occurred_at_idx;


--
-- Name: audit_entry_202701_tenant_id_seq_idx; Type: INDEX ATTACH; Schema: audit; Owner: -
--

ALTER INDEX audit.audit_entry_chain_idx ATTACH PARTITION audit.audit_entry_202701_tenant_id_seq_idx;


--
-- Name: event_log_202612_event_type_log_seq_idx; Type: INDEX ATTACH; Schema: messaging; Owner: -
--

ALTER INDEX messaging.event_log_type_idx ATTACH PARTITION messaging.event_log_202612_event_type_log_seq_idx;


--
-- Name: event_log_202612_pkey; Type: INDEX ATTACH; Schema: messaging; Owner: -
--

ALTER INDEX messaging.event_log_pkey ATTACH PARTITION messaging.event_log_202612_pkey;


--
-- Name: event_log_202612_tenant_id_aggregate_id_aggregate_seq_idx; Type: INDEX ATTACH; Schema: messaging; Owner: -
--

ALTER INDEX messaging.event_log_agg_idx ATTACH PARTITION messaging.event_log_202612_tenant_id_aggregate_id_aggregate_seq_idx;


--
-- Name: event_log_202612_tenant_id_log_seq_idx; Type: INDEX ATTACH; Schema: messaging; Owner: -
--

ALTER INDEX messaging.event_log_tenant_idx ATTACH PARTITION messaging.event_log_202612_tenant_id_log_seq_idx;


--
-- Name: event_log_202701_event_type_log_seq_idx; Type: INDEX ATTACH; Schema: messaging; Owner: -
--

ALTER INDEX messaging.event_log_type_idx ATTACH PARTITION messaging.event_log_202701_event_type_log_seq_idx;


--
-- Name: event_log_202701_pkey; Type: INDEX ATTACH; Schema: messaging; Owner: -
--

ALTER INDEX messaging.event_log_pkey ATTACH PARTITION messaging.event_log_202701_pkey;


--
-- Name: event_log_202701_tenant_id_aggregate_id_aggregate_seq_idx; Type: INDEX ATTACH; Schema: messaging; Owner: -
--

ALTER INDEX messaging.event_log_agg_idx ATTACH PARTITION messaging.event_log_202701_tenant_id_aggregate_id_aggregate_seq_idx;


--
-- Name: event_log_202701_tenant_id_log_seq_idx; Type: INDEX ATTACH; Schema: messaging; Owner: -
--

ALTER INDEX messaging.event_log_tenant_idx ATTACH PARTITION messaging.event_log_202701_tenant_id_log_seq_idx;


--
-- Name: audit_entry audit_entry_immutable; Type: TRIGGER; Schema: audit; Owner: -
--

CREATE TRIGGER audit_entry_immutable BEFORE DELETE OR UPDATE ON audit.audit_entry FOR EACH ROW EXECUTE FUNCTION audit.forbid_mutation();


--
-- Name: audit_entry audit_entry_no_truncate; Type: TRIGGER; Schema: audit; Owner: -
--

CREATE TRIGGER audit_entry_no_truncate BEFORE TRUNCATE ON audit.audit_entry FOR EACH STATEMENT EXECUTE FUNCTION audit.forbid_truncate();


--
-- Name: audit_entry_202612 audit_entry_no_truncate; Type: TRIGGER; Schema: audit; Owner: -
--

CREATE TRIGGER audit_entry_no_truncate BEFORE TRUNCATE ON audit.audit_entry_202612 FOR EACH STATEMENT EXECUTE FUNCTION audit.forbid_truncate();


--
-- Name: audit_entry_202701 audit_entry_no_truncate; Type: TRIGGER; Schema: audit; Owner: -
--

CREATE TRIGGER audit_entry_no_truncate BEFORE TRUNCATE ON audit.audit_entry_202701 FOR EACH STATEMENT EXECUTE FUNCTION audit.forbid_truncate();


--
-- Name: job_schedule job_schedule_tenant_id_fkey; Type: FK CONSTRAINT; Schema: kernel; Owner: -
--

ALTER TABLE ONLY kernel.job_schedule
    ADD CONSTRAINT job_schedule_tenant_id_fkey FOREIGN KEY (tenant_id) REFERENCES platform.tenant(id);


--
-- Name: item item_tenant_id_fkey; Type: FK CONSTRAINT; Schema: sample; Owner: -
--

ALTER TABLE ONLY sample.item
    ADD CONSTRAINT item_tenant_id_fkey FOREIGN KEY (tenant_id) REFERENCES platform.tenant(id);


--
-- Name: audit_entry; Type: ROW SECURITY; Schema: audit; Owner: -
--

ALTER TABLE audit.audit_entry ENABLE ROW LEVEL SECURITY;

--
-- Name: audit_entry tenant_isolation; Type: POLICY; Schema: audit; Owner: -
--

CREATE POLICY tenant_isolation ON audit.audit_entry USING ((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid));


--
-- Name: aggregate_sequence; Type: ROW SECURITY; Schema: kernel; Owner: -
--

ALTER TABLE kernel.aggregate_sequence ENABLE ROW LEVEL SECURITY;

--
-- Name: job_schedule; Type: ROW SECURITY; Schema: kernel; Owner: -
--

ALTER TABLE kernel.job_schedule ENABLE ROW LEVEL SECURITY;

--
-- Name: outbox; Type: ROW SECURITY; Schema: kernel; Owner: -
--

ALTER TABLE kernel.outbox ENABLE ROW LEVEL SECURITY;

--
-- Name: aggregate_sequence tenant_isolation; Type: POLICY; Schema: kernel; Owner: -
--

CREATE POLICY tenant_isolation ON kernel.aggregate_sequence USING (((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid) OR pg_has_role(CURRENT_USER, 'relay_reader'::name, 'member'::text))) WITH CHECK (((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid) OR pg_has_role(CURRENT_USER, 'relay_reader'::name, 'member'::text)));


--
-- Name: job_schedule tenant_isolation; Type: POLICY; Schema: kernel; Owner: -
--

CREATE POLICY tenant_isolation ON kernel.job_schedule USING (((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid) OR pg_has_role(CURRENT_USER, 'relay_reader'::name, 'member'::text))) WITH CHECK (((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid) OR pg_has_role(CURRENT_USER, 'relay_reader'::name, 'member'::text)));


--
-- Name: outbox tenant_isolation; Type: POLICY; Schema: kernel; Owner: -
--

CREATE POLICY tenant_isolation ON kernel.outbox USING (((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid) OR pg_has_role(CURRENT_USER, 'relay_reader'::name, 'member'::text))) WITH CHECK (((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid) OR pg_has_role(CURRENT_USER, 'relay_reader'::name, 'member'::text)));


--
-- Name: tenant; Type: ROW SECURITY; Schema: platform; Owner: -
--

ALTER TABLE platform.tenant ENABLE ROW LEVEL SECURITY;

--
-- Name: tenant tenant_read; Type: POLICY; Schema: platform; Owner: -
--

CREATE POLICY tenant_read ON platform.tenant FOR SELECT USING (true);


--
-- Name: aggregate_sequence; Type: ROW SECURITY; Schema: sample; Owner: -
--

ALTER TABLE sample.aggregate_sequence ENABLE ROW LEVEL SECURITY;

--
-- Name: dead_letter; Type: ROW SECURITY; Schema: sample; Owner: -
--

ALTER TABLE sample.dead_letter ENABLE ROW LEVEL SECURITY;

--
-- Name: idempotency_key; Type: ROW SECURITY; Schema: sample; Owner: -
--

ALTER TABLE sample.idempotency_key ENABLE ROW LEVEL SECURITY;

--
-- Name: inbox; Type: ROW SECURITY; Schema: sample; Owner: -
--

ALTER TABLE sample.inbox ENABLE ROW LEVEL SECURITY;

--
-- Name: item; Type: ROW SECURITY; Schema: sample; Owner: -
--

ALTER TABLE sample.item ENABLE ROW LEVEL SECURITY;

--
-- Name: offset; Type: ROW SECURITY; Schema: sample; Owner: -
--

ALTER TABLE sample."offset" ENABLE ROW LEVEL SECURITY;

--
-- Name: outbox; Type: ROW SECURITY; Schema: sample; Owner: -
--

ALTER TABLE sample.outbox ENABLE ROW LEVEL SECURITY;

--
-- Name: parked_event; Type: ROW SECURITY; Schema: sample; Owner: -
--

ALTER TABLE sample.parked_event ENABLE ROW LEVEL SECURITY;

--
-- Name: aggregate_sequence tenant_isolation; Type: POLICY; Schema: sample; Owner: -
--

CREATE POLICY tenant_isolation ON sample.aggregate_sequence USING ((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid)) WITH CHECK ((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid));


--
-- Name: dead_letter tenant_isolation; Type: POLICY; Schema: sample; Owner: -
--

CREATE POLICY tenant_isolation ON sample.dead_letter USING (((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid) OR pg_has_role(CURRENT_USER, 'consumer_reader'::name, 'member'::text))) WITH CHECK (((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid) OR pg_has_role(CURRENT_USER, 'consumer_reader'::name, 'member'::text)));


--
-- Name: idempotency_key tenant_isolation; Type: POLICY; Schema: sample; Owner: -
--

CREATE POLICY tenant_isolation ON sample.idempotency_key USING ((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid)) WITH CHECK ((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid));


--
-- Name: inbox tenant_isolation; Type: POLICY; Schema: sample; Owner: -
--

CREATE POLICY tenant_isolation ON sample.inbox USING (((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid) OR pg_has_role(CURRENT_USER, 'consumer_reader'::name, 'member'::text))) WITH CHECK (((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid) OR pg_has_role(CURRENT_USER, 'consumer_reader'::name, 'member'::text)));


--
-- Name: item tenant_isolation; Type: POLICY; Schema: sample; Owner: -
--

CREATE POLICY tenant_isolation ON sample.item USING ((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid)) WITH CHECK ((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid));


--
-- Name: offset tenant_isolation; Type: POLICY; Schema: sample; Owner: -
--

CREATE POLICY tenant_isolation ON sample."offset" USING (((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid) OR pg_has_role(CURRENT_USER, 'consumer_reader'::name, 'member'::text))) WITH CHECK (((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid) OR pg_has_role(CURRENT_USER, 'consumer_reader'::name, 'member'::text)));


--
-- Name: outbox tenant_isolation; Type: POLICY; Schema: sample; Owner: -
--

CREATE POLICY tenant_isolation ON sample.outbox USING (((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid) OR pg_has_role(CURRENT_USER, 'relay_reader'::name, 'member'::text))) WITH CHECK (((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid) OR pg_has_role(CURRENT_USER, 'relay_reader'::name, 'member'::text)));


--
-- Name: parked_event tenant_isolation; Type: POLICY; Schema: sample; Owner: -
--

CREATE POLICY tenant_isolation ON sample.parked_event USING (((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid) OR pg_has_role(CURRENT_USER, 'consumer_reader'::name, 'member'::text))) WITH CHECK (((tenant_id = (NULLIF(current_setting('app.tenant_id'::text, true), ''::text))::uuid) OR pg_has_role(CURRENT_USER, 'consumer_reader'::name, 'member'::text)));


--
-- Name: audit_no_drop; Type: EVENT TRIGGER; Schema: -; Owner: -
--

CREATE EVENT TRIGGER audit_no_drop ON sql_drop
   EXECUTE FUNCTION audit.forbid_audit_drop();


--
-- PostgreSQL database dump complete
--


