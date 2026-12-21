use laravel::prelude::*;

use crate::modules::audit::application::{AuditError, RecordActivity};
use crate::modules::audit::domain::{ActivityEntry, RequestContext};
use crate::modules::audit::infrastructure::PgActivityLogRepository;

pub fn context_from(request: &Request) -> RequestContext {
    RequestContext {
        ip: Some(request.ip().to_string()),
        user_agent: request.header("user-agent").map(str::to_string),
    }
}

pub async fn record(entry: ActivityEntry) -> Result<(), AuditError> {
    RecordActivity::new(&PgActivityLogRepository).execute(entry).await
}
