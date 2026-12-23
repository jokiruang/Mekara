mod google_login;
mod home;
mod logut;
pub mod middleware;
mod operator;
mod reauth;
mod student;
mod superadmin;

use laravel::auth::{Auth, Authenticate, RedirectIfAuthenticated};
use laravel::http::MiddlewareGroup;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::modules::accounts::domain::Role;
use crate::modules::accounts::infrastructure::models::User;
use crate::modules::exam::http::return_to_exam;
use crate::modules::{access, analytics, audit, billing, catalog, content, exam, reports};
use middleware::require_role;
pub use operator::{CONFIRMED_AT, Operator, write_log};
use student::require_student;

fn internal(role: Role) -> MiddlewareGroup {
    MiddlewareGroup::new()
        .with(Authenticate)
        .with(Throttle::per_minute(180).bucket("admin"))
        .with(require_role(role))
}

pub fn routes(route: &mut Router) {
    route.get("/login", home::login).middleware(RedirectIfAuthenticated);
    route
        .get("/auth/{provider}/redirect", google_login::redirect)
        .middleware(RedirectIfAuthenticated);
    // Di luar RedirectIfAuthenticated karena konfirmasi ulang (G7) juga kembali ke sini.
    route
        .get("/auth/{provider}/callback", google_login::callback)
        // Dihitung per IP, dan satu sekolah biasanya memakai satu IP.
        .middleware(Throttle::per_minute(120).bucket("login"));
    route.get("/home", home::show).middleware(Authenticate);

    route.middleware(return_to_exam).group(|route| {
        catalog::http::public_routes(route);
        route.get("/support", student::support);
        route.get("/info/{topic}", student::info);
        route.get("/coming-soon", student::coming_soon);
    });

    let student = MiddlewareGroup::new()
        .with(Authenticate)
        .with(require_student)
        .with(return_to_exam);
    route.middleware(student).group(|route| {
        route.get("/onboarding", student::onboarding);
        route.post("/api/onboarding", student::save_onboarding);
        route.get("/profile", student::profile);
        route.post("/api/profile", student::save_profile);
        route.post("/logout", logut::logout);
        exam::http::routes(route);
        catalog::http::student_routes(route);
        billing::http::student_routes(route);
        access::http::student_routes(route);
        reports::http::student_routes(route);
    });

    billing::http::webhook_routes(route);

    route.prefix("/admin").middleware(internal(Role::Admin)).group(|route| {
        route.get("/", home::admin);
        route
            .get("/reauth", reauth::start)
            .middleware(Throttle::per_minute(10).bucket("login"));
        content::http::routes(route);
        access::http::routes(route);
        reports::http::admin_routes(route);
        route.get("/activity-logs", audit::http::index);
        route.post("/logout", logut::logout);
    });

    route
        .prefix("/admin/superadmin")
        .middleware(internal(Role::SuperAdmin))
        .group(|route| {
            analytics::http::routes(route);
            catalog::http::routes(route);
            billing::http::admin_routes(route);
            route.get("/users", superadmin::users);
            route.get("/api/users/{id}", superadmin::user);
            route.post("/api/users/{id}/status", superadmin::user_status);
            route.get("/admins", superadmin::admins);
            route.post("/api/admins/{id}/status", superadmin::admin_status);
            route.post("/api/invitations", superadmin::invite);
            route.post("/api/invitations/{id}/revoke", superadmin::revoke);
            route.get("/settings", superadmin::settings);
            route.post("/api/maintenance", superadmin::update_maintenance);
            route.post("/api/coming-soon", superadmin::update_coming_soon);
        });
}

pub(crate) fn unix_now() -> i64 {
    laravel::now().timestamp().as_second()
}

pub async fn current_actor(auth: &Auth<User>) -> laravel::Result<crate::modules::audit::domain::Actor> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(401);
    };
    Ok(crate::modules::audit::domain::Actor {
        id: user.id,
        email: user.email.clone(),
        role: user.role.clone(),
    })
}
