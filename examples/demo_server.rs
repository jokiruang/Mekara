//! Server lokal berisi data contoh, untuk melihat tampilan dan load test. Tidak ikut ke binary produksi.
//!
//! Hanya mau jalan di database yang namanya berakhiran `_demo`:
//! `DATABASE_URL=postgres://.../mekara_demo cargo run --example demo_server -- serve --port 8100`
//! Isi datanya dengan `psql "$DATABASE_URL" -f examples/demo_seed.sql` setelah migrasi.
//! Login: buka `/demo/login/student`, `/demo/login/admin`, `/demo/login/SuperAdmin`, atau `/demo/login/{angka}`.

use std::process::ExitCode;

use app::backend::accounts::infrastructure::models::User;
use laravel::auth::Auth;
use laravel::db;
use laravel::prelude::*;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    app::configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/demo/login/{who}", login);
            });
        })
        .run()
}

async fn guard() -> laravel::Result<()> {
    let name = db::query!("SELECT current_database()::text").scalar::<String>().await?;
    laravel::abort_unless(name.is_some_and(|name| name.ends_with("_demo")), 404)
}

async fn login(Params(who): Params<String>, auth: Auth<User>, request: Request) -> laravel::Result<Redirect> {
    guard().await?;
    let email = format!("{}@demo.test", who.to_lowercase());
    let id = db::query!("SELECT id FROM users WHERE email = {email}")
        .scalar::<u64>()
        .await?
        .or_abort(404)?;
    let user = User::find(id).await?.or_abort(404)?;
    auth.login(&user).await?;
    let now = laravel::now().timestamp().as_second();
    let session = request.session()?;
    for key in ["internal_login_at", "internal_last_seen", "internal_confirmed_at"] {
        session.put(key, now);
    }
    Ok(Redirect::to("/home"))
}
