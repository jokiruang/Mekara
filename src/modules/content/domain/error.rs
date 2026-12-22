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
}
