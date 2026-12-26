mod support;

use laravel::testing::prelude::*;
use support::{product, ready_content, student};

#[laravel::test]
async fn halaman_publik_punya_metadata_pencarian(app: Application) {
    student().await;
    let id = product(7000, &[ready_content("latihan", &["pu"]).await]).await;
    app.get("/")
        .await
        .assert_head()
        .title("Mekara | Tryout & Simulasi UTBK-SNBT")
        .meta("og:site_name", "Mekara")
        .schema("Organization")
        .has("canonical")
        .missing("robots");
    app.get("/catalog")
        .await
        .assert_head()
        .title("Mekara | Katalog Paket Belajar");
    app.get(format!("/catalog/{id}").as_str())
        .await
        .assert_head()
        .title("Mekara | Paket")
        .schema("Product")
        .missing("robots");

    let sitemap = app.get("/sitemap.xml").await;
    sitemap.assert_ok();
    let xml = sitemap.text();
    let entry = xml
        .split("<url>")
        .find(|entry| entry.contains(&format!("/catalog/{id}</loc>")))
        .expect("produk terbit ada di sitemap");
    let lastmod = entry
        .split("<lastmod>")
        .nth(1)
        .and_then(|rest| rest.split("</lastmod>").next())
        .expect("produk punya lastmod");
    assert_eq!(lastmod.len(), "2026-12-26T00:00:00+00:00".len());
    assert!(lastmod.contains('T'));
    assert!(entry.contains("<priority>0.8</priority>"));
    assert!(xml.contains("<priority>1.0</priority>"));
}

#[laravel::test]
async fn halaman_pribadi_dan_error_tidak_masuk_pencarian(app: Application) {
    let siswa = student().await;
    app.get("/my-tryouts")
        .acting_as(&siswa)
        .await
        .assert_head()
        .title("Mekara | Paket Saya")
        .has("robots");
    app.get("/login")
        .await
        .assert_head()
        .title("Mekara | Masuk")
        .has("robots");
    app.get("/ngawur")
        .await
        .assert_head()
        .title("Mekara | Halaman Tidak Ditemukan")
        .has("robots");
}
