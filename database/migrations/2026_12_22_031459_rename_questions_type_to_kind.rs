use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<(), laravel::Error> {
    tx.query("ALTER TABLE questions RENAME COLUMN type TO kind").statement().await?;

    Ok(())
}
