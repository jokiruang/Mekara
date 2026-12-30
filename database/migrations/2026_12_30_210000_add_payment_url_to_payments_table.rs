use laravel::db::Transaction;

/// Alamat halaman bayar DOKU Checkout. Kosong untuk order yang dibayar lewat QRIS di Mekara.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "ALTER TABLE payments ADD COLUMN payment_url TEXT NULL",
        "CREATE OR REPLACE VIEW order_summaries AS
            SELECT o.*, p.qr_url, p.provider_reference, f.fee_idr, r.reserved_refund_idr, r.succeeded_refund_idr,
                CASE
                    WHEN o.status = 'paid' AND r.reserved_refund_idr > r.succeeded_refund_idr THEN 'refund_pending'
                    WHEN o.status = 'paid' AND r.succeeded_refund_idr >= o.amount_idr THEN 'refunded'
                    WHEN o.status = 'paid' AND r.succeeded_refund_idr > 0 THEN 'partial_refund'
                    ELSE o.status
                END AS display_status,
                p.qr_content, p.payment_url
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
