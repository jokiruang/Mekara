use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "ALTER TABLE users DROP CONSTRAINT users_referral_source_check",
        "ALTER TABLE users ADD CONSTRAINT users_referral_source_check CHECK (referral_source IN
            ('instagram','tiktok','whatsapp','threads','twitter','sekolah','teman','lainnya'))",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
