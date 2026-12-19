use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("admin_invitations", |table| {
            table.id();
            table.string("email").unique();
            table.foreign_id("invited_by").nullable().references("users").null_on_delete();
            table.timestamp("accepted_at").nullable();
            table.timestamp("revoked_at").nullable();
            table.timestamps();
        })
        .await 
}
