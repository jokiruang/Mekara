#![allow(dead_code)]

use app::backend::accounts::http::CONFIRMED_AT;
use app::backend::accounts::infrastructure::models::User;
use laravel::model::update;
use laravel::testing::prelude::*;

pub async fn user_with_role(role: &str) -> User {
    let mut user = User::factory().create().await.unwrap();
    update!(user { role: role }).await.unwrap();
    user
}

pub fn now() -> i64 {
    laravel::now().timestamp().as_second()
}

/// Sesi internal yang baru saja login Google.
pub fn internal_session() -> serde_json::Value {
    json!({ "internal_login_at": now(), "internal_last_seen": now(), (CONFIRMED_AT): now() })
}

/// Siswa yang sudah onboarding.
pub async fn student() -> User {
    let mut user = User::factory().create().await.unwrap();
    update!(user {
        onboarded_at: Some(laravel::now())
    })
    .await
    .unwrap();
    user
}

/// Konten Siap dengan `sections` subtes berisi satu soal pilihan ganda (kunci B). Mengembalikan id konten.
pub async fn ready_content(category: &str, sections: &[&str]) -> u64 {
    use laravel::db;
    let (kind, mode) = match category {
        "subtes" => ("subtest", None),
        mode => ("tryout", Some(mode)),
    };
    let code = laravel::str::random(12);
    let id = db::query!(
        "INSERT INTO contents (title, kind, mode, status, code) VALUES ({code}, {kind}, {mode}, 'ready', {code}) RETURNING id"
    )
    .scalar::<u64>()
    .await
    .unwrap()
    .unwrap();
    let version = db::query!(
        "INSERT INTO content_versions (content_id, version_no, transition_seconds, frozen_at) VALUES ({id}, 1, 0, now()) RETURNING id"
    )
    .scalar::<u64>()
    .await
    .unwrap()
    .unwrap();
    db::query!("UPDATE contents SET current_version_id = {version} WHERE id = {id}")
        .update()
        .await
        .unwrap();
    for (position, subtest) in sections.iter().copied().enumerate() {
        let position = position as i32;
        let section = db::query!(
            "INSERT INTO content_sections (version_id, subtest_type, position, duration_minutes)
             VALUES ({version}, {subtest}, {position}, 10) RETURNING id"
        )
        .scalar::<u64>()
        .await
        .unwrap()
        .unwrap();
        let question = db::query!(
            "INSERT INTO questions (section_id, position, kind, body, explanation)
             VALUES ({section}, 0, 'pg', 'soal', 'RAHASIA') RETURNING id"
        )
        .scalar::<u64>()
        .await
        .unwrap()
        .unwrap();
        for (label, correct) in [("A", false), ("B", true)] {
            db::query!(
                "INSERT INTO question_options (question_id, label, body, is_correct) VALUES ({question}, {label}, 'x', {correct})"
            )
            .insert()
            .await
            .unwrap();
        }
    }
    id
}

pub async fn product(price_idr: i64, contents: &[u64]) -> u64 {
    use laravel::db;
    let code = laravel::str::random(12);
    let kind = if contents.len() == 1 { "single" } else { "bundle" };
    let id = db::query!(
        "INSERT INTO products (code, name, kind, series, price_idr, status, created_by)
         VALUES ({code}, 'Paket', {kind}, 'practice', {price_idr}, 'published', (SELECT max(id) FROM users)) RETURNING id"
    )
    .scalar::<u64>()
    .await
    .unwrap()
    .unwrap();
    for (position, content) in contents.iter().copied().enumerate() {
        let position = position as i32;
        db::query!("INSERT INTO product_items (product_id, content_id, position) VALUES ({id}, {content}, {position})")
            .insert()
            .await
            .unwrap();
    }
    id
}

pub async fn grant(user: u64, content: u64) {
    laravel::db::query!(
        "INSERT INTO entitlements (user_id, content_id, source_type) VALUES ({user}, {content}, 'manual')"
    )
    .insert()
    .await
    .unwrap();
}
