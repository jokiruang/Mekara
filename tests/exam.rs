mod support;

use app::backend::accounts::infrastructure::models::User;
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::Value;
use support::{grant, internal_session, ready_content, student, user_with_role};

async fn post(app: &Application, user: &User, device: &str, path: String, body: Value) -> Value {
    let response = app
        .post(path.as_str())
        .json(body)
        .acting_as(user)
        .with_session(json!({ "exam_device": device }))
        .await;
    response.assert_ok();
    response.json()
}

async fn room(app: &Application, user: &User, device: &str, id: u64) -> Value {
    let response = app
        .get(format!("/api/attempts/{id}").as_str())
        .acting_as(user)
        .with_session(json!({ "exam_device": device }))
        .await;
    response.assert_ok();
    response.json()
}

fn answer(question: &Value, value: &str, revision: i64) -> Value {
    json!({ "answers": [{ "question_id": question, "answer": value, "flagged": false, "revision": revision }] })
}

#[laravel::test]
async fn ujian_subtes_dari_mulai_sampai_koreksi_kunci(app: Application) {
    let user = student().await;
    let content = ready_content("subtes", &["pu"]).await;
    let start = json!({ "content_id": content });
    app.post("/api/attempts")
        .json(start.clone())
        .acting_as(&user)
        .await
        .assert_status(403);

    grant(user.id, content).await;
    let id = post(&app, &user, "laptop", "/api/attempts".into(), start.clone()).await["id"]
        .as_u64()
        .unwrap();
    let state = room(&app, &user, "laptop", id).await;
    let raw = state.to_string();
    assert!(
        !raw.contains("RAHASIA") && !raw.contains("is_correct"),
        "kunci bocor: {raw}"
    );
    let (question, section) = (&state["questions"][0]["id"], &state["sections"][0]["id"]);

    // Halaman lain diarahkan kembali ke ujian, dan pembahasan belum bisa dibuka.
    app.get("/my-tryouts")
        .acting_as(&user)
        .await
        .assert_redirect_to(format!("/exam/{id}"));

    let answers = format!("/api/attempts/{id}/answers");
    post(&app, &user, "laptop", answers.clone(), answer(question, "B", 2)).await;
    // Simpanan lama yang terlambat dan perangkat lain tidak boleh menimpa.
    post(&app, &user, "laptop", answers.clone(), answer(question, "A", 1)).await;
    let from_phone = post(&app, &user, "hp", answers.clone(), answer(question, "A", 9)).await;
    assert_eq!(from_phone["ok"], false);
    assert_eq!(room(&app, &user, "laptop", id).await["answers"][0]["answer"], "B");
    assert_eq!(room(&app, &user, "hp", id).await["owned"], false);

    let finish = format!("/api/attempts/{id}/sections/{section}/finish");
    assert_eq!(post(&app, &user, "hp", finish.clone(), json!({})).await["ok"], false);
    assert_eq!(post(&app, &user, "laptop", finish, json!({})).await["ok"], true);
    app.assert_database_has("attempts", json!({ "id": id, "correct_count": 1, "valid_count": 1 }))
        .await;
    app.get(format!("/results/{id}/review").as_str())
        .acting_as(&user)
        .await
        .assert_ok();
    app.get(format!("/results/{id}").as_str())
        .acting_as(&student().await)
        .await
        .assert_status(404);

    let material = format!("/my-tryouts/{content}/material");
    let file = app.get(material.as_str()).acting_as(&user).await;
    file.assert_ok();
    file.assert_header("content-type", "application/pdf");
    assert!(file.bytes().starts_with(b"%PDF"));
    app.get(material.as_str())
        .acting_as(&student().await)
        .await
        .assert_status(403);

    let admin = user_with_role("admin").await;
    let corrected = app
        .post(format!("/admin/api/questions/{question}/correct-key").as_str())
        .json(json!({ "key": "A", "reason": "Kunci tertukar" }))
        .acting_as(&admin)
        .with_session(internal_session())
        .await;
    assert_eq!(corrected.json()["ok"], true);
    app::backend::exam::http::tidy().await.unwrap();
    app.assert_database_has(
        "attempts",
        json!({ "id": id, "correct_count": 0, "needs_regrade": false }),
    )
    .await;
}

#[laravel::test]
async fn waktu_habis_ditutup_otomatis_dan_jawaban_terlambat_ditolak(app: Application) {
    let user = student().await;
    let content = ready_content("subtes", &["pu"]).await;
    grant(user.id, content).await;
    let id = post(
        &app,
        &user,
        "a",
        "/api/attempts".into(),
        json!({ "content_id": content }),
    )
    .await["id"]
        .as_u64()
        .unwrap();
    let question = room(&app, &user, "a", id).await["questions"][0]["id"].clone();
    db::query!("UPDATE attempt_sections SET deadline_at = now() - interval '1 minute' WHERE attempt_id = {id}")
        .update()
        .await
        .unwrap();
    post(
        &app,
        &user,
        "a",
        format!("/api/attempts/{id}/answers"),
        answer(&question, "B", 1),
    )
    .await;
    app::backend::exam::http::tidy().await.unwrap();
    app.assert_database_has(
        "attempts",
        json!({ "id": id, "status": "finished", "correct_count": 0, "auto_submitted": true }),
    )
    .await;
}

#[laravel::test]
async fn kuota_lima_percobaan_dan_kunci_antar_tryout(app: Application) {
    let user = student().await;
    let (latihan, other) = (
        ready_content("latihan", &["pu", "pm"]).await,
        ready_content("subtes", &["pu"]).await,
    );
    grant(user.id, latihan).await;
    grant(user.id, other).await;

    let id = post(
        &app,
        &user,
        "a",
        "/api/attempts".into(),
        json!({ "content_id": latihan }),
    )
    .await["id"]
        .as_u64()
        .unwrap();
    let sections = room(&app, &user, "a", id).await["sections"].clone();
    let section = |i: usize, action: &str| format!("/api/attempts/{id}/sections/{}/{action}", sections[i]["id"]);
    assert_eq!(post(&app, &user, "a", section(1, "open"), json!({})).await["ok"], true);
    assert_eq!(post(&app, &user, "a", section(0, "open"), json!({})).await["ok"], false);

    // Subtes latihan sedang berjalan, jadi tryout lain tidak bisa dimulai. Setelah selesai, bisa.
    let start_other = || post(&app, &user, "a", "/api/attempts".into(), json!({ "content_id": other }));
    assert_eq!(start_other().await["ok"], false);
    post(&app, &user, "a", section(1, "finish"), json!({})).await;

    for _ in 0..5 {
        let started = start_other().await;
        assert_eq!(started["ok"], true);
        let attempt = started["id"].as_u64().unwrap();
        let only = room(&app, &user, "a", attempt).await["sections"][0]["id"].clone();
        post(
            &app,
            &user,
            "a",
            format!("/api/attempts/{attempt}/sections/{only}/finish"),
            json!({}),
        )
        .await;
    }
    assert_eq!(start_other().await["ok"], false);
    app.get("/performance").acting_as(&user).await.assert_ok();
    app.get("/my-tryouts").acting_as(&user).await.assert_ok();
}
