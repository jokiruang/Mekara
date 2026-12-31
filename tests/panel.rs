mod support;

use app::backend::accounts::infrastructure::models::User;
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;
use laravel::{db, storage};
use serde_json::Value;
use support::{grant, internal_session, product, ready_content, student, user_with_role};

async fn send(app: &Application, user: &User, path: String, body: Value) -> Value {
    let response = app
        .post(path.as_str())
        .json(body)
        .acting_as(user)
        .with_session(internal_session())
        .await;
    response.assert_ok();
    response.json()
}

#[laravel::test]
async fn semua_halaman_panel_terbuka_sesuai_role(app: Application) {
    let (superadmin, admin, siswa) = (
        user_with_role("SuperAdmin").await,
        user_with_role("admin").await,
        student().await,
    );
    product(7000, &[ready_content("latihan", &["pu"]).await]).await;
    let shared = ["contents", "claims", "access", "reports", "activity-logs"].map(|p| format!("/admin/{p}"));
    let restricted = [
        "",
        "/business",
        "/marketing?period=30d",
        "/marketing",
        "/products",
        "/products/create",
        "/transactions",
        "/users",
        "/admins",
        "/settings",
    ]
    .map(|p| format!("/admin/superadmin{p}"));
    for path in shared.iter().chain(&restricted) {
        let open = async |user: &User| {
            app.get(path.as_str())
                .acting_as(user)
                .with_session(internal_session())
                .await
        };
        open(&superadmin).await.assert_ok();
        open(&siswa).await.assert_status(403);
        let expected = if restricted.contains(path) { 403 } else { 200 };
        open(&admin).await.assert_status(expected);
    }
    for path in ["/", "/catalog", "/info/tentang", "/login"] {
        app.get(path).await.assert_ok();
    }
}

#[laravel::test]
async fn satu_konten_hanya_untuk_satu_produk(app: Application) {
    let superadmin = user_with_role("SuperAdmin").await;
    let content = ready_content("latihan", &["pu"]).await;
    let input = json!({
        "name": "Practice 1", "kind": "single", "series": "practice", "price_idr": 7000, "summary": "",
        "description": "", "banner_path": null, "content_ids": [content],
    });
    let base = "/admin/superadmin/api/products";
    let first = send(&app, &superadmin, base.into(), input.clone()).await;
    assert_eq!(first["ok"], true, "{first}");
    let id = &first["id"];
    assert_eq!(send(&app, &superadmin, base.into(), input).await["ok"], false);
    assert_eq!(
        send(&app, &superadmin, format!("{base}/{id}/publish"), json!({})).await["ok"],
        true
    );
    app.get(format!("/catalog/{id}").as_str()).await.assert_ok();
    let copy = send(&app, &superadmin, format!("{base}/{id}/duplicate"), json!({})).await;
    assert_eq!(copy["ok"], true);
    let publish_empty = send(&app, &superadmin, format!("{base}/{}/publish", copy["id"]), json!({})).await;
    assert_eq!(publish_empty["ok"], false);
}

#[laravel::test]
async fn klaim_disetujui_sekali_dan_admin_tidak_bisa_mencabut_klaim(app: Application) {
    let (admin, siswa) = (user_with_role("admin").await, student().await);
    let content = ready_content("latihan", &["pu"]).await;
    let product = product(0, &[content]).await;
    let (user_id, contents) = (siswa.id, json!([content]));
    let claim = db::query!(
        "INSERT INTO free_trial_claims (code, user_id, product_id, product_name, content_ids)
         VALUES ('CLM-1', {user_id}, {product}, 'Paket', {contents}) RETURNING id"
    )
    .scalar::<u64>()
    .await
    .unwrap()
    .unwrap();
    let approve = format!("/admin/api/claims/{claim}/approve");
    assert_eq!(send(&app, &admin, approve.clone(), json!({})).await["ok"], true);
    assert_eq!(send(&app, &admin, approve, json!({})).await["ok"], false);
    let grants = db::query!("SELECT count(*) FROM entitlements")
        .scalar::<i64>()
        .await
        .unwrap();
    assert_eq!(grants, Some(1));

    let entitlement = db::query!("SELECT id FROM entitlements")
        .scalar::<u64>()
        .await
        .unwrap()
        .unwrap();
    let revoke = format!("/admin/api/access/{entitlement}/revoke");
    let body = json!({ "reason": "Uji" });
    assert_eq!(send(&app, &admin, revoke.clone(), body.clone()).await["ok"], false);
    let superadmin = user_with_role("SuperAdmin").await;
    assert_eq!(send(&app, &superadmin, revoke, body).await["ok"], true);
}

