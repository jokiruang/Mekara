mod google_login;
mod home;
pub mod middleware;
mod superadmin;

use laravel::auth::{Auth, Authenticate, RedirectIfAuthenticated};
use laravel::http::MiddlewareGroup;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::modules::accounts::domain::Role;
use crate::modules::accounts::infrastructure::models::User;
use crate::modules::content;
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

        route.get("/api/contents", content::http::index);
        route.post("/api/contents", content::http::store);
        route.get("/api/contents/{id}", content::http::show);
        route.post("/api/contents/{id}", content::http::save);
        route.post("/api/contents/{id}/ready", content::http::ready);
        route.post("/api/contents/{id}/archive", content::http::archive);
        route.post("/api/contents/{id}/duplicate", content::http::duplicate);
    });

    route
        .prefix("/admin/superadmin")
        .middleware(internal(Role::SuperAdmin))
        .group(|route| {
            route.get("/", home::superadmin);
            route.get("/api/invitations", superadmin::invitations);
            route.post("/api/invitations", superadmin::invite);
            route.post("/api/invitations/{id}/revoke", superadmin::revoke);
            route.get("/api/maintenance", superadmin::maintenance);
            route.post("/api/maintenance", superadmin::update_maintenance);
        });
}

pub(crate) fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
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
