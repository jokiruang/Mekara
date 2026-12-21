use crate::modules::audit::domain::AuditDomainError;

#[derive(Debug, thiserror::Error)]
pub enum AuditError {
    #[error("aksi sensitif wajib menyertakan alasan")]
    ReasonRequired,
    #[error(transparent)]
    Domain(#[from] AuditDomainError),
    #[error("gagal menyimpan log: {0}")]
    Repository(String),
}
