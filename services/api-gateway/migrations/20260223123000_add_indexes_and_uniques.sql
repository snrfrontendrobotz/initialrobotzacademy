ALTER TABLE academy_courses
  ADD CONSTRAINT academy_courses_price_non_negative CHECK (price_usdc >= 0);

ALTER TABLE academy_enrollments
  ADD CONSTRAINT academy_enrollments_progress_percent CHECK (progress >= 0 AND progress <= 100);

ALTER TABLE academy_sections
  ADD CONSTRAINT academy_sections_index_non_negative CHECK ("index" >= 0);

ALTER TABLE academy_lessons
  ADD CONSTRAINT academy_lessons_index_non_negative CHECK ("index" >= 0);

CREATE UNIQUE INDEX identity_users_email_key ON identity_users(email);
CREATE UNIQUE INDEX identity_users_wallet_key ON identity_users(wallet);
CREATE UNIQUE INDEX academy_courses_slug_key ON academy_courses(slug);
CREATE UNIQUE INDEX academy_transactions_signature_key ON academy_transactions(signature);
CREATE UNIQUE INDEX academy_enrollments_user_course_key ON academy_enrollments(user_id, course_id);
CREATE UNIQUE INDEX academy_sections_course_index_key ON academy_sections(course_id, "index");
CREATE UNIQUE INDEX academy_lessons_section_index_key ON academy_lessons(section_id, "index");
CREATE UNIQUE INDEX academy_certificates_user_course_key ON academy_certificates(user_id, course_id);

CREATE INDEX academy_enrollments_user_idx ON academy_enrollments(user_id);
CREATE INDEX academy_enrollments_course_idx ON academy_enrollments(course_id);
CREATE INDEX academy_sections_course_idx ON academy_sections(course_id);
CREATE INDEX academy_lessons_section_idx ON academy_lessons(section_id);
CREATE INDEX academy_transactions_user_created_idx ON academy_transactions(user_id, created_at);
CREATE INDEX academy_transactions_course_idx ON academy_transactions(course_id);
CREATE INDEX academy_certificates_user_idx ON academy_certificates(user_id);
CREATE INDEX academy_certificates_course_idx ON academy_certificates(course_id);
CREATE INDEX media_uploads_owner_idx ON media_uploads(owner_user_id);
CREATE INDEX media_uploads_status_idx ON media_uploads(status);
CREATE INDEX media_video_sessions_owner_idx ON media_video_sessions(owner_user_id);
