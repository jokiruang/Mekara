use laravel::foundation::ApplicationBuilder;
use laravel::time::ToSpan;
use laravel::{Application, model};

use crate::backend::accounts::http::resume_internal_session;
use crate::backend::accounts::infrastructure::models::User;
use crate::backend::settings::http::block_while_closed;
use crate::config::services::Proxies;
use crate::inertia::HandleInertiaRequests;
use crate::routes::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>().remember_for(7.days());
        })
        .with_head(crate::seo::configure)
        .with_routing(|routing, _| {
            routing.web(routes).health("/up");
        })
        .with_middleware(|middleware, config| {
            let proxies = config.section::<Proxies>();
            middleware.trust_proxies(
                proxies
                    .trusted
                    .split(',')
                    .map(str::trim)
                    .filter(|proxy| !proxy.is_empty()),
            );
            middleware.web(|web| {
                web.append(laravel::inertia::middleware(HandleInertiaRequests))
                    // Sebelum mode situs, karena halaman tutup pun bisa memicu login dari cookie.
                    .append(resume_internal_session)
                    .append(block_while_closed);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
