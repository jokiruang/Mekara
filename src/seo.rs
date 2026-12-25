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

pub async fn sitemap() -> laravel::Result<Response> {
    let products = or_abort(PgProductRepository.storefront(None).await)?;
    let pages = ["/", "/catalog", "/info/tentang", "/info/syarat", "/info/privasi"].map(String::from);
    let urls: String = pages
        .into_iter()
        .chain(products.iter().map(|product| format!("/catalog/{}", product.id)))
        .map(|path| format!("  <url><loc>{}</loc></url>\n", absolute(&path)))
        .collect();
    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{urls}</urlset>\n"
    );
    Ok(xml.with_header("content-type", "application/xml; charset=utf-8"))
}
