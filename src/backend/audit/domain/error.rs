#[derive(Debug, PartialEq, thiserror::Error)]
pub enum AuditDomainError {
    #[error("format action tidak valid: {0}")]
    InvalidAction(String),
}
