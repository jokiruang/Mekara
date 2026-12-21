use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE users DROP CONSTRAINT users_role_check")
        .statement()
        .await?;

    tx.query("UPDATE users SET role = 'SuperAdmin' WHERE role = 'superadmin'")
        .statement()
        .await?;

    tx.query(
        "ALTER TABLE users ADD CONSTRAINT users_role_check \
         CHECK (role IN ('user', 'admin', 'SuperAdmin'))",
    )
    .statement()
    .await?;

    Ok(())
}
