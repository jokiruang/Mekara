use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "CREATE TABLE attempts (
            id BIGSERIAL PRIMARY KEY,
            user_id BIGINT NOT NULL REFERENCES users(id),
            content_id BIGINT NOT NULL REFERENCES contents(id),
            version_id BIGINT NOT NULL REFERENCES content_versions(id),
            attempt_no INT NOT NULL CHECK (attempt_no BETWEEN 1 AND 5),
            mode VARCHAR(10) NOT NULL CHECK (mode IN ('latihan','simulasi','subtes')),
            status VARCHAR(10) NOT NULL DEFAULT 'active' CHECK (status IN ('active','finished')),
            device_token VARCHAR(64) NOT NULL,
            transition_seconds INT NOT NULL DEFAULT 0,
            correct_count INT NULL,
            valid_count INT NULL,
            auto_submitted BOOLEAN NOT NULL DEFAULT false,
            needs_regrade BOOLEAN NOT NULL DEFAULT false,
            started_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            finished_at TIMESTAMPTZ NULL,
            UNIQUE (user_id, content_id, attempt_no)
        )",
        "CREATE UNIQUE INDEX attempts_one_active_per_content ON attempts (user_id, content_id) WHERE status = 'active'",
        "CREATE INDEX attempts_regrade_index ON attempts (id) WHERE needs_regrade",
        "ALTER TABLE questions ADD COLUMN excluded_at TIMESTAMPTZ NULL",
        "CREATE INDEX attempts_version_index ON attempts (version_id)",
        "CREATE TABLE attempt_sections (
            attempt_id BIGINT NOT NULL REFERENCES attempts(id) ON DELETE CASCADE,
            section_id BIGINT NOT NULL REFERENCES content_sections(id),
            position INT NOT NULL,
            status VARCHAR(10) NOT NULL DEFAULT 'waiting' CHECK (status IN ('waiting','active','done')),
            starts_at TIMESTAMPTZ NULL,
            deadline_at TIMESTAMPTZ NULL,
            finished_at TIMESTAMPTZ NULL,
            correct_count INT NULL,
            wrong_count INT NULL,
            blank_count INT NULL,
            PRIMARY KEY (attempt_id, section_id)
        )",
        "CREATE UNIQUE INDEX attempt_sections_one_active ON attempt_sections (attempt_id) WHERE status = 'active'",
        "CREATE INDEX attempt_sections_deadline_index ON attempt_sections (deadline_at) WHERE status = 'active'",
        "CREATE TABLE attempt_answers (
            attempt_id BIGINT NOT NULL REFERENCES attempts(id) ON DELETE CASCADE,
            question_id BIGINT NOT NULL REFERENCES questions(id),
            answer JSONB NULL,
            flagged BOOLEAN NOT NULL DEFAULT false,
            is_correct BOOLEAN NULL,
            revision BIGINT NOT NULL DEFAULT 0,
            updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            PRIMARY KEY (attempt_id, question_id)
        )",
        "CREATE INDEX attempt_answers_question_index ON attempt_answers (question_id)",
        "CREATE TABLE favorites (
            user_id BIGINT NOT NULL REFERENCES users(id),
            question_id BIGINT NOT NULL REFERENCES questions(id),
            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            PRIMARY KEY (user_id, question_id)
        )",
        "CREATE TABLE question_reports (
            id BIGSERIAL PRIMARY KEY,
            question_id BIGINT NOT NULL REFERENCES questions(id),
            user_id BIGINT NOT NULL REFERENCES users(id),
            kind VARCHAR(20) NOT NULL
                CHECK (kind IN ('kunci_salah','soal_salah','pembahasan_salah','gambar','lainnya')),
            note VARCHAR(1000) NOT NULL DEFAULT '',
            status VARCHAR(10) NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','in_review','resolved','rejected')),
            resolution_note VARCHAR(1000) NULL,
            handled_by BIGINT NULL REFERENCES users(id),
            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
        )",
        "CREATE UNIQUE INDEX question_reports_one_open ON question_reports (question_id, user_id)
            WHERE status IN ('pending','in_review')",
        "CREATE INDEX question_reports_status_index ON question_reports (status, id)",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
