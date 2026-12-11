ALTER TABLE academy_certificates
  ADD CONSTRAINT academy_certificates_course_id_fkey
  FOREIGN KEY (course_id) REFERENCES academy_courses(id) ON DELETE CASCADE;

ALTER TABLE academy_transactions
  ADD CONSTRAINT academy_transactions_course_id_fkey
  FOREIGN KEY (course_id) REFERENCES academy_courses(id) ON DELETE CASCADE;
