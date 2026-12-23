mod support;

use laravel::db;
use laravel::testing::prelude::*;
use support::{internal_session, user_with_role};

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
async fn bulk_menghapus_draft_dan_mengarsipkan_yang_siap(app: Application) {
    let admin = user_with_role("admin").await;
    let mut ids = vec![];
    for _ in 0..2 {
        let response = app
            .post("/admin/api/contents")
            .json(draft())
            .acting_as(&admin)
            .with_session(internal_session())
            .await;
        let body: serde_json::Value = response.json();
        ids.push(body["id"].as_u64().unwrap());
    }
    let ready = ids[1];
    db::query!("UPDATE contents SET status = 'ready', current_version_id = draft_version_id, draft_version_id = NULL WHERE id = {ready}")
        .update()
        .await
        .unwrap();

    let response = app
        .post("/admin/api/contents/bulk")
        .json(json!({ "ids": ids, "reason": "bersih-bersih" }))
        .acting_as(&admin)
        .with_session(internal_session())
        .await;
    let body: serde_json::Value = response.json();
    assert_eq!(body["ok"], true, "{body}");
    app.assert_database_missing("contents", json!({ "id": ids[0] })).await;
    app.assert_database_has("contents", json!({ "id": ready, "status": "archived" }))
        .await;
    app.assert_database_has(
        "activity_logs",
        json!({ "action": "content.delete", "subject_id": ids[0].to_string() }),
    )
    .await;
}

#[laravel::test]
async fn siswa_tidak_bisa_membuka_bank_soal(app: Application) {
    let user = user_with_role("user").await;
    app.get("/admin/contents").acting_as(&user).await.assert_status(403);
}
