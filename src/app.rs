use laravel::foundation::ApplicationBuilder;
use laravel::{Application, model};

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
            auth.session::<model::Users<User>>();
        })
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
                    .append(block_while_closed);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
