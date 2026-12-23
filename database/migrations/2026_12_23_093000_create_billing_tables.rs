use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "CREATE TABLE orders (
            id BIGSERIAL PRIMARY KEY,
            invoice VARCHAR(40) NOT NULL UNIQUE,
            user_id BIGINT NOT NULL REFERENCES users(id),
            product_id BIGINT NOT NULL REFERENCES products(id),
            product_name VARCHAR(150) NOT NULL,
            product_kind VARCHAR(10) NOT NULL,
            amount_idr BIGINT NOT NULL CHECK (amount_idr > 0),
            content_ids JSONB NOT NULL,
            idempotency_key VARCHAR(64) NOT NULL,
            status VARCHAR(15) NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','paid','expired','failed')),
            access_status VARCHAR(15) NOT NULL DEFAULT 'none' CHECK (access_status IN ('none','processing','granted','revoked')),
            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            expires_at TIMESTAMPTZ NOT NULL,
            paid_at TIMESTAMPTZ NULL,
            UNIQUE (user_id, idempotency_key)
        )",
        "CREATE UNIQUE INDEX orders_one_pending_per_product ON orders (user_id, product_id) WHERE status = 'pending'",
        "CREATE INDEX orders_status_index ON orders (status, created_at)",
        "CREATE INDEX orders_processing_index ON orders (id) WHERE access_status = 'processing'",
        "CREATE TABLE payments (
            id BIGSERIAL PRIMARY KEY,
            order_id BIGINT NOT NULL UNIQUE REFERENCES orders(id),
            provider VARCHAR(20) NOT NULL DEFAULT 'midtrans',
            provider_reference VARCHAR(100) NULL UNIQUE,
            qr_url TEXT NULL,
            provider_status VARCHAR(30) NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
        )",
        "CREATE TABLE payment_notifications (
            id BIGSERIAL PRIMARY KEY,
            order_id BIGINT NOT NULL REFERENCES orders(id),
            provider_status VARCHAR(30) NOT NULL,
            outcome VARCHAR(30) NOT NULL,
            payload JSONB NOT NULL,
            received_at TIMESTAMPTZ NOT NULL DEFAULT now()
        )",
        "CREATE INDEX payment_notifications_order_index ON payment_notifications (order_id)",
        "CREATE TABLE refunds (
            id BIGSERIAL PRIMARY KEY,
            order_id BIGINT NOT NULL REFERENCES orders(id),
            idempotency_key VARCHAR(64) NOT NULL UNIQUE,
            amount_idr BIGINT NOT NULL CHECK (amount_idr > 0),
            method VARCHAR(10) NOT NULL CHECK (method IN ('provider','manual')),
            reason TEXT NOT NULL,
            reference VARCHAR(100) NULL,
            status VARCHAR(10) NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','succeeded','failed')),
            requested_by BIGINT NOT NULL REFERENCES users(id),
            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            completed_at TIMESTAMPTZ NULL
        )",
        "CREATE UNIQUE INDEX refunds_one_pending_per_order ON refunds (order_id) WHERE status = 'pending'",
        "CREATE INDEX refunds_order_index ON refunds (order_id)",
        "CREATE TABLE payment_fees (
            order_id BIGINT PRIMARY KEY REFERENCES orders(id),
            fee_idr BIGINT NOT NULL CHECK (fee_idr >= 0),
            settled_at TIMESTAMPTZ NULL,
            imported_by BIGINT NOT NULL REFERENCES users(id),
            created_at TIMESTAMPTZ NOT NULL DEFAULT now()
        )",
        "CREATE VIEW order_summaries AS
            SELECT o.*, p.qr_url, p.provider_reference, f.fee_idr, r.reserved_refund_idr, r.succeeded_refund_idr,
                CASE
                    WHEN o.status = 'paid' AND r.reserved_refund_idr > r.succeeded_refund_idr THEN 'refund_pending'
                    WHEN o.status = 'paid' AND r.succeeded_refund_idr >= o.amount_idr THEN 'refunded'
                    WHEN o.status = 'paid' AND r.succeeded_refund_idr > 0 THEN 'partial_refund'
                    ELSE o.status
                END AS display_status
            FROM orders o
            JOIN payments p ON p.order_id = o.id
            LEFT JOIN payment_fees f ON f.order_id = o.id
            CROSS JOIN LATERAL (
                SELECT COALESCE(sum(amount_idr) FILTER (WHERE status <> 'failed'), 0)::bigint AS reserved_refund_idr,
                    COALESCE(sum(amount_idr) FILTER (WHERE status = 'succeeded'), 0)::bigint AS succeeded_refund_idr
                FROM refunds WHERE order_id = o.id
            ) r",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
