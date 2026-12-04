SET LOCAL lock_timeout = '2s';
CREATE TABLE exam.exam_paper (id uuid);
ALTER TABLE exam.exam_paper ENABLE ROW LEVEL SECURITY;
