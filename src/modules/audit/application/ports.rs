use std::future::Future;

use super::error::AuditError;
use crate::modules::audit::domain::ActivityEntry;

pub trait ActivityLogRepository {
    fn append(&self, entry: &ActivityEntry) -> impl Future<Output = Result<(), AuditError>> + Send;
}
