use crate::modules::content::domain::ContentError;

#[derive(Debug, thiserror::Error)]
pub enum ContentAppError {
    #[error("konten tidak ditemukan")]
    NotFound,
    #[error(transparent)]
    Domain(#[from] ContentError),
    #[error("gagal mengakses bank soal: {0}")]
    Repository(String),
}
