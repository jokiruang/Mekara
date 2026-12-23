use laravel::db;
use serde_json::Value;

use crate::modules::access::application::{AccessFilter, AccessListItem, AccessRepository};
use crate::modules::access::domain::Source;
use crate::shared::db::{decode_page, like};
use crate::shared::{AppError, PER_PAGE, Page};

pub struct PgAccessRepository;

impl AccessRepository for PgAccessRepository {
    async fn list(&self, filter: &AccessFilter) -> Result<Page<AccessListItem>, AppError> {
        let (q, pattern) = (filter.q.trim(), like(&filter.q));
        let (source, status) = (&filter.source, &filter.status);
        let offset = Page::<()>::offset(filter.page);
        let rows = db::query!(
            "WITH matched AS (
                SELECT e.id, u.name AS user_name, u.email AS user_email, c.title AS content_title,
                    c.code AS content_code, e.source_type AS source, e.reason, g.name AS granted_by, e.created_at,
                    e.revoked_at, e.revoke_reason
                FROM entitlements e
                JOIN users u ON u.id = e.user_id
                JOIN contents c ON c.id = e.content_id
                LEFT JOIN users g ON g.id = e.granted_by
                WHERE ({q}::text = '' OR u.name ILIKE {pattern} OR u.email ILIKE {pattern}
                        OR c.title ILIKE {pattern} OR c.code ILIKE {pattern})
                    AND ({source}::text = '' OR e.source_type = {source})
                    AND ({status}::text = '' OR ({status} = 'active') = (e.revoked_at IS NULL))
            )
            SELECT json_build_object('total', (SELECT count(*) FROM matched),
                'items', COALESCE((SELECT json_agg(t) FROM (
                    SELECT * FROM matched ORDER BY id DESC LIMIT {PER_PAGE} OFFSET {offset}) t), '[]'))"
        )
        .scalar::<Value>()
        .await?;
        decode_page(rows, filter.page)
    }

    async fn grant(
        &self,
        user_id: u64,
        content_ids: &[u64],
        source: Source,
        product_id: Option<u64>,
        by: Option<u64>,
        reason: Option<&str>,
    ) -> Result<u64, AppError> {
        let (kind, source_id) = (source.kind(), source.id());
        let mut granted = 0;
        for content_id in content_ids {
            granted += db::query!(
                "INSERT INTO entitlements (user_id, content_id, source_type, source_id, product_id, granted_by, reason)
                 VALUES ({user_id}, {content_id}, {kind}, {source_id}, {product_id}, {by}, {reason})
                 ON CONFLICT DO NOTHING"
            )
            .insert()
            .await?
            .rows_affected();
        }
        Ok(granted)
    }

    async fn lock_active(&self, id: u64) -> Result<String, AppError> {
        db::query!("SELECT source_type FROM entitlements WHERE id = {id} AND revoked_at IS NULL FOR UPDATE")
            .scalar::<String>()
            .await?
            .ok_or(AppError::NotFound)
    }

    async fn revoke(&self, id: u64, by: u64, reason: &str) -> Result<(), AppError> {
        db::query!(
            "UPDATE entitlements SET revoked_at = now(), revoked_by = {by}, revoke_reason = {reason}
             WHERE id = {id} AND revoked_at IS NULL"
        )
        .update()
        .await?;
        Ok(())
    }

    async fn revoke_source(&self, source: Source, by: Option<u64>, reason: &str) -> Result<(), AppError> {
        let (kind, source_id) = (source.kind(), source.id());
        db::query!(
            "UPDATE entitlements SET revoked_at = now(), revoked_by = {by}, revoke_reason = {reason}
             WHERE source_type = {kind} AND source_id = {source_id} AND revoked_at IS NULL"
        )
        .update()
        .await?;
        Ok(())
    }

    async fn has_access(&self, user_id: u64, content_id: u64) -> Result<bool, AppError> {
        Ok(db::query!(
            "SELECT EXISTS (SELECT 1 FROM entitlements
             WHERE user_id = {user_id} AND content_id = {content_id} AND revoked_at IS NULL)"
        )
        .scalar::<bool>()
        .await?
        .unwrap_or(false))
    }

    async fn owned(&self, user_id: u64) -> Result<Vec<u64>, AppError> {
        Ok(
            db::query!("SELECT DISTINCT content_id FROM entitlements WHERE user_id = {user_id} AND revoked_at IS NULL")
                .select_as::<u64>()
                .await?,
        )
    }

    async fn student_id(&self, email: &str) -> Result<Option<u64>, AppError> {
        Ok(
            db::query!("SELECT id FROM users WHERE lower(email) = {email} AND role = 'user'")
                .scalar::<u64>()
                .await?,
        )
    }
}
