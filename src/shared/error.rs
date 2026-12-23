/// Error bersama lapisan application. `Invalid` adalah pesan yang boleh dibaca pengguna.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("data tidak ditemukan")]
    NotFound,
    #[error("aksi ini tidak diizinkan")]
    Forbidden,
    #[error("{}", .0.join("; "))]
    Invalid(Vec<String>),
    #[error("kesalahan sistem: {0}")]
    System(String),
}

impl AppError {
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::Invalid(vec![message.into()])
    }

    pub fn system(error: impl std::fmt::Display) -> Self {
        Self::System(error.to_string())
    }
}
