use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "ALTER TABLE users
            ADD COLUMN phone VARCHAR(20) NULL,
            ADD COLUMN school VARCHAR(150) NULL,
            ADD COLUMN domicile VARCHAR(150) NULL,
            ADD COLUMN referral_source VARCHAR(20) NULL
                CHECK (referral_source IN ('instagram','tiktok','whatsapp','sekolah','teman','lainnya')),
            ADD COLUMN referral_note VARCHAR(150) NULL,
            ADD COLUMN onboarded_at TIMESTAMPTZ NULL",
        "CREATE INDEX users_created_at_index ON users (created_at)",
        "ALTER TABLE admin_invitations ADD COLUMN phone VARCHAR(20) NULL",
        "DO $$ DECLARE name TEXT; BEGIN
            FOR name IN SELECT conname FROM pg_constraint
                WHERE conrelid = 'admin_invitations'::regclass AND contype = 'u' LOOP
                EXECUTE format('ALTER TABLE admin_invitations DROP CONSTRAINT %I', name);
            END LOOP;
        END $$",
        "CREATE UNIQUE INDEX admin_invitations_active_email_unique ON admin_invitations (lower(email))
            WHERE revoked_at IS NULL AND accepted_at IS NULL",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
