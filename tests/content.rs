mod support;

use laravel::http::client::Attachment;
use laravel::testing::prelude::*;
use laravel::{db, storage};
use support::{grant, internal_session, product, ready_content, student, user_with_role};

fn draft() -> serde_json::Value {
    json!({
        "title": "PU 1", "category": "subtes", "internal_note": "", "transition_seconds": 0,
        "sections": [{ "id": null, "subtest": "pu", "question_target": 1, "duration_minutes": 10 }],
    })
}

fn question(body: &str) -> serde_json::Value {
    json!({
        "kind": "pg", "topic": "", "difficulty": "mudah", "stimulus": "", "image_path": null, "body": body,
        "explanation": "karena", "quick_trick": "",
        "options": [
            { "label": "A", "body": "1", "is_correct": false },
            { "label": "B", "body": "2", "is_correct": true },
        ],
        "statements": [], "numeric_answer": "", "numeric_tolerance": "0",
    })
}

async fn section_id() -> u64 {
    db::query!("SELECT max(id) FROM content_sections")
        .scalar::<u64>()
        .await
        .unwrap()
        .unwrap()
}

#[laravel::test]
async fn draft_ready_lalu_revisi_tidak_mengubah_versi_lama(app: Application) {
    let admin = user_with_role("admin").await;
    let post = async |path: String, body: serde_json::Value| -> serde_json::Value {
        let response = app
            .post(path.as_str())
            .json(body)
            .acting_as(&admin)
            .with_session(internal_session())
            .await;
        response.assert_ok();
        response.json()
    };

    let created = post("/admin/api/contents".into(), draft()).await;
    let id = created["id"].as_u64().unwrap();
    let base = format!("/admin/api/contents/{id}");

    let empty = post(format!("{base}/ready"), json!({})).await;
    assert_eq!(empty["ok"], false);

    let section = section_id().await;
    let saved = post(
        format!("{base}/questions"),
        json!({ "section_id": section, "id": null, "question": question("1 + 1?") }),
    )
    .await;
    assert_eq!(saved["data"]["complete"], true);
    assert_eq!(post(format!("{base}/ready"), json!({})).await["ok"], true);

    let frozen = post(
        format!("{base}/questions"),
        json!({ "section_id": section, "id": saved["id"], "question": question("diubah") }),
    )
    .await;
    assert_eq!(frozen["ok"], false);

    assert_eq!(post(format!("{base}/revise"), json!({})).await["ok"], true);
    let new_section = section_id().await;
    assert_ne!(section, new_section);
    post(
        format!("{base}/questions"),
        json!({ "section_id": new_section, "id": null, "question": question("soal kedua") }),
    )
    .await;
    let old: i64 = db::query!("SELECT count(*) FROM questions WHERE section_id = {section}")
        .scalar()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(old, 1);

    app.get("/admin/contents?q=pu&category=subtes")
        .acting_as(&admin)
        .with_session(internal_session())
        .await
        .assert_ok();
    app.get(format!("/admin/contents/{id}/questions"))
        .acting_as(&admin)
        .with_session(internal_session())
        .await
        .assert_ok();
}

#[laravel::test]
async fn konten_dihapus_kecuali_sudah_dipakai_siswa(app: Application) {
    let admin = user_with_role("admin").await;
    let siswa = student().await;
    let bulk = async |ids: &[u64]| -> serde_json::Value {
        let response = app
            .post("/admin/api/contents/bulk")
            .json(json!({ "ids": ids, "reason": "bersih-bersih" }))
            .acting_as(&admin)
            .with_session(internal_session())
            .await;
        response.json()
    };
    let (unused, unsold, on_sale, owned) = (
        ready_content("latihan", &["pu"]).await,
        ready_content("latihan", &["pu"]).await,
        ready_content("latihan", &["pu"]).await,
        ready_content("latihan", &["pu"]).await,
    );
    let withdrawn = product(7000, &[unsold]).await;
    product(7000, &[on_sale]).await;
    db::query!("UPDATE products SET status = 'unpublished' WHERE id = {withdrawn}")
        .update()
        .await
        .unwrap();
    grant(siswa.id, owned).await;

    let body = bulk(&[unused, unsold, on_sale, owned]).await;
    assert_eq!(body["ok"], true, "{body}");
    for id in [unused, unsold] {
        app.assert_database_missing("contents", json!({ "id": id })).await;
        app.assert_database_has(
            "activity_logs",
            json!({ "action": "content.delete", "subject_id": id.to_string() }),
        )
        .await;
    }
    for id in [on_sale, owned] {
        app.assert_database_has("contents", json!({ "id": id, "status": "archived" }))
            .await;
    }
    // Arsip yang masih dimiliki siswa tidak berpura-pura terhapus.
    assert_eq!(bulk(&[owned]).await["ok"], false);
}

