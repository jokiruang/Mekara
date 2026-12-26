mod google_login;
mod home;
mod logout;
mod middleware;
mod operator;
mod reauth;
mod student;
mod superadmin;

use laravel::auth::{Auth, Authenticate, RedirectIfAuthenticated};
use laravel::head::{Head, Robots};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::backend::accounts::infrastructure::models::User;
pub use middleware::{require_role, resume_internal_session};
pub use operator::{CONFIRMED_AT, Operator, write_log};
pub use student::require_student;

pub fn login_routes(route: &mut Router) {
    route
        .get("/login", home::login)
        .middleware(RedirectIfAuthenticated)
        .with_head(Head::new().title("Masuk").robots([Robots::NoIndex, Robots::Follow]));
    route
        .get("/auth/{provider}/redirect", google_login::redirect)
        .middleware(RedirectIfAuthenticated);
    // Di luar RedirectIfAuthenticated karena konfirmasi ulang (G7) juga kembali ke sini.
    route
        .get("/auth/{provider}/callback", google_login::callback)
        // Dihitung per IP, dan satu sekolah biasanya memakai satu IP.
        .middleware(Throttle::per_minute(120).bucket("login"));
    route.get("/home", home::show).middleware(Authenticate);
}

pub fn student_routes(route: &mut Router) {
    route
        .get("/onboarding", student::onboarding)
        .with_head(Head::new().title("Lengkapi Profil"));
    route.post("/api/onboarding", student::save_onboarding);
    route
        .get("/profile", student::profile)
        .with_head(Head::new().title("Profil Saya"));
    route.post("/api/profile", student::save_profile);
    route.post("/logout", logout::logout);
}

pub fn admin_routes(route: &mut Router) {
    route.get("/", home::admin);
    route
        .get("/reauth", reauth::start)
        .middleware(Throttle::per_minute(10).bucket("login"));
    route.post("/logout", logout::logout);
}

pub fn superadmin_routes(route: &mut Router) {
    route
        .get("/users", superadmin::users)
        .with_head(Head::new().title("User Management"));
    route.get("/api/users/{id}", superadmin::user);
    route.post("/api/users/{id}/status", superadmin::user_status);
    route.post("/api/users/{id}/delete", superadmin::delete_user);
    route
        .get("/admins", superadmin::admins)
        .with_head(Head::new().title("Admin Management"));
    route.post("/api/admins/{id}/status", superadmin::admin_status);
    route.post("/api/invitations", superadmin::invite);
    route.post("/api/invitations/{id}/revoke", superadmin::revoke);
}

pub(crate) fn unix_now() -> i64 {
    laravel::now().timestamp().as_second()
}

pub async fn current_actor(auth: &Auth<User>) -> laravel::Result<crate::backend::audit::domain::Actor> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(401);
    };
    Ok(crate::backend::audit::domain::Actor {
        id: user.id,
        email: user.email.clone(),
        role: user.role.clone(),
    })
}
