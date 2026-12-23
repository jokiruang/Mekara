use laravel::db;
use serde_json::Value;

use super::order_updates::announce;
use crate::backend::billing::application::{
    Charge, NewOrder, NewRefund, Order, OrderFilter, OrderListItem, OrderRepository, OrderView, ProviderEvent, Refund,
};
use crate::shared::db::{decode, decode_page, like, next_code};
use crate::shared::{AppError, Page};

pub struct PgOrderRepository;

async fn load(id: u64) -> Result<Order, AppError> {
    let row = db::query!(
        "SELECT json_build_object('id', id, 'invoice', invoice, 'user_id', user_id, 'product_id', product_id,
            'product_name', product_name, 'amount_idr', amount_idr, 'content_ids', content_ids, 'status', status,
            'access_status', access_status, 'is_overdue', expires_at <= now(), 'has_charge', qr_url IS NOT NULL,
            'reserved_refund_idr', reserved_refund_idr, 'succeeded_refund_idr', succeeded_refund_idr)
         FROM order_summaries WHERE id = {id}"
    )
    .scalar::<Value>()
    .await?
    .ok_or(AppError::NotFound)?;
    decode(Some(row))
}

async fn load_optional(id: Option<u64>) -> Result<Option<Order>, AppError> {
    match id {
        Some(id) => Ok(Some(load(id).await?)),
        None => Ok(None),
    }
}

async fn load_refund(id: Option<u64>) -> Result<Option<Refund>, AppError> {
    let Some(id) = id else { return Ok(None) };
    let row = db::query!("SELECT to_json(r) FROM refunds r WHERE id = {id}")
        .scalar::<Value>()
        .await?;
    decode(row)
}