#[laravel::test]
async fn arsip_bisa_dibatalkan(app: Application) {
    let superadmin = user_with_role("SuperAdmin").await;
    let content = ready_content("latihan", &["pu"]).await;
    let product = product(7000, &[content]).await;
    let post = async |path: String| -> bool {
        let response = app
            .post(path.as_str())
            .json(json!({}))
            .acting_as(&superadmin)
            .with_session(internal_session())
            .await;
        let body: serde_json::Value = response.json();
        body["ok"] == true
    };
    for (base, table, id, restored) in [
        ("/admin/api/contents", "contents", content, "ready"),
        ("/admin/superadmin/api/products", "products", product, "unpublished"),
    ] {
        assert!(!post(format!("{base}/{id}/unarchive")).await);
        assert!(post(format!("{base}/{id}/archive")).await);
        assert!(post(format!("{base}/{id}/unarchive")).await);
        app.assert_database_has(table, json!({ "id": id, "status": restored }))
            .await;
    }
}

#[laravel::test]
async fn import_zip_memasang_gambar_ke_soal(app: Application) {
    let _storage = storage::fake("local").unwrap();
    let admin = user_with_role("admin").await;
    let created = app
        .post("/admin/api/contents")
        .json(json!({
            "title": "TO", "category": "latihan", "internal_note": "", "transition_seconds": 0,
            "sections": [
                { "id": null, "subtest": "pu", "question_target": 3, "duration_minutes": 10 },
                { "id": null, "subtest": "pk", "question_target": 1, "duration_minutes": 10 },
                { "id": null, "subtest": "lip", "question_target": 1, "duration_minutes": 10 },
            ],
        }))
        .acting_as(&admin)
        .with_session(internal_session())
        .await;
    let id = created.json()["id"].as_u64().unwrap();
    let template = app
        .get("/admin/api/imports/template-zip")
        .acting_as(&admin)
        .with_session(internal_session())
        .await;
    let preview = app
        .post(format!("/admin/api/contents/{id}/imports").as_str())
        .attach("file", Attachment::from_data(template.bytes().to_vec(), "soal.zip"))
        .acting_as(&admin)
        .with_session(internal_session())
        .await;
    let preview: serde_json::Value = preview.json();
    assert_eq!(preview["data"]["valid"], 5, "{preview}");
    assert_eq!(preview["data"]["images"], 1);
    let batch = &preview["data"]["batch_id"];
    app.post(format!("/admin/api/imports/{batch}/confirm").as_str())
        .json(json!({}))
        .acting_as(&admin)
        .with_session(internal_session())
        .await
        .assert_ok();
    let attached = db::query!("SELECT count(*) FROM questions q JOIN media m ON m.path = q.image_path")
        .scalar::<i64>()
        .await
        .unwrap();
    assert_eq!(attached, Some(1));
}

#[laravel::test]
async fn siswa_tidak_bisa_membuka_bank_soal(app: Application) {
    let user = user_with_role("user").await;
    app.get("/admin/contents").acting_as(&user).await.assert_status(403);
}

