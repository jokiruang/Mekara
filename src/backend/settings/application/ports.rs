use std::future::Future;

use super::error::SettingsError;
use crate::backend::settings::domain::{Closure, SiteMode};

pub trait SettingsRepository {
    fn get_site_mode(&self) -> impl Future<Output = Result<SiteMode, SettingsError>> + Send;
    fn set_closure(
        &self,
        closure: Closure,
        enable: bool,
        changed_by: u64,
    ) -> impl Future<Output = Result<(), SettingsError>> + Send;
}
