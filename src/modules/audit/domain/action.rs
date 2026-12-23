use super::error::AuditDomainError;

const SENSITIVE_PREFIXES: [&str; 7] = [
    "data.export",
    "payment.refund",
    "access.revoke",
    "admin.",
    "user.",
    "maintenance.",
    "coming_soon.",
];

#[derive(Debug, PartialEq, Clone, Eq)]
pub struct Action(String);

impl Action {
    pub fn new(value: &str) -> Result<Self, AuditDomainError> {
        let valid = value.len() <= 100
            && value.contains('.')
            && value
                .split('.')
                .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_lowercase() || c == '_'));

        if valid {
            Ok(Self(value.to_string()))
        } else {
            Err(AuditDomainError::InvalidAction(value.to_string()))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_sensitive(&self) -> bool {
        SENSITIVE_PREFIXES.iter().any(|prefix| self.0.starts_with(prefix))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_valid_diterima() {
        assert!(Action::new("auth.login").is_ok());
        assert!(Action::new("question.bulk_delete").is_ok());
    }

    #[test]
    fn format_salah_ditolak() {
        for bad in ["login", "Auth.Login", "auth.", ".login", "auth..login"] {
            assert!(Action::new(bad).is_err(), "{bad} harusnya ditolak");
        }
    }

    #[test]
    fn aksi_sensitif_terdeteksi() {
        assert!(Action::new("maintenance.enable").unwrap().is_sensitive());
        assert!(!Action::new("auth.login").unwrap().is_sensitive());
    }
}
