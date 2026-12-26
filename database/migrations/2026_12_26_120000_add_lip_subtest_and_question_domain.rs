use laravel::db::Transaction;

/// `lbi` tetap diterima untuk konten dan nilai lama. Baris lama tidak diubah, karena soalnya harus ditinjau dulu.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "ALTER TABLE content_sections
            DROP CONSTRAINT content_sections_subtest_type_check,
            ADD CONSTRAINT content_sections_subtest_type_check
                CHECK (subtest_type IN ('pu','ppu','pbm','pk','lbi','lip','lbe','pm')),
            ADD COLUMN saintek_target INT NULL,
            ADD CONSTRAINT content_sections_saintek_target_check CHECK (saintek_target IS NULL
                OR (subtest_type = 'lip' AND saintek_target BETWEEN 0 AND question_target))",
        "ALTER TABLE questions
            ADD COLUMN domain VARCHAR(10) NULL CHECK (domain IN ('saintek','soshum'))",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
