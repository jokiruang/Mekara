use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// Cara siswa membayar order baru. Order lama tetap dicek dengan cara yang dipakai saat dibuat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DokuMode {
    /// Halaman bayar DOKU, berisi semua metode yang aktif di dashboard.
    Checkout,
    /// QRIS langsung di halaman Mekara. Butuh layanan QRIS yang sudah disetujui.
    Qris,
}

impl std::str::FromStr for DokuMode {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "checkout" => Ok(Self::Checkout),
            "qris" => Ok(Self::Qris),
            _ => Err("isi dengan checkout atau qris"),
        }
    }
}

#[derive(Clone, Section)]
pub struct Doku {
    #[env("DOKU_MODE", default = DokuMode::Checkout)]
    pub mode: DokuMode,
    #[env("DOKU_CLIENT_ID")]
    pub client_id: Option<String>,
    #[env("DOKU_SECRET_KEY")]
    pub secret_key: Option<String>,
    /// Diberikan DOKU setelah layanan QRIS disetujui.
    #[env("DOKU_MERCHANT_ID")]
    pub merchant_id: Option<String>,
    #[env("DOKU_TERMINAL_ID", default = "A01")]
    pub terminal_id: String,
    /// Kode pos usaha, ikut tertulis di QRIS.
    #[env("DOKU_POSTAL_CODE")]
    pub postal_code: Option<String>,
    /// Kunci privat RSA (PKCS#8) milik Mekara. Kunci publiknya dipasang di dashboard DOKU.
    #[env("DOKU_PRIVATE_KEY")]
    pub private_key: Option<String>,
    /// `false` memakai sandbox. Client ID dan Secret Key sandbox berbeda dari production.
    #[env("DOKU_PRODUCTION", default = false)]
    pub production: bool,
}

#[derive(Clone, Section)]
pub struct Support {
    /// Nomor Service Center dengan kode negara, misalnya 6281234567890.
    #[env("WHATSAPP_NUMBER")]
    pub whatsapp: Option<String>,
}

#[derive(Clone, Section)]
pub struct Proxies {
    /// Alamat reverse proxy yang dipercaya, dipisah koma. Tanpa ini semua pengunjung tercatat memakai IP proxy.
    #[env("TRUSTED_PROXIES", default = "")]
    pub trusted: String,
}
