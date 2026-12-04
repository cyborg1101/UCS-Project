SET LOCAL lock_timeout = '2s';
CREATE TABLE exam.exam_paper (id uuid);
ALTER TABLE exam.exam_paper ENABLE ROW LEVEL SECURITY;
ALTER TABLE exam.exam_paper FORCE ROW LEVEL SECURITY;
CREATE FUNCTION exam.f() RETURNS int LANGUAGE sql SECURITY DEFINER SET search_path = pg_catalog, exam AS $$ SELECT 1 $$;
REVOKE ALL ON FUNCTION exam.f() FROM PUBLIC;
