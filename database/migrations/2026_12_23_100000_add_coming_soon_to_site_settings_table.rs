use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE site_settings ADD COLUMN coming_soon_on BOOLEAN NOT NULL DEFAULT false")
        .statement()
        .await?;
    Ok(())
}
