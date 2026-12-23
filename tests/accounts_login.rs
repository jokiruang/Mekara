use laravel::auth::social::{self, Provider};
use laravel::testing::prelude::*;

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
        .assert_redirect_to("/dashboard");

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
