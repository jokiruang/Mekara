use std::future::Future;

use super::error::SettingsError;
use crate::modules::settings::domain::MaintenanceMode;

pub trait SettingsRepository {
    fn get_maintenance_mode(&self) -> impl Future<Output = Result<MaintenanceMode, SettingsError>> + Send;
    fn set_maintenance_mode(
        &self,
        mode: &MaintenanceMode,
        changed_by: u64,
    ) -> impl Future<Output = Result<(), SettingsError>> + Send;
}
