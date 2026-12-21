use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "site_settings")]
pub struct SiteSetting {
    pub id: u64,
    #[default]
    pub maintenance_on: bool,
    pub maintenance_message: Option<String>,
    pub changed_by: Option<u64>,
    pub changed_at: Option<Timestamp>,
}
