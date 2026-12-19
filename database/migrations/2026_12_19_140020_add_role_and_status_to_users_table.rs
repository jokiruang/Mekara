use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("role").length(20).default("user");
            table.string("status").length(20).default("active");
            table.timestamp("last_login_at").nullable();
            table.index("role");
        })
        .await?;

    tx.query(
        "ALTER TABLE users ADD CONSTRAINT users_role_check \
         CHECK (role IN ('user', 'admin', 'superadmin'))"
    ).statement().await?;

    tx.query(
        "ALTER TABLE users ADD CONSTRAINT users_status_check \
         CHECK (status IN ('active', 'suspended', 'inactive'))",
    )
    .statement()
    .await?;

    Ok(())
}
