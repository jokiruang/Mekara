use super::error::SettingsDomainError;

pub const MAX_MESSAGE_CHARS: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MaintenanceMode {
    enabled: bool,
    message: Option<String>,
}

impl MaintenanceMode {
    pub fn off() -> Self {
        Self::default()
    }

    pub fn on(message: &str) -> Result<Self, SettingsDomainError> {
        let message = message.trim();
        if message.is_empty() {
            return Err(SettingsDomainError::EmptyMessage);
        }
        if message.chars().count() > MAX_MESSAGE_CHARS {
            return Err(SettingsDomainError::MessageTooLong);
        }
        Ok(Self {
            enabled: true,
            message: Some(message.to_string()),
        })
    }

    pub fn restore(enabled: bool, message: Option<String>) -> Self {
        Self { enabled, message }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    pub fn blocks(&self, path: &str) -> bool {
        self.enabled && !is_emxempt_path(path)
    }
}

const EXEMPT_PREFIXES: [&str; 4] = ["/admin/", "/auth/", "/webhooks/", "/build/"];

pub fn is_emxempt_path(path: &str) -> bool {
    path == "/admin" || EXEMPT_PREFIXES.iter().any(|prefix| path.starts_with(prefix))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nyala_dengan_pesan() {
        let mode = MaintenanceMode::on("  Sedang perbaikan  ").unwrap();
        assert!(mode.is_enabled());
        assert_eq!(mode.message(), Some("Sedang perbaikan"));
    }

    #[test]
    fn pesan_kosong_ditolak() {
        assert_eq!(MaintenanceMode::on("   "), Err(SettingsDomainError::EmptyMessage));
    }

    #[test]
    fn pesan_terlalu_panjang_ditolak() {
        let long = "a".repeat(501);
        assert_eq!(MaintenanceMode::on(&long), Err(SettingsDomainError::MessageTooLong));
    }
}

#[test]
fn maintenance_mati_tidak_memblokir() {
    assert!(!MaintenanceMode::off().blocks("/"));
}

#[test]
fn maintenance_nyala_memblokir_halaman_publik() {
    let mode = MaintenanceMode::on("Perbaikan").unwrap();
    assert!(mode.blocks("/"));
    assert!(mode.blocks("/home"));
    assert!(mode.blocks("/administrator"));
}

#[test]
fn panel_login_webhook_aset_tetap_jalan() {
    let mode = MaintenanceMode::on("Perbaikan").unwrap();
    for path in [
        "/admin",
        "/admin/superadmin",
        "/auth/google/callback",
        "/webhooks/midtrans",
        "/build/app.js",
    ] {
        assert!(!mode.blocks(path), "{path} harusnya tidak diblokir");
    }
}
