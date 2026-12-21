use laravel::model::update;

use super::models::SiteSetting;
use crate::modules::settings::application::{SettingsError, SettingsRepository};
use crate::modules::settings::domain::MaintenanceMode;

const ROW_ID: u64 = 1;

pub struct PgSettingsRepository;

fn repo_err(e: laravel::Error) -> SettingsError {
    SettingsError::Repository(e.to_string())
}

async fn load_row() -> Result<SiteSetting, SettingsError> {
    SiteSetting::find(ROW_ID)
        .await
        .map_err(repo_err)?
        .ok_or_else(|| SettingsError::Repository("baris site_settings tidak ada".into()))
}

impl SettingsRepository for PgSettingsRepository {
    async fn get_maintenance_mode(&self) -> Result<MaintenanceMode, SettingsError> {
        let row = load_row().await?;
        Ok(MaintenanceMode::restore(row.maintenance_on, row.maintenance_message))
    }

    async fn set_maintenance_mode(&self, mode: &MaintenanceMode, changed_by: u64) -> Result<(), SettingsError> {
        let mut row = load_row().await?;
        update!(row {
            maintenance_on: mode.is_enabled(),
            maintenance_message: mode.message().map(str::to_string),
            changed_by: Some(changed_by),
            changed_at: Some(laravel::now()),
        })
        .await
        .map_err(repo_err)?;
        Ok(())
    }
}
