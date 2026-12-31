use laravel::db::Transaction;

/// `group_4` dan `group_5` tetap diizinkan karena klaim lama masih menyimpannya.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "ALTER TABLE claim_proofs DROP CONSTRAINT claim_proofs_kind_check",
        "ALTER TABLE claim_proofs ADD CONSTRAINT claim_proofs_kind_check CHECK (kind IN
            ('community','ig_follow','group_1','group_2','group_3','group_4','group_5','ig_story'))",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
