use laravel::model::create;

use super::models::ActivityLogs;
use crate::modules::audit::application::{ActivityLogRepository, AuditError};
use crate::modules::audit::domain::ActivityEntry;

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
