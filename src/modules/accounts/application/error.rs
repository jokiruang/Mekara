use crate::modules::accounts::domain::DomainError;

#[derive(Debug, thiserror::Error)]
pub enum AccountsError {
    #[error("email Google belum terverifikasi")]
    EmailNotVerified,
    #[error("akun tidak aktif")]
    AccountNotActive,
    #[error("email sudah tertaut ke akun Google lain")]
    GoogleAccountMismatch,
    #[error(transparent)]
    Domain(#[from] DomainError),
    #[error("kesalahan penyimpanan: {0}")]
    Repository(String),
    #[error("user dengan email itu belum pernah login")]
    UserNotFound,
    #[error("user ini sudah Superadmin")]
    AlreadySuperadmin,
}
