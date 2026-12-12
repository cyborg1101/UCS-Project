-- =====================================================================
-- db/tests/parity-catalogue.sql — DB-05 (EC-16) catalogue inventory
--
-- Emits one normalised line per catalogue fact, sorted, so that two
-- databases built from different chains can be diffed with plain `diff`.
-- Nothing here judges anything: the classification lives in
-- docs/where_we_are/what_is_built/rising_up/phase-0-remediation/db-05/reports/db-parity-report.md.
--
-- Usage (both sides of the comparison):
--   pg_dump-free inventory, no ownership assumptions:
--   psql -X -q -A -t -F '|' -v ON_ERROR_STOP=1 -d <DB> \
--        -f db/tests/parity-catalogue.sql > <DB>.catalogue
--   diff -u baseline.catalogue parity.catalogue
--
-- Deliberately excluded from the comparison:
--   * role attributes — roles are cluster-global, not per-database, so they
--     are compared against the frozen docs/where_we_are/others/evidence/phase-0/baseline/roles.txt
--     instead (DB-01). Including them here would compare the same cluster
--     with itself and prove nothing.
--   * object bodies — a function body is compared by its signature, its
--     SECURITY DEFINER flag, its pinned `search_path` and its ACL. Body text
--     is reviewed in db-01-role-inventory.md and the migration files.
--   * partition names derived from now() — reported as PARTITION_SPEC below.
-- =====================================================================

\pset format unaligned
\pset tuples_only on
\pset fieldsep '|'
\set ON_ERROR_STOP on

-- 1. Schemas -----------------------------------------------------------------
SELECT 'SCHEMA', n.nspname
  FROM pg_namespace n
 WHERE n.nspname NOT LIKE 'pg\_%'
   AND n.nspname <> 'information_schema'
 ORDER BY 2;

-- 2. Schema ACL --------------------------------------------------------------
SELECT 'SCHEMAACL', n.nspname, coalesce(array_to_string(array(
         SELECT a::text FROM unnest(n.nspacl) a ORDER BY 1), ','), '-')
  FROM pg_namespace n
 WHERE n.nspname NOT LIKE 'pg\_%'
   AND n.nspname <> 'information_schema'
 ORDER BY 2;

-- 3. Relations: tables, partitioned tables, partitions, views -----------------
SELECT 'REL', s.nspname, c.relname,
       CASE c.relkind WHEN 'r' THEN 'table'
                      WHEN 'p' THEN 'partitioned'
                      WHEN 'v' THEN 'view'
                      WHEN 'm' THEN 'matview'
                      WHEN 'S' THEN 'sequence'
                      WHEN 'i' THEN 'index'
                      WHEN 'I' THEN 'partitioned-index'
                      ELSE c.relkind::text END,
       c.relrowsecurity, c.relforcerowsecurity,
       coalesce(pg_get_userbyid(c.relowner), '-')
  FROM pg_class c JOIN pg_namespace s ON s.oid = c.relnamespace
 WHERE s.nspname NOT LIKE 'pg\_%'
   AND s.nspname <> 'information_schema'
   AND c.relkind IN ('r','p','v','m','S')
 ORDER BY 2, 3;

-- 4. Relation ACL ------------------------------------------------------------
SELECT 'RELACL', s.nspname, c.relname,
       coalesce(array_to_string(array(
         SELECT a::text FROM unnest(c.relacl) a ORDER BY 1), ','), '-')
  FROM pg_class c JOIN pg_namespace s ON s.oid = c.relnamespace
 WHERE s.nspname NOT LIKE 'pg\_%'
   AND s.nspname <> 'information_schema'
   AND c.relkind IN ('r','p','v','m','S')
 ORDER BY 2, 3;

-- 5. Partition bounds (names carry now()-derived months; bounds are stable) ---
SELECT 'PARTITION_SPEC', s.nspname, parent.relname, c.relname,
       pg_get_expr(c.relpartbound, c.oid)
  FROM pg_inherits i
  JOIN pg_class c       ON c.oid = i.inhrelid
  JOIN pg_class parent  ON parent.oid = i.inhparent
  JOIN pg_namespace s   ON s.oid = parent.relnamespace
 WHERE s.nspname NOT LIKE 'pg\_%'
 ORDER BY 2, 3, 4;

-- 6. Columns -----------------------------------------------------------------
SELECT 'COLUMN', s.nspname, c.relname, a.attnum, a.attname,
       format_type(a.atttypid, a.atttypmod), a.attnotnull,
       coalesce(pg_get_expr(d.adbin, d.adrelid), '-')
  FROM pg_attribute a
  JOIN pg_class c      ON c.oid = a.attrelid
  JOIN pg_namespace s  ON s.oid = c.relnamespace
  LEFT JOIN pg_attrdef d ON d.adrelid = c.oid AND d.adnum = a.attnum
 WHERE s.nspname NOT LIKE 'pg\_%'
   AND s.nspname <> 'information_schema'
   AND c.relkind IN ('r','p','v','m')
   AND a.attnum > 0 AND NOT a.attisdropped
 ORDER BY 2, 3, 4;

