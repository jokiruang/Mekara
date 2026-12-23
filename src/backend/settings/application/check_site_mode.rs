use super::{error::SettingsError, ports::SettingsRepository};
use crate::backend::settings::domain::Closure;

pub struct CheckSiteMode<'a, S> {
    settings: &'a S,
}

impl<'a, S: SettingsRepository> CheckSiteMode<'a, S> {
    pub fn new(settings: &'a S) -> Self {
        Self { settings }
    }

    pub async fn closure_for(&self, path: &str) -> Result<Option<Closure>, SettingsError> {
        Ok(self.settings.get_site_mode().await?.closure_for(path))
    }
}
