use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "CREATE TABLE products (
            id BIGSERIAL PRIMARY KEY,
            code VARCHAR(30) NOT NULL UNIQUE,
            name VARCHAR(150) NOT NULL,
            kind VARCHAR(10) NOT NULL CHECK (kind IN ('single','bundle')),
            series VARCHAR(20) NOT NULL CHECK (series IN ('discovery','practice','simulation','focus','journey')),
            price_idr BIGINT NOT NULL CHECK (price_idr >= 0),
            summary VARCHAR(300) NOT NULL DEFAULT '',
            description TEXT NOT NULL DEFAULT '',
            banner_path VARCHAR(255) NULL,
            status VARCHAR(15) NOT NULL DEFAULT 'draft' CHECK (status IN ('draft','published','unpublished','archived')),
            created_by BIGINT NOT NULL REFERENCES users(id),
            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
        )",
        "CREATE INDEX products_status_index ON products (status)",
        "CREATE TABLE product_items (
            product_id BIGINT NOT NULL REFERENCES products(id) ON DELETE CASCADE,
            content_id BIGINT NOT NULL UNIQUE REFERENCES contents(id),
            position INT NOT NULL,
            PRIMARY KEY (product_id, content_id)
        )",
        "CREATE TABLE entitlements (
            id BIGSERIAL PRIMARY KEY,
            user_id BIGINT NOT NULL REFERENCES users(id),
            content_id BIGINT NOT NULL REFERENCES contents(id),
            source_type VARCHAR(10) NOT NULL CHECK (source_type IN ('purchase','claim','manual')),
            source_id BIGINT NULL,
            product_id BIGINT NULL REFERENCES products(id),
            granted_by BIGINT NULL REFERENCES users(id),
            reason TEXT NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            revoked_at TIMESTAMPTZ NULL,
            revoked_by BIGINT NULL REFERENCES users(id),
            revoke_reason TEXT NULL,
            CHECK (source_type = 'manual' OR source_id IS NOT NULL)
        )",
        "CREATE UNIQUE INDEX entitlements_source_unique ON entitlements (source_type, source_id, content_id)
            WHERE source_id IS NOT NULL",
        "CREATE UNIQUE INDEX entitlements_manual_unique ON entitlements (user_id, content_id)
            WHERE source_type = 'manual' AND revoked_at IS NULL",
        "CREATE INDEX entitlements_active_index ON entitlements (user_id, content_id) WHERE revoked_at IS NULL",
        "CREATE TABLE free_trial_claims (
            id BIGSERIAL PRIMARY KEY,
            code VARCHAR(30) NOT NULL UNIQUE,
            user_id BIGINT NOT NULL REFERENCES users(id),
            product_id BIGINT NOT NULL REFERENCES products(id),
            product_name VARCHAR(150) NOT NULL,
            content_ids JSONB NOT NULL,
            status VARCHAR(15) NOT NULL DEFAULT 'pending_review' CHECK (status IN ('pending_review','approved','rejected')),
            reject_reason TEXT NULL,
            reviewed_by BIGINT NULL REFERENCES users(id),
            reviewed_at TIMESTAMPTZ NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT now()
        )",
        "CREATE UNIQUE INDEX free_trial_claims_one_per_user ON free_trial_claims (user_id)
            WHERE status IN ('pending_review','approved')",
        "CREATE INDEX free_trial_claims_status_index ON free_trial_claims (status, id)",
        "CREATE TABLE claim_proofs (
            id BIGSERIAL PRIMARY KEY,
            claim_id BIGINT NOT NULL REFERENCES free_trial_claims(id) ON DELETE CASCADE,
            kind VARCHAR(10) NOT NULL CHECK (kind IN ('group_1','group_2','group_3','group_4','group_5','ig_story')),
            path VARCHAR(255) NOT NULL,
            mime VARCHAR(100) NOT NULL,
            size BIGINT NOT NULL,
            UNIQUE (claim_id, kind)
        )",
        "CREATE TABLE product_favorites (
            user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            product_id BIGINT NOT NULL REFERENCES products(id) ON DELETE CASCADE,
            PRIMARY KEY (user_id, product_id)
        )",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
