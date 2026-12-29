CREATE TABLE identity.token_revocation (
  tenant_id  uuid NOT NULL,
  jti        text NOT NULL,
  revoked_at timestamptz NOT NULL,
  PRIMARY KEY (tenant_id, jti)
);

ALTER TABLE identity.token_revocation ENABLE ROW LEVEL SECURITY;
ALTER TABLE identity.token_revocation FORCE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON identity.token_revocation
  USING (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid))
  WITH CHECK (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid));

CREATE POLICY owner_all ON identity.token_revocation
  TO owner_identity
  USING (true)
  WITH CHECK (true);

CREATE INDEX token_revocation_revoked_at_idx
  ON identity.token_revocation (revoked_at);

ALTER TABLE identity.token_revocation OWNER TO owner_identity;
REVOKE ALL ON identity.token_revocation FROM PUBLIC;
GRANT SELECT, INSERT, DELETE ON identity.token_revocation TO app_identity;

CREATE TABLE identity.dpop_jti_used (
  tenant_id uuid NOT NULL,
  jti       text NOT NULL,
  used_at   timestamptz NOT NULL,
  PRIMARY KEY (tenant_id, jti)
);

ALTER TABLE identity.dpop_jti_used ENABLE ROW LEVEL SECURITY;
ALTER TABLE identity.dpop_jti_used FORCE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON identity.dpop_jti_used
  USING (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid))
  WITH CHECK (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid));

CREATE POLICY owner_all ON identity.dpop_jti_used
  TO owner_identity
  USING (true)
  WITH CHECK (true);

CREATE INDEX dpop_jti_used_used_at_idx
  ON identity.dpop_jti_used (used_at);

ALTER TABLE identity.dpop_jti_used OWNER TO owner_identity;
REVOKE ALL ON identity.dpop_jti_used FROM PUBLIC;
GRANT SELECT, INSERT, DELETE ON identity.dpop_jti_used TO app_identity;

CREATE TABLE identity.signing_key_ref (
  kid         text PRIMARY KEY,
  wrapped_key text NOT NULL,
  created_at  timestamptz NOT NULL DEFAULT now(),
  active      boolean NOT NULL DEFAULT true
);

ALTER TABLE identity.signing_key_ref OWNER TO owner_identity;
REVOKE ALL ON identity.signing_key_ref FROM PUBLIC;
GRANT SELECT ON identity.signing_key_ref TO app_identity;

CREATE FUNCTION identity.purge_security_tables(p_now timestamptz)
RETURNS text
LANGUAGE sql
SECURITY DEFINER
SET search_path = identity, public, pg_temp
AS $$
  WITH r AS (
    DELETE FROM identity.token_revocation
     WHERE revoked_at <= p_now - interval '24 hours'
    RETURNING 1
  ), j AS (
    DELETE FROM identity.dpop_jti_used
     WHERE used_at <= p_now - interval '10 minutes'
    RETURNING 1
  )
  SELECT json_build_object(
    'revocations_deleted', (SELECT count(*) FROM r),
    'jtis_deleted', (SELECT count(*) FROM j)
  )::text
$$;

ALTER FUNCTION identity.purge_security_tables(timestamptz) OWNER TO owner_identity;
REVOKE ALL ON FUNCTION identity.purge_security_tables(timestamptz) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION identity.purge_security_tables(timestamptz) TO app_identity;