#[laravel::test]
async fn siswa_mengirim_enam_bukti_klaim(app: Application) {
    let _storage = storage::fake("local").unwrap();
    let (admin, siswa) = (user_with_role("admin").await, student().await);
    let product = product(0, &[ready_content("latihan", &["pu"]).await]).await;
    let mut request = app.post(format!("/api/claims/{product}").as_str());
    for kind in ["community", "ig_follow", "group_1", "group_2", "group_3", "ig_story"] {
        let png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        request = request.attach(kind, Attachment::from_data(png, "bukti.png"));
    }
    let response = request.acting_as(&siswa).with_session(internal_session()).await;
    response.assert_ok();
    assert_eq!(response.json()["ok"], true);

    let kinds = db::query!("SELECT string_agg(kind, ',' ORDER BY kind) FROM claim_proofs")
        .scalar::<String>()
        .await
        .unwrap();
    assert_eq!(
        kinds.as_deref(),
        Some("community,group_1,group_2,group_3,ig_follow,ig_story")
    );
    app.get("/admin/claims")
        .acting_as(&admin)
        .with_session(internal_session())
        .await
        .assert_ok()
        .assert_see("Bukti join Mekara Community");
}

#[laravel::test]
async fn akun_dan_undangan(app: Application) {
    let superadmin = user_with_role("SuperAdmin").await;
    let siswa = student().await;
    let base = "/admin/superadmin/api";
    let myself = send(
        &app,
        &superadmin,
        format!("{base}/admins/{}/status", superadmin.id),
        json!({ "status": "inactive", "reason": "Uji" }),
    )
    .await;
    assert_eq!(myself["ok"], false);

    let invite = json!({ "email": "baru@example.com", "phone": "0812", "reason": "Tim akademik" });
    assert_eq!(
        send(&app, &superadmin, format!("{base}/invitations"), invite.clone()).await["ok"],
        true
    );
    assert_eq!(
        send(&app, &superadmin, format!("{base}/invitations"), invite).await["ok"],
        false
    );

    let suspended = send(
        &app,
        &superadmin,
        format!("{base}/users/{}/status", siswa.id),
        json!({ "status": "suspended", "reason": "Berbagi akun" }),
    )
    .await;
    assert_eq!(suspended["ok"], true);
    let fresh = User::find(siswa.id).await.unwrap().unwrap();
    app.get("/my-tryouts").acting_as(&fresh).await.assert_status(403);

    app.get(format!("{base}/users/{}", siswa.id).as_str())
        .acting_as(&superadmin)
        .with_session(internal_session())
        .await
        .assert_ok();
}

