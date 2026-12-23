use laravel::db;
use laravel::model::create;
use serde_json::Value;

use super::models::ActivityLogs;
use crate::modules::audit::application::{ActivityLogReader, ActivityLogRepository, AuditError, LogFilter, LogRow};
use crate::modules::audit::domain::ActivityEntry;
use crate::shared::db::{decode_page, like};
use crate::shared::{AppError, PER_PAGE, Page};

pub struct PgActivityLogRepository;

impl ActivityLogRepository for PgActivityLogRepository {
    async fn append(&self, entry: &ActivityEntry) -> Result<(), AuditError> {
        let meta = serde_json::to_value(&entry.metadata).map_err(|e| AuditError::Repository(e.to_string()))?;

        create!(ActivityLogs {
            actor_id: entry.actor.as_ref().map(|a| a.id),
            actor_email: entry.actor.as_ref().map(|a| a.email.clone()),
            actor_role: entry.actor.as_ref().map(|a| a.role.clone()),
            action: entry.action.as_str(),
            subject_type: entry.subject.as_ref().map(|s| s.kind.clone()),
            subject_id: entry.subject.as_ref().map(|s| s.id.clone()),
            reason: entry.reason.clone(),
            ip: entry.context.ip.clone(),
            user_agent: entry.context.user_agent.clone(),
            metadata: meta,
        })
        .await
        .map_err(|e| AuditError::Repository(e.to_string()))?;

        Ok(())
    }
}

impl ActivityLogReader for PgActivityLogRepository {
    async fn list(&self, filter: &LogFilter) -> Result<Page<LogRow>, AppError> {
        let (q, pattern) = (filter.q.trim(), like(&filter.q));
        let (area, from, to) = (&filter.area, &filter.from, &filter.to);
        let offset = Page::<()>::offset(filter.page);
        let rows = db::query!(
            "WITH matched AS (
                SELECT id, created_at, actor_email, actor_role, action,
                    subject_type || ' ' || subject_id AS subject, reason, ip, metadata
                FROM activity_logs
                WHERE ({q}::text = '' OR actor_email ILIKE {pattern} OR action ILIKE {pattern}
                        OR reason ILIKE {pattern} OR subject_type || ' ' || subject_id ILIKE {pattern})
                    AND ({area}::text = '' OR split_part(action, '.', 1) = {area})
                    AND ({from}::text = '' OR created_at >= (NULLIF({from}, '')::date)::timestamp AT TIME ZONE 'Asia/Jakarta')
                    AND ({to}::text = '' OR created_at < (NULLIF({to}, '')::date + 1)::timestamp AT TIME ZONE 'Asia/Jakarta')
            )
            SELECT json_build_object('total', (SELECT count(*) FROM matched),
                'items', COALESCE((SELECT json_agg(t) FROM (
                    SELECT * FROM matched ORDER BY id DESC LIMIT {PER_PAGE} OFFSET {offset}) t), '[]'))"
        )
        .scalar::<Value>()
        .await?;
        decode_page(rows, filter.page)
    }
}
