use crate::shared::AppError;

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum ContentError {
    #[error("nilai {0} tidak valid: {1}")]
    InvalidValue(&'static str, String),
    #[error("judul wajib diisi")]
    EmptyTitle,
    #[error("konten belum siap: {}", .0.join("; "))]
    NotReady(Vec<String>),
    #[error("konten yang sudah diarsipkan tidak bisa diubah")]
    Archived,
    #[error("konten yang sudah Siap harus dibuka sebagai revisi dulu")]
    Frozen,
    #[error("susunan subtes tidak sesuai kategori")]
    InvalidSections,
    #[error("LBI sudah diganti LIP. Pakai subtes LIP")]
    RetiredSubtest,
    #[error("domain soal LIP wajib dipilih: Saintek atau Soshum")]
    MissingDomain,
    #[error("jumlah soal Saintek tidak boleh melebihi jumlah soal LIP")]
    InvalidDomainMix,
}

impl From<ContentError> for AppError {
    fn from(error: ContentError) -> Self {
        match error {
            ContentError::NotReady(problems) => Self::Invalid(problems),
            other => Self::invalid(other.to_string()),
        }
    }
}
