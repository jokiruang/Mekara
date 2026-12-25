mod support;

use laravel::testing::prelude::*;
use support::{internal_session, user_with_role};

async fn turn_on() {
    laravel::db::query!("UPDATE site_settings SET maintenance_on = true")
        .statement()
        .await
        .unwrap();
}

#[laravel::test]
async fn pengunjung_melihat_halaman_maintenance(app: Application) {
    turn_on().await;
    for path in ["/", "/catalog", "/halaman-ngawur"] {
        app.get(path)
            .await
            .assert_status(503)
            .assert_inertia()
            .component("Maintenance");
    }
}

#[laravel::test]
async fn api_menerima_pesan_maintenance_sebagai_json(app: Application) {
    turn_on().await;
    app.post("/api/attempts")
        .header("accept", "application/json")
        .await
        .assert_status(503)
        .assert_json(
            serde_json::json!({ "message": "Mekara sedang dalam pemeliharaan. Coba lagi beberapa saat lagi, ya." }),
        );
}

#[laravel::test]
async fn admin_tetap_bisa_login_saat_maintenance(app: Application) {
    turn_on().await;
    app.get("/login").await.assert_ok();
}

#[laravel::test]
async fn alamat_yang_tidak_ada_menampilkan_halaman_404(app: Application) {
    app.get("/halaman-ngawur")
        .await
        .assert_status(404)
        .assert_inertia()
        .component("Error")
        .equals("error.status", 404);
}

#[laravel::test]
async fn halaman_pengembangan_terbuka(app: Application) {
    app.get("/coming-soon")
        .await
        .assert_ok()
        .assert_inertia()
        .component("ComingSoon");
}

#[laravel::test]
async fn superadmin_menyalakan_lalu_mematikan_penutupan(app: Application) {
    let superadmin = user_with_role("SuperAdmin").await;
    for (path, page) in [("maintenance", "Maintenance"), ("coming-soon", "ComingSoon")] {
        let toggle = async |enable: bool, reason: &str| -> serde_json::Value {
            let response = app
                .post(format!("/admin/superadmin/api/{path}").as_str())
                .json(serde_json::json!({ "enable": enable, "reason": reason }))
                .acting_as(&superadmin)
                .with_session(internal_session())
                .await;
            response.assert_ok();
            response.json()
        };

        toggle(true, " ").await;
        app.get("/").await.assert_ok();

        toggle(true, "Persiapan rilis").await;
        app.get("/").await.assert_status(503).assert_inertia().component(page);

        toggle(false, "Sudah siap").await;
        app.get("/").await.assert_ok();
    }
    let logged = laravel::db::query!(
        "SELECT count(*) FROM activity_logs WHERE action LIKE 'coming_soon.%' OR action LIKE 'maintenance.%'"
    )
    .scalar::<i64>()
    .await
    .unwrap();
    assert_eq!(logged, Some(4));
}

#[laravel::test]
async fn admin_biasa_tidak_bisa_menutup_situs(app: Application) {
    let admin = user_with_role("admin").await;
    for path in ["maintenance", "coming-soon"] {
        app.post(format!("/admin/superadmin/api/{path}").as_str())
            .json(serde_json::json!({ "enable": true, "reason": "Coba" }))
            .acting_as(&admin)
            .with_session(internal_session())
            .await
            .assert_forbidden();
    }
    app.get("/").await.assert_ok();
}

#[laravel::test]
async fn coming_soon_tidak_membuka_halaman_bermenu(app: Application) {
    laravel::db::query!("UPDATE site_settings SET coming_soon_on = true")
        .statement()
        .await
        .unwrap();
    for path in ["/", "/catalog", "/support", "/info/syarat"] {
        app.get(path)
            .await
            .assert_status(503)
            .assert_inertia()
            .component("ComingSoon");
    }
    app.get("/info/tentang")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Info/Show")
        .equals("closed", true);
    app.get("/robots.txt").await.assert_ok();
}
