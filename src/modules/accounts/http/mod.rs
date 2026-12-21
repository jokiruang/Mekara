mod google_login;
mod home;
pub mod middleware;

use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::MiddlewareGroup;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::modules::accounts::domain::Role;
use middleware::require_role;

fn internal(role: Role) -> MiddlewareGroup {
    MiddlewareGroup::new().with(Authenticate).with(require_role(role))
}

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/auth/{provider}/redirect", google_login::redirect);
        route
            .get("/auth/{provider}/callback", google_login::callback)
            .middleware(Throttle::per_minute(10));
    });

    route.get("/home", home::show).middleware(Authenticate);

    route.prefix("/admin").middleware(internal(Role::Admin)).group(|route| {
        route.get("/", home::admin);
        route
            .get("/superadmin", home::superadmin)
            .middleware(require_role(Role::SuperAdmin));
    });
}

pub(crate) fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
