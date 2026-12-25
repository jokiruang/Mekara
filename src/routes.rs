use laravel::auth::Authenticate;
use laravel::head::{Head, Robots};
use laravel::http::MiddlewareGroup;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::backend::accounts::domain::Role;
use crate::backend::accounts::http::{require_role, require_student};
use crate::backend::exam::http::return_to_exam;
use crate::backend::{access, accounts, analytics, audit, billing, catalog, content, exam, reports, settings};
use crate::seo;

/// Setiap modul mendaftarkan rutenya sendiri. Di sini hanya diatur siapa yang boleh masuk.
pub fn routes(route: &mut Router) {
    accounts::http::login_routes(route);
    billing::http::webhook_routes(route);
    route.get("/robots.txt", seo::robots);
    route.get("/sitemap.xml", seo::sitemap);

    route.middleware(return_to_exam).group(|route| {
        catalog::http::public_routes(route);
        settings::http::public_routes(route);
    });

    let private = Head::new().robots([Robots::NoIndex, Robots::NoFollow]);
    route.middleware(student()).with_head(private.clone()).group(|route| {
        accounts::http::student_routes(route);
        exam::http::routes(route);
        catalog::http::student_routes(route);
        billing::http::student_routes(route);
        access::http::student_routes(route);
        reports::http::student_routes(route);
    });

    route
        .prefix("/admin")
        .middleware(internal(Role::Admin))
        .with_head(private.clone())
        .group(|route| {
            accounts::http::admin_routes(route);
            content::http::routes(route);
            access::http::routes(route);
            reports::http::admin_routes(route);
            audit::http::routes(route);
        });

    route
        .prefix("/admin/superadmin")
        .middleware(internal(Role::SuperAdmin))
        .with_head(private)
        .group(|route| {
            accounts::http::superadmin_routes(route);
            analytics::http::routes(route);
            catalog::http::routes(route);
            billing::http::admin_routes(route);
            settings::http::superadmin_routes(route);
        });

    route.fallback(async || laravel::abort(404));
}

fn student() -> MiddlewareGroup {
    MiddlewareGroup::new()
        .with(Authenticate)
        .with(require_student)
        .with(return_to_exam)
}

fn internal(role: Role) -> MiddlewareGroup {
    MiddlewareGroup::new()
        .with(Authenticate)
        .with(Throttle::per_minute(180).bucket("admin"))
        .with(require_role(role))
}
