use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<(), laravel::Error> {
    tx.query(
        "CREATE TABLE activity_logs (
            id BIGSERIAL PRIMARY KEY,
            actor_id BIGINT NULL,
            actor_email VARCHAR(255) NULL,
            actor_role VARCHAR(20) NULL,
            action VARCHAR(100) NOT NULL,
            subject_type VARCHAR(50) NULL,
            subject_id VARCHAR(64) NULL,
            reason TEXT NULL,
            ip VARCHAR(45) NULL,
            user_agent TEXT NULL,
            metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
            created_at TIMESTAMPTZ NOT NULL DEFAULT now()
        )",
    )
    .statement()
    .await?;

    tx.query("CREATE INDEX activity_logs_created_at_index ON activity_logs (created_at)")
        .statement()
        .await?;
    tx.query("CREATE INDEX activity_logs_actor_id_index ON activity_logs (actor_id)")
        .statement()
        .await?;
    tx.query("CREATE INDEX activity_logs_action_index ON activity_logs (action)")
        .statement()
        .await?;

    tx.query(
        "CREATE FUNCTION activity_logs_append_only() RETURNS trigger AS $$
         BEGIN
             RAISE EXCEPTION 'activity_logs bersifat append only';
         END;
         $$ LANGUAGE plpgsql",
    )
    .statement()
    .await?;

    tx.query(
        "CREATE TRIGGER activity_logs_no_update_delete
         BEFORE UPDATE OR DELETE ON activity_logs
         FOR EACH ROW EXECUTE FUNCTION activity_logs_append_only()",
    )
    .statement()
    .await?;

    tx.query(
        "CREATE TRIGGER activity_logs_no_truncate
         BEFORE TRUNCATE ON activity_logs
         FOR EACH STATEMENT EXECUTE FUNCTION activity_logs_append_only()",
    )
    .statement()
    .await?;

    Ok(())
}
