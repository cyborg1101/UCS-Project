-- =====================================================================
-- 0002_kernel_roles  (cluster level, idempotent, runs as superuser)
-- K-12: the scheduler process needs its own application role.
--
-- SAD v2.1 §10.4 documents `app_kernel` with pool_size 4 and a demand of
-- 3 (api) + 2 (jobs) + 2 (scheduler) = 7, ratio 1.75. Phase 0 never created
-- it because the timer queue did not exist yet. `owner_kernel` is the NOLOGIN
-- object owner for the kernel timer tables, mirroring `owner_sample`.
-- =====================================================================
DO $$
DECLARE
  r record;
BEGIN
  FOR r IN
    SELECT * FROM (VALUES
      -- name,          canlogin, connlimit
      ('app_kernel',    true,      4),
      ('owner_kernel',  false,    -1)
    ) AS t(name, canlogin, connlimit)
  LOOP
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = r.name) THEN
      EXECUTE format(
        'CREATE ROLE %I %s CONNECTION LIMIT %s',
        r.name,
        CASE WHEN r.canlogin THEN 'LOGIN' ELSE 'NOLOGIN' END,
        r.connlimit
      );
    END IF;
  END LOOP;
END $$;

-- Same non-negotiable attributes as every other project role.
ALTER ROLE app_kernel   NOSUPERUSER NOBYPASSRLS NOCREATEDB NOCREATEROLE LOGIN  CONNECTION LIMIT 4;
ALTER ROLE owner_kernel NOSUPERUSER NOBYPASSRLS NOCREATEDB NOCREATEROLE NOLOGIN;

-- migrator must be able to create kernel objects owned by the NOLOGIN owner.
GRANT owner_kernel TO migrator;
