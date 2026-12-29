-- {schema}.outbox and its Relay-facing functions (PF-T12, plan §5.11.1/§5.11.2;
-- SAD v3.2 §17.2, §12.2, §12.3; legacy K-08 oracle).
--
-- SQL template fragment for a module schema. `{schema}`, `{app_role}` and
-- `{owner_schema}` are replaced by the generator (`cargo xtask new-module`,
-- PF-T19). The Kernel copy already exists as `kernel.outbox` (V202612061040)
-- and is not recreated.
SET LOCAL lock_timeout = '2s';

CREATE TABLE {schema}.outbox (
  id             uuid PRIMARY KEY,
  tenant_id      uuid NOT NULL,
  aggregate_type text,
  aggregate_id   uuid,
  aggregate_seq  bigint,
  event_type     text NOT NULL,
  event_version  int  NOT NULL DEFAULT 1,
  payload        jsonb NOT NULL,
  metadata       jsonb NOT NULL DEFAULT '{}'::jsonb,
  correlation_id text,
  causation_id   uuid,
  occurred_at    timestamptz NOT NULL DEFAULT now(),
  published_at   timestamptz
);

CREATE INDEX outbox_unpublished_idx ON {schema}.outbox (tenant_id, aggregate_id, aggregate_seq)
  WHERE published_at IS NULL;

ALTER TABLE {schema}.outbox ENABLE ROW LEVEL SECURITY;
ALTER TABLE {schema}.outbox FORCE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON {schema}.outbox
  USING (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid))
  WITH CHECK (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid));

CREATE POLICY owner_all ON {schema}.outbox
  TO {owner_schema}
  USING (true)
  WITH CHECK (true);

ALTER TABLE {schema}.outbox OWNER TO {owner_schema};

REVOKE ALL ON {schema}.outbox FROM PUBLIC;
-- Least privilege: a module appends its own outbox rows (INSERT) and reads
-- within its tenant (RLS SELECT); UPDATE/DELETE are withheld so a module can
-- never mark rows published or delete them outside the relay and retention
-- functions (SAD 12.2, 17.2).
GRANT SELECT, INSERT ON {schema}.outbox TO {app_role};

-- Relay read path: app_relay holds no table privilege, only EXECUTE (MSG-T03).
CREATE FUNCTION {schema}.outbox_fetch(p_limit int) RETURNS TABLE (
  id uuid, tenant_id uuid, aggregate_type text, aggregate_id uuid,
  aggregate_seq bigint, event_type text, event_version int,
  payload jsonb, metadata jsonb, correlation_id text, causation_id uuid,
  occurred_at timestamptz
) LANGUAGE sql SECURITY DEFINER SET search_path = {schema}, public, pg_temp AS $$
  SELECT o.id, o.tenant_id, o.aggregate_type, o.aggregate_id,
         o.aggregate_seq, o.event_type, o.event_version,
         o.payload, o.metadata, o.correlation_id, o.causation_id, o.occurred_at
    FROM {schema}.outbox o
   WHERE o.published_at IS NULL
   ORDER BY o.aggregate_id, o.aggregate_seq
   LIMIT p_limit
   FOR UPDATE SKIP LOCKED
$$;
ALTER FUNCTION {schema}.outbox_fetch(int) OWNER TO {owner_schema};
REVOKE ALL ON FUNCTION {schema}.outbox_fetch(int) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION {schema}.outbox_fetch(int) TO app_relay;

CREATE FUNCTION {schema}.outbox_ack(p_ids uuid[]) RETURNS int LANGUAGE sql SECURITY DEFINER SET search_path = {schema}, public, pg_temp AS $$
  WITH ack AS (
    UPDATE {schema}.outbox SET published_at = now()
     WHERE id = ANY(p_ids) AND published_at IS NULL
     RETURNING 1
  )
  SELECT count(*)::int FROM ack
$$;
ALTER FUNCTION {schema}.outbox_ack(uuid[]) OWNER TO {owner_schema};
REVOKE ALL ON FUNCTION {schema}.outbox_ack(uuid[]) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION {schema}.outbox_ack(uuid[]) TO app_relay;

-- Retention: deletes sent rows older than p_now - 7 days; never unsent rows (MSG-T08).
CREATE FUNCTION {schema}.purge_outbox(p_now timestamptz, p_batch int) RETURNS int
  LANGUAGE plpgsql SECURITY DEFINER SET search_path = {schema}, public, pg_temp AS $$
DECLARE
  v_deleted int;
BEGIN
  WITH doomed AS (
    SELECT id FROM {schema}.outbox
     WHERE published_at IS NOT NULL
       AND published_at < p_now - interval '7 days'
     ORDER BY published_at
     LIMIT greatest(p_batch, 0)
     FOR UPDATE SKIP LOCKED
  ), deleted AS (
    DELETE FROM {schema}.outbox o
     USING doomed d
     WHERE o.id = d.id
    RETURNING 1
  )
  SELECT count(*)::int INTO v_deleted FROM deleted;
  RETURN v_deleted;
END $$;
ALTER FUNCTION {schema}.purge_outbox(timestamptz, int) OWNER TO {owner_schema};
REVOKE ALL ON FUNCTION {schema}.purge_outbox(timestamptz, int) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION {schema}.purge_outbox(timestamptz, int) TO app_relay;
