use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "activity_logs")]
pub struct ActivityLogs {
    pub id: u64,
    pub actor_id: Option<u64>,
    pub actor_email: Option<String>,
    pub actor_role: Option<String>,
    pub action: String,
    pub subject_type: Option<String>,
    pub subject_id: Option<String>,
    pub reason: Option<String>,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
    #[default]
    pub metadata: serde_json::Value,
    #[default]
    pub created_at: Timestamp,
}
