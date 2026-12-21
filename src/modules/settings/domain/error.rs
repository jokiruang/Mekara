#[derive(Debug, PartialEq, thiserror::Error)]
pub enum SettingsDomainError {
    #[error("pesan maintenance wajib diisi")]
    EmptyMessage,
    #[error("pesan maintenance maksimal 500 karakter")]
    MessageTooLong,
}
