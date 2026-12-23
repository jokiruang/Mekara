use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::config::services::Proxies;
use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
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
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(crate::modules::settings::http::block_while_closed)
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
