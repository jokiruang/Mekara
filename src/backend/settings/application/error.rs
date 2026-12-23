#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("gagal mengakses pengaturan: {0}")]
    Repository(String),
}