impl OrderRepository for PgOrderRepository {
    async fn list(&self, filter: &OrderFilter) -> Result<Page<OrderListItem>, AppError> {
        let (q, pattern) = (filter.q.trim(), like(&filter.q));
        let (product, status) = (&filter.product, &filter.status);
        let (from, to) = (&filter.from, &filter.to);
        let (offset, limit) = (Page::<()>::offset(filter.page), filter.limit);
        let rows = db::query!(
            "WITH matched AS (
                SELECT o.id, o.invoice, u.name AS user_name, u.email AS user_email, o.product_name, o.amount_idr,
                    o.succeeded_refund_idr AS refunded_idr, o.fee_idr, o.display_status AS status, o.access_status,
                    o.provider_reference, o.created_at, o.paid_at
                FROM order_summaries o JOIN users u ON u.id = o.user_id
                WHERE ({q}::text = '' OR o.invoice ILIKE {pattern} OR u.name ILIKE {pattern}
                        OR u.email ILIKE {pattern} OR o.product_name ILIKE {pattern})
                    AND ({product}::text = '' OR o.product_id::text = {product})
                    AND ({status}::text = '' OR o.display_status = {status})
                    AND ({from}::text = '' OR o.created_at >= (NULLIF({from}, '')::date)::timestamp AT TIME ZONE 'Asia/Jakarta')
                    AND ({to}::text = '' OR o.created_at < (NULLIF({to}, '')::date + 1)::timestamp AT TIME ZONE 'Asia/Jakarta')
            )
            SELECT json_build_object('total', (SELECT count(*) FROM matched),
                'items', COALESCE((SELECT json_agg(t) FROM (
                    SELECT * FROM matched ORDER BY id DESC LIMIT {limit} OFFSET {offset}) t), '[]'))"
        )
        .scalar::<Value>()
        .await?;
        decode_page(rows, filter.page)
    }

    async fn view(&self, id: u64, user_id: u64) -> Result<OrderView, AppError> {
        let row = db::query!(
            "SELECT json_build_object('id', id, 'invoice', invoice, 'product_id', product_id,
                'product_name', product_name, 'amount_idr', amount_idr, 'refunded_idr', succeeded_refund_idr,
                'status', display_status, 'access_status', access_status, 'qr_url', qr_url,
                'created_at', created_at, 'expires_at', expires_at, 'paid_at', paid_at)
             FROM order_summaries WHERE id = {id} AND user_id = {user_id}"
        )
        .scalar::<Value>()
        .await?
        .ok_or(AppError::NotFound)?;
        decode(Some(row))
    }

    async fn history(&self, user_id: u64) -> Result<Vec<OrderView>, AppError> {
        let rows = db::query!(
            "SELECT COALESCE(json_agg(t), '[]') FROM (
                SELECT id, invoice, product_id, product_name, amount_idr, succeeded_refund_idr AS refunded_idr,
                    display_status AS status, access_status, qr_url, created_at, expires_at, paid_at
                FROM order_summaries WHERE user_id = {user_id} ORDER BY id DESC LIMIT 200) t"
        )
        .scalar::<Value>()
        .await?;
        decode(rows)
    }

    async fn lock_buyer(&self, user_id: u64) -> Result<(), AppError> {
        db::query!("SELECT id FROM users WHERE id = {user_id} FOR NO KEY UPDATE")
            .scalar::<u64>()
            .await?
            .ok_or(AppError::NotFound)?;
        Ok(())
    }

    async fn by_key(&self, user_id: u64, key: &str) -> Result<Option<Order>, AppError> {
        let id = db::query!("SELECT id FROM orders WHERE user_id = {user_id} AND idempotency_key = {key}")
            .scalar::<u64>()
            .await?;
        load_optional(id).await
    }

    async fn pending(&self, user_id: u64, product_id: u64) -> Result<Option<Order>, AppError> {
        let id = db::query!(
            "SELECT id FROM orders WHERE user_id = {user_id} AND product_id = {product_id} AND status = 'pending'"
        )
        .scalar::<u64>()
        .await?;
        load_optional(id).await
    }

    async fn find(&self, id: u64) -> Result<Order, AppError> {
        load(id).await
    }

    async fn lock(&self, id: u64) -> Result<Order, AppError> {
        db::query!("SELECT id FROM orders WHERE id = {id} FOR UPDATE")
            .scalar::<u64>()
            .await?
            .ok_or(AppError::NotFound)?;
        load(id).await
    }

    async fn id_of(&self, invoice: &str) -> Result<Option<u64>, AppError> {
        Ok(db::query!("SELECT id FROM orders WHERE invoice = {invoice}")
            .scalar::<u64>()
            .await?)
    }

    async fn insert(&self, order: &NewOrder<'_>) -> Result<u64, AppError> {
        let today = laravel::now().in_tz("Asia/Jakarta").map_err(AppError::system)?;
        let prefix = format!("INV-{:02}{:02}{:02}", today.year() % 100, today.month(), today.day());
        let invoice = next_code(&prefix).await?;
        let (user_id, product_id) = (order.user_id, order.product_id);
        let (name, kind, amount) = (order.product_name, order.product_kind, order.amount_idr);
        let (contents, key) = (serde_json::json!(order.content_ids), order.idempotency_key);
        let id = db::query!(
            "INSERT INTO orders (invoice, user_id, product_id, product_name, product_kind, amount_idr, content_ids,
                idempotency_key, expires_at)
             VALUES ({invoice}, {user_id}, {product_id}, {name}, {kind}, {amount}, {contents}, {key},
                now() + interval '15 minutes') RETURNING id"
        )
        .scalar::<u64>()
        .await?
        .ok_or_else(|| AppError::system("order tidak terbuat"))?;
        db::query!("INSERT INTO payments (order_id) VALUES ({id})")
            .insert()
            .await?;
        Ok(id)
    }

    async fn save_charge(&self, order_id: u64, charge: &Charge) -> Result<(), AppError> {
        let (reference, qr_url) = (&charge.reference, &charge.qr_url);
        db::query!(
            "UPDATE payments SET provider_reference = {reference}, qr_url = {qr_url}, provider_status = 'pending',
                updated_at = now() WHERE order_id = {order_id} AND qr_url IS NULL"
        )
        .update()
        .await?;
        Ok(())
    }

    async fn set_status(&self, order_id: u64, status: &str) -> Result<(), AppError> {
        db::query!(
            "UPDATE orders SET status = {status},
                paid_at = CASE WHEN {status} = 'paid' THEN COALESCE(paid_at, now()) ELSE paid_at END
             WHERE id = {order_id}"
        )
        .update()
        .await?;
        announce(order_id).await
    }

    async fn set_access(&self, order_id: u64, status: &str) -> Result<(), AppError> {
        db::query!("UPDATE orders SET access_status = {status} WHERE id = {order_id}")
            .update()
            .await?;
        announce(order_id).await
    }

    async fn log_event(&self, order_id: u64, event: &ProviderEvent, outcome: &str) -> Result<(), AppError> {
        let (status, payload) = (&event.raw_status, &event.payload);
        // Pengecekan berkala yang tidak mengubah apa pun tidak perlu memenuhi tabel.
        if outcome != "ignored" {
            db::query!(
                "INSERT INTO payment_notifications (order_id, provider_status, outcome, payload)
                 VALUES ({order_id}, {status}, {outcome}, {payload})"
            )
            .insert()
            .await?;
        }
        db::query!("UPDATE payments SET provider_status = {status}, updated_at = now() WHERE order_id = {order_id}")
            .update()
            .await?;
        Ok(())
    }

    async fn refund_by_key(&self, key: &str) -> Result<Option<Refund>, AppError> {
        let id = db::query!("SELECT id FROM refunds WHERE idempotency_key = {key}")
            .scalar::<u64>()
            .await?;
        load_refund(id).await
    }

    async fn insert_refund(&self, refund: &NewRefund<'_>) -> Result<u64, AppError> {
        let (order_id, key, amount) = (refund.order_id, refund.idempotency_key, refund.amount_idr);
        let (reason, reference, by) = (refund.reason, refund.reference, refund.by);
        let method = if reference.is_some() { "manual" } else { "provider" };
        db::query!(
            "INSERT INTO refunds (order_id, idempotency_key, amount_idr, method, reason, reference, requested_by)
             VALUES ({order_id}, {key}, {amount}, {method}, {reason}, {reference}, {by}) RETURNING id"
        )
        .scalar::<u64>()
        .await?
        .ok_or_else(|| AppError::system("refund tidak terbuat"))
    }

    async fn refund(&self, id: u64) -> Result<Refund, AppError> {
        load_refund(Some(id)).await?.ok_or(AppError::NotFound)
    }

    async fn pending_refund(&self, order_id: u64) -> Result<Option<Refund>, AppError> {
        let id = db::query!("SELECT id FROM refunds WHERE order_id = {order_id} AND status = 'pending'")
            .scalar::<u64>()
            .await?;
        load_refund(id).await
    }

    async fn finish_refund(&self, id: u64, succeeded: bool) -> Result<(), AppError> {
        let status = if succeeded { "succeeded" } else { "failed" };
        db::query!("UPDATE refunds SET status = {status}, completed_at = now() WHERE id = {id} AND status = 'pending'")
            .update()
            .await?;
        Ok(())
    }

    async fn unsettled(&self) -> Result<Vec<u64>, AppError> {
        Ok(db::query!(
            "SELECT id FROM orders o
             WHERE (o.status = 'pending' AND o.created_at < now() - interval '30 seconds')
                OR o.access_status = 'processing'
                OR EXISTS (SELECT 1 FROM refunds r WHERE r.order_id = o.id AND r.status = 'pending'
                    AND r.created_at < now() - interval '2 minutes')
             ORDER BY (o.status = 'pending' AND o.expires_at > now()), o.id LIMIT 50"
        )
        .select_as::<u64>()
        .await?)
    }

    async fn save_fee(&self, invoice: &str, fee_idr: i64, by: u64) -> Result<bool, AppError> {
        let saved = db::query!(
            "INSERT INTO payment_fees (order_id, fee_idr, imported_by)
             SELECT id, {fee_idr}::bigint, {by}::bigint FROM orders WHERE invoice = {invoice} AND status = 'paid'
             ON CONFLICT (order_id) DO UPDATE SET fee_idr = EXCLUDED.fee_idr, imported_by = EXCLUDED.imported_by"
        )
        .insert()
        .await?;
        Ok(saved.rows_affected() > 0)
    }
}
