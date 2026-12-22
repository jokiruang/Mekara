use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<(), laravel::Error> {
    for sql in [
        "CREATE TABLE contents (
        id BIGSERIAL PRIMARY KEY,
        title VARCHAR(200) NOT NULL,
        kind VARCHAR(10) NOT NULL CHECK (kind IN ('tryout','subtest')),
        mode VARCHAR(10) NULL CHECK (mode IN ('latihan','simulasi')),
        status VARCHAR(10) NOT NULL DEFAULT 'draft' CHECK (status IN ('draft','ready','archived')),
        is_trial_only BOOLEAN NOT NULL DEFAULT false,
        current_version_id BIGINT NULL,
        created_by BIGINT NULL,
        created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
        updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
    )",
    "CREATE TABLE content_versions (
        id BIGSERIAL PRIMARY KEY,
        content_id BIGINT NOT NULL REFERENCES contents(id) ON DELETE CASCADE,
        version_no INT NOT NULL,
        frozen_at TIMESTAMPTZ NULL,
        created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
        UNIQUE (content_id, version_no)
    )",
    "CREATE TABLE content_sections (
        id BIGSERIAL PRIMARY KEY,
        version_id BIGINT NOT NULL REFERENCES content_versions(id) ON DELETE CASCADE,
        subtest_type VARCHAR(5) NOT NULL CHECK (subtest_type IN ('pu','ppu','pbm','pk','lbi','lbe','pm')),
        position INT NOT NULL,
        duration_minutes INT NOT NULL CHECK (duration_minutes >= 0)
    )",
    "CREATE TABLE questions (
        id BIGSERIAL PRIMARY KEY,
        section_id BIGINT NOT NULL REFERENCES content_sections(id) ON DELETE CASCADE,
        position INT NOT NULL,
        type VARCHAR(15) NOT NULL CHECK (type IN ('pg','majemuk','benar_salah','isian_angka')),
        body TEXT NOT NULL,
        explanation TEXT NOT NULL DEFAULT '',
        quick_trick TEXT NULL,
        image_path VARCHAR(255) NULL,
        numeric_answer DOUBLE PRECISION NULL,
        numeric_tolerance DOUBLE PRECISION NOT NULL DEFAULT 0 CHECK (numeric_tolerance >= 0)
    )",
    "CREATE TABLE question_options (
        id BIGSERIAL PRIMARY KEY,
        question_id BIGINT NOT NULL REFERENCES questions(id) ON DELETE CASCADE,
        label VARCHAR(2) NOT NULL,
        body TEXT NOT NULL,
        is_correct BOOLEAN NOT NULL DEFAULT false
    )",
    "CREATE TABLE question_statements (
        id BIGSERIAL PRIMARY KEY,
        question_id BIGINT NOT NULL REFERENCES questions(id) ON DELETE CASCADE,
        position INT NOT NULL,
        body TEXT NOT NULL,
        correct_value BOOLEAN NULL
    )",
    "CREATE INDEX content_sections_version_id_index ON content_sections (version_id)",
    "CREATE INDEX questions_section_id_index ON questions (section_id)",
    "CREATE INDEX question_options_question_id_index ON question_options (question_id)",
    "CREATE INDEX question_statements_question_id_index ON question_statements (question_id)",
    ] {
        tx.query(sql).statement().await?;
    }
    
    
    Ok(())    
    
}
