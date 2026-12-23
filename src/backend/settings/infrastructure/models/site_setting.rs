use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "site_settings")]
pub struct SiteSetting {
    pub id: u64,
    #[default]
    pub maintenance_on: bool,
    #[default]
    pub coming_soon_on: bool,
    pub changed_by: Option<u64>,
    pub changed_at: Option<Timestamp>,
}
