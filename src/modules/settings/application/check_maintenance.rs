use super::{error::SettingsError, ports::SettingsRepository};

pub struct CheckMaintenance<'a, S> {
    settings: &'a S,
}

impl<'a, S: SettingsRepository> CheckMaintenance<'a, S> {
    pub fn new(settings: &'a S) -> Self {
        Self { settings }
    }

    pub async fn blocks(&self, path: &str) -> Result<bool, SettingsError> {
        Ok(self.settings.get_maintenance_mode().await?.blocks(path))
    }
}
