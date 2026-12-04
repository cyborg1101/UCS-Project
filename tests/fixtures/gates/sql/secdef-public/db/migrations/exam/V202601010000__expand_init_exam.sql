SET LOCAL lock_timeout = '2s';
CREATE FUNCTION exam.f() RETURNS int LANGUAGE sql SECURITY DEFINER SET search_path = pg_catalog, exam AS $$ SELECT 1 $$;
