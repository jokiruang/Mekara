use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Clone, Section)]
pub struct Midtrans {
    #[env("MIDTRANS_SERVER_KEY")]
    pub server_key: Option<String>,
    #[env("MIDTRANS_PRODUCTION", default = false)]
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
