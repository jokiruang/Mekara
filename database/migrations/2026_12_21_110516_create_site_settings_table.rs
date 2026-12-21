use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<(), laravel::Error> {
    tx.query(
        "CREATE TABLE site_settings (
            id BIGINT PRIMARY KEY CHECK (id = 1),
            maintenance_on BOOLEAN NOT NULL DEFAULT false,
            maintenance_message TEXT NULL,
            changed_by BIGINT NULL,
            changed_at TIMESTAMPTZ NULL
        )",
    ).statement().await?;

    tx.query(
        "INSERT INTO site_settings (id, maintenance_on) VALUES (1, false)"
    ).statement().await?;

    Ok(())
}
