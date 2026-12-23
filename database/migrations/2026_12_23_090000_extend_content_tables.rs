use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "CREATE TABLE code_counters (prefix VARCHAR(20) PRIMARY KEY, last_number INT NOT NULL)",
        "ALTER TABLE contents
            ADD COLUMN code VARCHAR(30) NULL UNIQUE,
            ADD COLUMN internal_note TEXT NOT NULL DEFAULT '',
            ADD COLUMN draft_version_id BIGINT NULL",
        "UPDATE contents SET code = 'OLD-' || id",
        "ALTER TABLE contents ALTER COLUMN code SET NOT NULL",
        "UPDATE contents SET draft_version_id = current_version_id, current_version_id = NULL WHERE status = 'draft'",
        "UPDATE content_versions SET frozen_at = now()
            WHERE id IN (SELECT current_version_id FROM contents WHERE current_version_id IS NOT NULL)",
        "ALTER TABLE contents
            ADD CONSTRAINT contents_current_version_fk FOREIGN KEY (current_version_id) REFERENCES content_versions(id),
            ADD CONSTRAINT contents_draft_version_fk FOREIGN KEY (draft_version_id) REFERENCES content_versions(id)",
        "ALTER TABLE content_versions
            ADD COLUMN transition_seconds INT NOT NULL DEFAULT 10 CHECK (transition_seconds BETWEEN 0 AND 300)",
        "ALTER TABLE content_sections
            ADD COLUMN question_target INT NOT NULL DEFAULT 1 CHECK (question_target > 0),
            ADD CONSTRAINT content_sections_position_unique UNIQUE (version_id, position) DEFERRABLE INITIALLY DEFERRED,
            ADD CONSTRAINT content_sections_subtest_unique UNIQUE (version_id, subtest_type)",
        "ALTER TABLE questions
            ADD COLUMN stimulus TEXT NOT NULL DEFAULT '',
            ADD COLUMN topic VARCHAR(100) NOT NULL DEFAULT '',
            ADD COLUMN difficulty VARCHAR(10) NOT NULL DEFAULT 'sedang' CHECK (difficulty IN ('mudah','sedang','sulit')),
            ADD CONSTRAINT questions_position_unique UNIQUE (section_id, position) DEFERRABLE INITIALLY DEFERRED",
        "CREATE TABLE media (
            id BIGSERIAL PRIMARY KEY,
            path VARCHAR(255) NOT NULL UNIQUE,
            mime VARCHAR(100) NOT NULL,
            size BIGINT NOT NULL,
            uploaded_by BIGINT NOT NULL REFERENCES users(id),
            created_at TIMESTAMPTZ NOT NULL DEFAULT now()
        )",
        "CREATE TABLE import_batches (
            id BIGSERIAL PRIMARY KEY,
            content_id BIGINT NOT NULL REFERENCES contents(id) ON DELETE CASCADE,
            file_name VARCHAR(255) NOT NULL,
            valid_count INT NOT NULL,
            invalid_count INT NOT NULL,
            payload JSONB NOT NULL,
            created_by BIGINT NOT NULL REFERENCES users(id),
            confirmed_at TIMESTAMPTZ NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT now()
        )",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
