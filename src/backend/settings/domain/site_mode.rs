/// Halaman yang menggantikan situs siswa. Teksnya tetap, ada di `Maintenance.vue` dan `ComingSoon.vue`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Closure {
    Maintenance,
    ComingSoon,
}

impl Closure {
    /// Pesan untuk API, karena permintaan JSON tidak melihat halamannya.
    pub fn message(self) -> &'static str {
        match self {
            Self::Maintenance => "Mekara sedang dalam pemeliharaan. Coba lagi beberapa saat lagi, ya.",
            Self::ComingSoon => "Website Mekara masih dalam proses pengembangan.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SiteMode {
    pub maintenance: bool,
    pub coming_soon: bool,
}

impl SiteMode {
    /// Maintenance didahulukan bila keduanya menyala.
    pub fn closure_for(self, path: &str) -> Option<Closure> {
        if is_exempt(path) {
            None
        } else if self.maintenance {
            Some(Closure::Maintenance)
        } else if self.coming_soon && !is_open_while_coming_soon(path) {
            Some(Closure::ComingSoon)
        } else {
            None
        }
    }
}

/// Ujian yang sudah berjalan tidak boleh terputus. Memulai percobaan baru (`/api/attempts`) tetap diblokir.
const EXEMPT_PREFIXES: [&str; 7] = [
    "/admin/",
    "/auth/",
    "/webhooks/",
    "/build/",
    "/storage/",
    "/exam/",
    "/api/attempts/",
];

fn is_exempt(path: &str) -> bool {
    matches!(path, "/admin" | "/login" | "/robots.txt" | "/sitemap.xml")
        || EXEMPT_PREFIXES.iter().any(|prefix| path.starts_with(prefix))
}

/// Tautan yang tetap aktif di footer halaman Proses Pengembangan. Ditampilkan tanpa menu situs.
fn is_open_while_coming_soon(path: &str) -> bool {
    path == "/info/tentang"
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAINTENANCE: SiteMode = SiteMode {
        maintenance: true,
        coming_soon: false,
    };
    const COMING_SOON: SiteMode = SiteMode {
        maintenance: false,
        coming_soon: true,
    };

    #[test]
    fn mati_tidak_menutup_apa_pun() {
        assert_eq!(SiteMode::default().closure_for("/"), None);
    }

    #[test]
    fn halaman_siswa_tertutup() {
        for path in ["/", "/home", "/administrator", "/api/attempts", "/api/checkout"] {
            assert_eq!(MAINTENANCE.closure_for(path), Some(Closure::Maintenance), "{path}");
            assert_eq!(COMING_SOON.closure_for(path), Some(Closure::ComingSoon), "{path}");
        }
    }

    #[test]
    fn panel_login_webhook_aset_dan_ujian_tetap_jalan() {
        for path in [
            "/admin",
            "/login",
            "/admin/superadmin",
            "/auth/google/callback",
            "/webhooks/midtrans",
            "/robots.txt",
            "/build/app.js",
            "/exam/12",
            "/api/attempts/12/answers",
        ] {
            assert_eq!(MAINTENANCE.closure_for(path), None, "{path}");
            assert_eq!(COMING_SOON.closure_for(path), None, "{path}");
        }
    }

    #[test]
    fn tentang_hanya_terbuka_saat_coming_soon() {
        assert_eq!(COMING_SOON.closure_for("/info/tentang"), None);
        assert_eq!(COMING_SOON.closure_for("/support"), Some(Closure::ComingSoon));
        assert_eq!(MAINTENANCE.closure_for("/info/tentang"), Some(Closure::Maintenance));
    }

    #[test]
    fn maintenance_didahulukan() {
        let mode = SiteMode {
            maintenance: true,
            coming_soon: true,
        };
        assert_eq!(mode.closure_for("/"), Some(Closure::Maintenance));
    }
}
