use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde_json::json;

use crate::modules::audit::application::{ActivityLogReader, AuditError, LogFilter, RecordActivity};
use crate::modules::audit::domain::{ActivityEntry, RequestContext};
use crate::modules::audit::infrastructure::PgActivityLogRepository;
use crate::shared::http::or_abort;

pub fn context_from(request: &Request) -> RequestContext {
    RequestContext {
        ip: Some(request.ip().to_string()),
        user_agent: request.header("user-agent").map(str::to_string),
    }
}

pub async fn record(entry: ActivityEntry) -> Result<(), AuditError> {
    RecordActivity::new(&PgActivityLogRepository).execute(entry).await
}

#[laravel::query]
pub struct LogQuery {
    #[default]
    q: String,
    #[default]
    area: String,
    from: Option<Date>,
    to: Option<Date>,
    #[default = 1]
    page: u32,
}

pub async fn index(Query(query): Query<LogQuery>) -> laravel::Result<Page> {
    let day = |date: Option<Date>| date.map(|d| d.to_string()).unwrap_or_default();
    let filter = LogFilter {
        q: query.q,
        area: query.area,
        from: day(query.from),
        to: day(query.to),
        page: query.page,
    };
    let filters = json!({ "q": filter.q, "area": filter.area, "from": filter.from, "to": filter.to });
    let logs = or_abort(PgActivityLogRepository.list(&filter).await)?;
    Ok(inertia::render("Admin/ActivityLogs/Index", props! { logs, filters }))
}
