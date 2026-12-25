mod support;

use laravel::auth::social::{self, Provider};
use laravel::db;
use laravel::testing::prelude::*;
use support::{internal_session, now, user_with_role};

#[laravel::test]
async fn user_baru_login_google_masuk_ke_home(app: Application) {
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123")
            .name("Siswa Uji")
            .verified_email("siswa@example.com"),
    );

    let response = app.get("/auth/google/callback").await;
    response.assert_redirect_to("/home");

    app.get("/home")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/my-tryouts");

    app.assert_database_has(
        "users",
        json!({ "email": "siswa@example.com", "provider_id": "google-123", "role": "user" }),
    )
    .await;
}

#[laravel::test]
async fn user_biasa_ditolak_di_admin(app: Application) {
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-456").verified_email("biasa@example.com"),
    );

    let response = app.get("/auth/google/callback").await;
    app.get("/admin").with_cookies_from(&response).await.assert_status(403);
}

#[laravel::test]
async fn email_belum_terverifikasi_ditolak(app: Application) {
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-789").unverified_email("palsu@example.com"),
    );

    app.get("/auth/google/callback").await.assert_status(403);
}

#[laravel::test]
async fn tamu_ditolak_di_admin(app: Application) {
    app.get("/admin").await.assert_redirect_to("/login");
}

const REMEMBER: &str = "remember_web";

/// Hanya cookie ingat-saya, seperti browser yang sesinya sudah habis.
fn remembered(login: &laravel::testing::TestResponse) -> String {
    login.cookie(REMEMBER).expect("cookie ingat-saya terkirim")
}

#[laravel::test]
async fn siswa_masuk_lagi_otomatis_setelah_sesi_habis(app: Application) {
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-321").verified_email("ingat@example.com"),
    );
    let login = app.get("/auth/google/callback").await;
    app.get("/home")
        .cookie(REMEMBER, remembered(&login))
        .await
        .assert_redirect_to("/my-tryouts");
}

#[laravel::test]
async fn admin_masuk_lagi_otomatis_tanpa_melewati_konfirmasi(app: Application) {
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-987").verified_email("admin@example.com"),
    );
    app.get("/auth/google/callback").await;
    db::query!("UPDATE users SET role = 'admin'").update().await.unwrap();
    let login = app.get("/auth/google/callback").await;
    login.assert_redirect_to("/admin");

    // Datang lewat halaman publik dulu, lalu ke panel dengan sesi baru itu.
    let landing = app.get("/").cookie(REMEMBER, remembered(&login)).await;
    landing.assert_session_missing("internal_confirmed_at");
    app.get("/admin/contents").with_cookies_from(&landing).await.assert_ok();
    app.assert_database_has("activity_logs", json!({ "action": "auth.session_renewed" }))
        .await;

    // Akun yang dinonaktifkan tidak ikut masuk lagi.
    db::query!("UPDATE users SET status = 'suspended'")
        .update()
        .await
        .unwrap();
    app.get("/admin/contents")
        .cookie(REMEMBER, remembered(&login))
        .await
        .assert_status(403);
}

#[laravel::test]
async fn sesi_panel_diperpanjang_sampai_7_hari_sejak_login(app: Application) {
    let admin = user_with_role("admin").await;
    let open = async |login: i64, seen: i64| {
        let mut session = internal_session();
        session["internal_login_at"] = json!(now() - login);
        session["internal_last_seen"] = json!(now() - seen);
        app.get("/admin/contents").acting_as(&admin).with_session(session).await
    };
    open(3 * 86_400, 3_600).await.assert_ok();
    open(8 * 86_400, 60).await.assert_status(401);
}

#[laravel::test]
async fn login_kembali_ke_halaman_asal(app: Application) {
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-654").verified_email("asal@example.com"),
    );
    let start = app.get("/auth/google/redirect?kembali=/catalog/3").await;
    app.get("/auth/google/callback")
        .with_cookies_from(&start)
        .await
        .assert_redirect_to("/catalog/3");
}
