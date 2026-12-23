use laravel::db;
use serde_json::Value;

use crate::modules::analytics::application::{AnalyticsRepository, Sales, SourceCount, Totals, TrendPoint};
use crate::modules::analytics::domain::Period;
use crate::shared::AppError;
use crate::shared::db::decode;

/// Hanya membaca. Revenue dihitung dari order lunas, tanggalnya memakai waktu bayar.
pub struct PgAnalyticsRepository;

impl AnalyticsRepository for PgAnalyticsRepository {
    async fn totals(&self, period: Period) -> Result<Totals, AppError> {
        let days = period.days();
        let rows = db::query!(
            "WITH paid AS (
                SELECT * FROM order_summaries WHERE status = 'paid'
                    AND ({days}::bigint IS NULL OR paid_at >= now() - make_interval(days => {days}::bigint::int))
            )
            SELECT json_build_object(
                'students', (SELECT count(*) FROM users WHERE role = 'user'),
                'active_products', (SELECT count(*) FROM products WHERE status = 'published'),
                'pending_claims', (SELECT count(*) FROM free_trial_claims WHERE status = 'pending_review'),
                'gross_idr', (SELECT COALESCE(sum(amount_idr), 0) FROM paid),
                'refund_idr', (SELECT COALESCE(sum(succeeded_refund_idr), 0) FROM paid),
                'fee_idr', (SELECT COALESCE(sum(fee_idr), 0) FROM paid),
                'paying_users', (SELECT count(DISTINCT user_id) FROM paid))"
        )
        .scalar::<Value>()
        .await?;
        decode(rows)
    }

    async fn trend(&self, period: Period) -> Result<Vec<TrendPoint>, AppError> {
        let (unit, count) = period.buckets();
        let step = format!("1 {unit}");
        let format = if unit == "month" { "Mon YYYY" } else { "DD Mon" };
        let rows = db::query!(
            "WITH points AS (
                SELECT generate_series(
                    date_trunc({unit}::text, now() AT TIME ZONE 'Asia/Jakarta') - ({count}::bigint - 1) * {step}::interval,
                    date_trunc({unit}::text, now() AT TIME ZONE 'Asia/Jakarta'), {step}::interval) AS at
            ), paid AS (
                SELECT date_trunc({unit}::text, paid_at AT TIME ZONE 'Asia/Jakarta') AS at,
                    sum(amount_idr - succeeded_refund_idr) AS revenue, count(DISTINCT user_id) AS paying
                FROM order_summaries WHERE status = 'paid' GROUP BY 1
            ), joined AS (
                SELECT date_trunc({unit}::text, created_at AT TIME ZONE 'Asia/Jakarta') AS at, count(*) AS registered
                FROM users WHERE role = 'user' GROUP BY 1
            )
            SELECT json_agg(json_build_object('label', to_char(points.at, {format}::text),
                'revenue_idr', COALESCE(paid.revenue, 0), 'registered', COALESCE(joined.registered, 0),
                'paying', COALESCE(paid.paying, 0)) ORDER BY points.at)
            FROM points LEFT JOIN paid ON paid.at = points.at LEFT JOIN joined ON joined.at = points.at"
        )
        .scalar::<Value>()
        .await?;
        decode(rows)
    }

    async fn sales(&self, period: Period) -> Result<Sales, AppError> {
        let days = period.days();
        let rows = db::query!(
            "WITH paid AS (
                SELECT * FROM order_summaries WHERE status = 'paid'
                    AND ({days}::bigint IS NULL OR paid_at >= now() - make_interval(days => {days}::bigint::int))
            ), products AS (
                SELECT product_name AS label, sum(amount_idr - succeeded_refund_idr) AS revenue, count(*) AS sold
                FROM paid GROUP BY product_id, product_name
            )
            SELECT json_build_object(
                'revenue_by_product', COALESCE((SELECT json_agg(json_build_object('label', label, 'value', revenue))
                    FROM (SELECT * FROM products ORDER BY revenue DESC, label LIMIT 8) t), '[]'),
                'sales_by_product', COALESCE((SELECT json_agg(json_build_object('label', label, 'value', sold))
                    FROM (SELECT * FROM products ORDER BY sold DESC, label LIMIT 8) t), '[]'),
                'sales_by_kind', COALESCE((SELECT json_agg(json_build_object('label', product_kind, 'value', sold))
                    FROM (SELECT product_kind, count(*) AS sold FROM paid GROUP BY 1 ORDER BY 2 DESC) t), '[]'))"
        )
        .scalar::<Value>()
        .await?;
        decode(rows)
    }

    async fn sources(&self, period: Period) -> Result<Vec<SourceCount>, AppError> {
        let days = period.days();
        let rows = db::query!(
            "SELECT COALESCE(json_agg(t), '[]') FROM (
                SELECT COALESCE(u.referral_source, 'belum_diisi') AS source, count(*) AS registered,
                    count(*) FILTER (WHERE p.revenue IS NOT NULL) AS paying,
                    count(*) FILTER (WHERE EXISTS (SELECT 1 FROM free_trial_claims f
                        WHERE f.user_id = u.id AND f.status = 'approved')) AS claimed,
                    COALESCE(sum(p.revenue), 0) AS revenue_idr
                FROM users u
                LEFT JOIN (SELECT user_id, sum(amount_idr - succeeded_refund_idr) AS revenue
                    FROM order_summaries WHERE status = 'paid' GROUP BY user_id) p ON p.user_id = u.id
                WHERE u.role = 'user'
                    AND ({days}::bigint IS NULL OR u.created_at >= now() - make_interval(days => {days}::bigint::int))
                GROUP BY 1 ORDER BY 2 DESC) t"
        )
        .scalar::<Value>()
        .await?;
        decode(rows)
    }
}
