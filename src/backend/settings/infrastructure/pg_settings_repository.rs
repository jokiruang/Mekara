use laravel::model::update;

use super::models::SiteSetting;
use crate::backend::settings::application::{SettingsError, SettingsRepository};
use crate::backend::settings::domain::{Closure, SiteMode};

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
    async fn get_site_mode(&self) -> Result<SiteMode, SettingsError> {
        let row = load_row().await?;
        Ok(SiteMode {
            maintenance: row.maintenance_on,
            coming_soon: row.coming_soon_on,
        })
    }

    async fn set_closure(&self, closure: Closure, enable: bool, changed_by: u64) -> Result<(), SettingsError> {
        let mut row = load_row().await?;
        let (maintenance_on, coming_soon_on) = match closure {
            Closure::Maintenance => (enable, row.coming_soon_on),
            Closure::ComingSoon => (row.maintenance_on, enable),
        };
        update!(row {
            maintenance_on: maintenance_on,
            coming_soon_on: coming_soon_on,
            changed_by: Some(changed_by),
            changed_at: Some(laravel::now()),
        })
        .await
        .map_err(repo_err)?;
        Ok(())
    }
}