-- 7. Constraints -------------------------------------------------------------
SELECT 'CONSTRAINT', s.nspname, c.relname, k.conname, k.contype, pg_get_constraintdef(k.oid)
  FROM pg_constraint k
  JOIN pg_class c     ON c.oid = k.conrelid
  JOIN pg_namespace s ON s.oid = c.relnamespace
 WHERE s.nspname NOT LIKE 'pg\_%'
   AND s.nspname <> 'information_schema'
 ORDER BY 2, 3, 5, 4;

-- 8. Indexes -----------------------------------------------------------------
SELECT 'INDEX', s.nspname, i.relname, pg_get_indexdef(x.indexrelid)
  FROM pg_index x
  JOIN pg_class i     ON i.oid = x.indexrelid
  JOIN pg_class c     ON c.oid = x.indrelid
  JOIN pg_namespace s ON s.oid = c.relnamespace
 WHERE s.nspname NOT LIKE 'pg\_%'
   AND s.nspname <> 'information_schema'
 ORDER BY 2, 3;

-- 9. Policies ----------------------------------------------------------------
SELECT 'POLICY', s.nspname, c.relname, p.polname,
       CASE p.polcmd WHEN '*' THEN 'ALL' WHEN 'r' THEN 'SELECT'
                     WHEN 'a' THEN 'INSERT' WHEN 'w' THEN 'UPDATE'
                     WHEN 'd' THEN 'DELETE' ELSE p.polcmd::text END,
       coalesce(array_to_string(array(
         SELECT CASE WHEN r = 0 THEN 'PUBLIC' ELSE pg_get_userbyid(r) END
           FROM unnest(p.polroles) r ORDER BY 1), ','), '-'),
       coalesce(pg_get_expr(p.polqual, p.polrelid), '-'),
       coalesce(pg_get_expr(p.polwithcheck, p.polrelid), '-')
  FROM pg_policy p
  JOIN pg_class c     ON c.oid = p.polrelid
  JOIN pg_namespace s ON s.oid = c.relnamespace
 WHERE s.nspname NOT LIKE 'pg\_%'
 ORDER BY 2, 3, 4;

-- 10. Functions: signature, definer flag, pinned search_path, owner ----------
SELECT 'FUNCTION', s.nspname, p.proname, pg_get_function_identity_arguments(p.oid),
       p.prosecdef, p.proretset,
       coalesce(array_to_string(array(
         SELECT cfg FROM unnest(coalesce(p.proconfig, ARRAY[]::text[])) cfg ORDER BY 1), ','), '-'),
       coalesce(pg_get_userbyid(p.proowner), '-')
  FROM pg_proc p JOIN pg_namespace s ON s.oid = p.pronamespace
 WHERE s.nspname NOT LIKE 'pg\_%'
   AND s.nspname <> 'information_schema'
 ORDER BY 2, 3, 4;

-- 11. Function ACL -----------------------------------------------------------
SELECT 'FUNCACL', s.nspname, p.proname, pg_get_function_identity_arguments(p.oid),
       coalesce(array_to_string(array(
         SELECT a::text FROM unnest(p.proacl) a ORDER BY 1), ','), '-')
  FROM pg_proc p JOIN pg_namespace s ON s.oid = p.pronamespace
 WHERE s.nspname NOT LIKE 'pg\_%'
   AND s.nspname <> 'information_schema'
 ORDER BY 2, 3, 4;

-- 12. Triggers ---------------------------------------------------------------
SELECT 'TRIGGER', s.nspname, c.relname, t.tgname,
       t.tgtype, t.tgenabled, t.tgisinternal, t.tgparentid,
       pn.nspname || '.' || p.proname
  FROM pg_trigger t
  JOIN pg_class c      ON c.oid = t.tgrelid
  JOIN pg_namespace s  ON s.oid = c.relnamespace
  JOIN pg_proc p       ON p.oid = t.tgfoid
  JOIN pg_namespace pn ON pn.oid = p.pronamespace
 WHERE s.nspname NOT LIKE 'pg\_%'
   AND NOT t.tgisinternal
 ORDER BY 2, 3, 4;

-- 13. Event triggers ---------------------------------------------------------
SELECT 'EVENTTRIGGER', e.evtname, e.evtevent, e.evtenabled,
       pn.nspname || '.' || p.proname
  FROM pg_event_trigger e
  JOIN pg_proc p       ON p.oid = e.evtfoid
  JOIN pg_namespace pn ON pn.oid = p.pronamespace
 ORDER BY 2;

-- 14. Extensions -------------------------------------------------------------
SELECT 'EXTENSION', e.extname, n.nspname, e.extversion
  FROM pg_extension e JOIN pg_namespace n ON n.oid = e.extnamespace
 ORDER BY 2;

-- 15. Database ACL -----------------------------------------------------------
SELECT 'DBACL', d.datname,
       coalesce(array_to_string(array(
         SELECT a::text FROM unnest(d.datacl) a ORDER BY 1), ','), '-')
  FROM pg_database d
 WHERE d.datname = current_database();

-- 16. Functions executable by PUBLIC (§12.2 / ISSUE-001) ---------------------
SELECT 'PUBLIC_EXEC', count(*)
  FROM pg_proc p JOIN pg_namespace s ON s.oid = p.pronamespace
 WHERE s.nspname NOT LIKE 'pg\_%'
   AND s.nspname <> 'information_schema'
   AND has_function_privilege('public', p.oid, 'EXECUTE');
