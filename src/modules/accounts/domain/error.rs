#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DomainError {
    #[error("role tidak dikenali: {0}")]
    InvalidRole(String),
    #[error("status akun tidak dikenali: {0}")]
    InvalidStatus(String),
}
