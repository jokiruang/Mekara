use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::modules::accounts::infrastructure::models::User;

#[laravel::auth::page(login)]
pub async fn login() -> Page {
    inertia::render("Auth/Login", props! {})
}

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> Redirect {
    Redirect::to(if user.role == "user" { "/dashboard" } else { "/admin" })
}

/// Halaman pertama setelah login: Superadmin ke dashboard, Admin ke Bank Soal.
pub async fn admin(Authenticated(user): Authenticated<User>) -> Redirect {
    Redirect::to(if user.role == "SuperAdmin" {
        "/admin/superadmin"
    } else {
        "/admin/contents"
    })
}
