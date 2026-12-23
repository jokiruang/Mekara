use crate::backend::accounts::domain::DomainError;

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
    #[error("format email tidak valid")]
    InvalidEmail,
    #[error("email ini sudah menjadi Admin atau Superadmin")]
    AlreadyInternal,
    #[error("email ini sudah terdaftar sebagai siswa. Hapus dulu akunnya di User Management, lalu undang lagi")]
    AlreadyStudent,
    #[error("email ini masih punya undangan aktif")]
    AlreadyInvited,
    #[error("undangan tidak ditemukan atau sudah tidak aktif")]
    InvitationNotFound,
}