#[laravel::test]
async fn hapus_siswa_hanya_kalau_belum_punya_riwayat(app: Application) {
    let superadmin = user_with_role("SuperAdmin").await;
    let admin = user_with_role("admin").await;
    let path = |id: u64| format!("/admin/superadmin/api/users/{id}/delete");
    let reason = json!({ "reason": "Terlanjur login sebelum diundang" });

    let baru = student().await;
    assert_eq!(
        send(&app, &superadmin, path(baru.id), json!({ "reason": "" })).await["ok"],
        false
    );
    app.post(path(baru.id).as_str())
        .json(reason.clone())
        .acting_as(&admin)
        .with_session(internal_session())
        .await
        .assert_status(403);
    assert_eq!(send(&app, &superadmin, path(baru.id), reason.clone()).await["ok"], true);
    assert!(User::find(baru.id).await.unwrap().is_none());
    let invite = json!({ "email": baru.email, "phone": "", "reason": "Tim akademik" });
    let invited = send(&app, &superadmin, "/admin/superadmin/api/invitations".into(), invite).await;
    assert_eq!(invited["ok"], true);

    let aktif = student().await;
    grant(aktif.id, ready_content("latihan", &["pu"]).await).await;
    assert_eq!(
        send(&app, &superadmin, path(aktif.id), reason.clone()).await["ok"],
        false
    );
    assert!(User::find(aktif.id).await.unwrap().is_some());

    app.post(path(admin.id).as_str())
        .json(reason)
        .acting_as(&superadmin)
        .with_session(internal_session())
        .await;
    assert!(User::find(admin.id).await.unwrap().is_some());
}

#[laravel::test]
async fn export_butuh_alasan_dan_hanya_sekali_unduh(app: Application) {
    let superadmin = user_with_role("SuperAdmin").await;
    student().await;
    let request = |reason: &str| json!({ "kind": "users", "format": "csv", "reason": reason, "filters": {} });
    let path = "/admin/superadmin/api/exports";
    assert_eq!(send(&app, &superadmin, path.into(), request("")).await["ok"], false);
    let response = app
        .post(path)
        .json(request("Laporan bulanan"))
        .acting_as(&superadmin)
        .with_session(internal_session())
        .await;
    let url = response.json()["data"]["url"].as_str().unwrap().to_string();
    let file = app
        .get(url.as_str())
        .acting_as(&superadmin)
        .with_cookies_from(&response)
        .await;
    file.assert_ok();
    app.get(url.as_str())
        .acting_as(&superadmin)
        .with_cookies_from(&response)
        .await
        .assert_status(404);
    app.assert_database_has(
        "activity_logs",
        json!({ "action": "data.export", "reason": "Laporan bulanan" }),
    )
    .await;
}

#[laravel::test]
async fn siswa_baru_wajib_onboarding(app: Application) {
    let user = User::factory().create().await.unwrap();
    app.get("/my-tryouts")
        .acting_as(&user)
        .await
        .assert_redirect_to("/onboarding");
    let body = json!({ "name": "Siswa", "school": "SMA 1", "domicile": "Malang", "source": "threads" });
    let saved = app.post("/api/onboarding").json(body).acting_as(&user).await;
    assert_eq!(saved.json()["ok"], true);
    app.assert_database_has("users", json!({ "id": user.id, "referral_source": "threads" }))
        .await;
}

#[laravel::test]
async fn superadmin_bisa_diturunkan_dari_server_kecuali_yang_terakhir(app: Application) {
    let (first, second) = (user_with_role("SuperAdmin").await, user_with_role("SuperAdmin").await);

    app.command(&format!("accounts:make-user {}", first.email))
        .await
        .assert_successful();
    app.assert_database_has("users", json!({ "id": first.id, "role": "user" }))
        .await;
    app.assert_database_has("activity_logs", json!({ "action": "admin.demote" }))
        .await;
    let demoted = User::find(first.id).await.unwrap().unwrap();
    app.get("/admin")
        .acting_as(&demoted)
        .with_session(internal_session())
        .await
        .assert_status(403);

    for email in [&second.email, &first.email, "tidak-ada@example.com"] {
        app.command(&format!("accounts:make-user {email}"))
            .await
            .assert_failed();
    }
    app.assert_database_has("users", json!({ "id": second.id, "role": "SuperAdmin" }))
        .await;

    app.command(&format!("accounts:make-superadmin {}", first.email))
        .await
        .assert_successful();
    app.assert_database_has("users", json!({ "id": first.id, "role": "SuperAdmin" }))
        .await;
}
