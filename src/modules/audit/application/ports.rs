use std::future::Future;

use serde::{Deserialize, Serialize};

use super::error::AuditError;
use crate::modules::audit::domain::ActivityEntry;
use crate::shared::{AppError, Page};

pub trait ActivityLogRepository {
    fn append(&self, entry: &ActivityEntry) -> impl Future<Output = Result<(), AuditError>> + Send;
}

#[derive(Debug, Default)]
pub struct LogFilter {
    pub q: String,
    /// Bagian pertama nama aksi, misalnya `payment`.
    pub area: String,
    pub from: String,
    pub to: String,
    pub page: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LogRow {
    pub id: u64,
    pub created_at: String,
    pub actor_email: Option<String>,
    pub actor_role: Option<String>,
    pub action: String,
    pub subject: Option<String>,
    pub reason: Option<String>,
    pub ip: Option<String>,
    pub metadata: serde_json::Value,
}

pub trait ActivityLogReader {
    fn list(&self, filter: &LogFilter) -> impl Future<Output = Result<Page<LogRow>, AppError>> + Send;
}