#[laravel::test]
async fn soal_lip_wajib_berdomain_dan_subtes_lain_tidak(app: Application) {
    let admin = user_with_role("admin").await;
    let post = async |path: String, body: serde_json::Value| -> serde_json::Value {
        let response = app
            .post(path.as_str())
            .json(body)
            .acting_as(&admin)
            .with_session(internal_session())
            .await;
        response.assert_ok();
        response.json()
    };
    let section = |subtest: &str, saintek: serde_json::Value| json!({ "id": null, "subtest": subtest, "question_target": 2, "duration_minutes": 10, "saintek_target": saintek });
    let content = |sections: Vec<serde_json::Value>| {
        json!({
            "title": "Paket LIP", "category": "latihan", "internal_note": "", "transition_seconds": 0,
            "sections": sections,
        })
    };
    let create = |sections| post("/admin/api/contents".into(), content(sections));
    assert_eq!(create(vec![section("lbi", json!(null))]).await["ok"], false);
    assert_eq!(create(vec![section("lip", json!(3))]).await["ok"], false);
    assert_eq!(create(vec![section("pu", json!(1))]).await["ok"], false);

    let id = create(vec![section("lip", json!(1)), section("pu", json!(null))]).await["id"]
        .as_u64()
        .unwrap();
    let pu = section_id().await;
    let lip = pu - 1;
    let base = format!("/admin/api/contents/{id}");
    let save = |section: u64, domain: serde_json::Value| {
        let mut question = question("soal");
        question["domain"] = domain;
        post(
            format!("{base}/questions"),
            json!({ "section_id": section, "id": null, "question": question }),
        )
    };
    for invalid in [json!(null), json!(""), json!("campuran")] {
        assert_eq!(save(lip, invalid).await["ok"], false);
    }
    assert_eq!(save(lip, json!("saintek")).await["data"]["complete"], true);
    let second = save(lip, json!("saintek")).await["id"].as_u64().unwrap();
    for _ in 0..2 {
        let stale = save(pu, json!("soshum")).await["id"].as_u64().unwrap();
        app.assert_database_has("questions", json!({ "id": stale, "domain": null }))
            .await;
    }

    // Campurannya diatur 1 Saintek dan 1 Soshum, sedangkan isinya masih 2 Saintek.
    assert_eq!(post(format!("{base}/ready"), json!({})).await["ok"], false);
    let mut fixed = question("soal");
    fixed["domain"] = json!("soshum");
    post(
        format!("{base}/questions"),
        json!({ "section_id": lip, "id": second, "question": fixed }),
    )
    .await;
    assert_eq!(post(format!("{base}/ready"), json!({})).await["ok"], true);

    // Revisi menyalin domain dan pengaturan campurannya.
    assert_eq!(post(format!("{base}/revise"), json!({})).await["ok"], true);
    assert_eq!(post(format!("{base}/ready"), json!({})).await["ok"], true);

    ready_content("latihan", &["pu"]).await;
    for (query, count) in [
        ("domain=saintek", 1),
        ("domain=soshum&category=latihan", 1),
        ("domain=saintek&category=simulasi", 0),
        ("domain=saintek&page=2", 0),
        ("category=latihan", 2),
    ] {
        app.get(format!("/admin/contents?{query}").as_str())
            .acting_as(&admin)
            .with_session(internal_session())
            .await
            .assert_inertia()
            .has_count("contents.items", count);
    }
}

#[laravel::test]
async fn revisi_lbi_harus_diganti_lip_dan_ditinjau_dulu(app: Application) {
    let admin = user_with_role("admin").await;
    let content = ready_content("subtes", &["lbi"]).await;
    let old = section_id().await;
    let base = format!("/admin/api/contents/{content}");
    let post = async |path: String, body: serde_json::Value| -> bool {
        let response = app
            .post(path.as_str())
            .json(body)
            .acting_as(&admin)
            .with_session(internal_session())
            .await;
        response.assert_ok();
        let body: serde_json::Value = response.json();
        body["ok"] == true
    };
    assert!(post(format!("{base}/revise"), json!({})).await);
    let new = section_id().await;
    assert!(!post(format!("{base}/ready"), json!({})).await);

    let info = |subtest: &str| {
        json!({
            "title": "Literasi", "category": "subtes", "internal_note": "", "transition_seconds": 0,
            "sections": [{ "id": new, "subtest": subtest, "question_target": 1, "duration_minutes": 10 }],
        })
    };
    assert!(!post(base.clone(), info("pm")).await);
    assert!(post(base.clone(), info("lip")).await);
    // Soalnya belum ditinjau, jadi belum punya domain.
    assert!(!post(format!("{base}/ready"), json!({})).await);

    let id = db::query!("SELECT id FROM questions WHERE section_id = {new}")
        .scalar::<u64>()
        .await
        .unwrap();
    let mut reviewed = question("soal");
    reviewed["domain"] = json!("soshum");
    assert!(
        post(
            format!("{base}/questions"),
            json!({ "section_id": new, "id": id, "question": reviewed })
        )
        .await
    );
    assert!(post(format!("{base}/ready"), json!({})).await);
    // Versi yang pernah dikerjakan siswa tetap LBI.
    app.assert_database_has("content_sections", json!({ "id": old, "subtest_type": "lbi" }))
        .await;
}
