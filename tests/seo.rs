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
    assert!(sitemap.text().contains(&format!("/catalog/{id}</loc>")));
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
