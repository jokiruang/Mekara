use crate::modules::audit::application::AuditError;
use crate::modules::settings::domain::SettingsDomainError;

#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("hanya Superadmin yang boleh mengubah pengaturan ini")]
    Forbidden,
    #[error(transparent)]
    Domain(#[from] SettingsDomainError),
    #[error(transparent)]
    Audit(#[from] AuditError),
    #[error("gagal mengakses pengaturan: {0}")]
    Repository(String),
}
