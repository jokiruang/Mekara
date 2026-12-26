use laravel::config::Config;
use laravel::head::schema::{Organization, WebSite};
use laravel::head::{Head, HeadConfig, Icon, ImageType, OgImage, OgType, Robots, TwitterCard};
use laravel::prelude::*;

use crate::backend::catalog::application::ProductRepository;
use crate::backend::catalog::infrastructure::PgProductRepository;
use crate::shared::http::or_abort;

const DESCRIPTION: &str = "Latihan dan simulasi UTBK-SNBT bertimer dengan pembahasan, trik cepat, dan performance \
    tracker per subtes. Mulai gratis di Mekara dan kenali progresmu menuju PTN impian.";

pub fn configure(head: &mut HeadConfig, _: &Config) {
    head.defaults(
        Head::new()
            .title_template("Mekara | %s")
            .description(DESCRIPTION)
            .canonical()
            .theme_color("#0150fe")
            .icon(Icon::new("/favicon.svg").mime(ImageType::Svg))
            .icon(Icon::new("/favicon-96.png").mime(ImageType::Png).sizes("96x96"))
            .apple_touch_icon(Icon::new("/apple-touch-icon.png").sizes("180x180"))
            .og_type(OgType::Website)
            .og_site_name("Mekara")
            .og_locale("id_ID")
            .og_image(OgImage::new("/og.png").alt("Mekara SNBT").size(1200, 630))
            .twitter_card(TwitterCard::SummaryLargeImage)
            .twitter_site("@mekarasnbt"),
    );
    head.errors(Head::new().robots([Robots::NoIndex, Robots::Follow]));
    for (status, title) in [
        (401, "Sesi Habis"),
        (403, "Tidak Bisa Dibuka"),
        (404, "Halaman Tidak Ditemukan"),
        (429, "Terlalu Banyak Permintaan"),
        (500, "Ada yang Tidak Beres"),
    ] {
        head.error(status, Head::new().title(title));
    }
}

/// Mesin pencari memakai ini untuk mengenali Mekara sebagai satu organisasi beserta akun resminya.
pub fn landing() -> Head {
    let home = absolute("/");
    Head::new()
        .title("Tryout & Simulasi UTBK-SNBT")
        .schema(WebSite::new().name("Mekara").url(&home).set("inLanguage", "id-ID"))
        .schema(
            Organization::new()
                .name("Mekara SNBT")
                .url(&home)
                .logo(absolute("/apple-touch-icon.png"))
                .same_as([
                    "https://www.instagram.com/mekarasnbt",
                    "https://www.tiktok.com/@mekarasnbt",
                    "https://x.com/mekarasnbt",
                    "https://www.threads.net/@mekarasnbt",
                ]),
        )
}

pub fn absolute(path: &str) -> String {
    format!("{}{path}", laravel::config().app.url.trim_end_matches('/'))
}

/// Hanya situs produksi yang boleh masuk hasil pencarian. Staging tertutup seluruhnya.
pub async fn robots() -> Response {
    let rules = if laravel::config().app.env.is_production() {
        format!(
            "User-agent: *\nDisallow: /admin\nDisallow: /api/\nDisallow: /auth/\nAllow: /\n\nSitemap: {}\n",
            absolute("/sitemap.xml")
        )
    } else {
        "User-agent: *\nDisallow: /\n".to_string()
    };
    rules.with_header("content-type", "text/plain; charset=utf-8")
}

/// `lastmod` hanya diisi dari waktu ubah yang sebenarnya. Google mengabaikannya kalau tanggalnya terbukti asal.
fn sitemap_url(path: &str, lastmod: Option<&str>, changefreq: &str, priority: &str) -> String {
    let lastmod = lastmod
        .map(|time| format!("    <lastmod>{time}</lastmod>\n"))
        .unwrap_or_default();
    format!(
        "  <url>\n    <loc>{}</loc>\n{lastmod}    <changefreq>{changefreq}</changefreq>\n    \
         <priority>{priority}</priority>\n  </url>\n",
        absolute(path)
    )
}

pub async fn sitemap() -> laravel::Result<Response> {
    let products = or_abort(PgProductRepository.storefront(None).await)?;
    let newest = products.iter().map(|product| product.updated_at.as_str()).max();
    let mut urls = sitemap_url("/", newest, "daily", "1.0");
    urls += &sitemap_url("/catalog", newest, "daily", "0.9");
    for product in &products {
        let path = format!("/catalog/{}", product.id);
        urls += &sitemap_url(&path, Some(&product.updated_at), "weekly", "0.8");
    }
    urls += &sitemap_url("/info/tentang", None, "monthly", "0.5");
    for path in ["/info/syarat", "/info/privasi"] {
        urls += &sitemap_url(path, None, "yearly", "0.3");
    }
    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{urls}</urlset>\n"
    );
    Ok(xml.with_header("content-type", "application/xml; charset=utf-8"))
}
