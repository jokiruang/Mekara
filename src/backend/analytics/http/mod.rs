mod export;

use laravel::head::Head;
use laravel::http::middleware::Throttle;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::backend::analytics::application::AnalyticsService;
use crate::backend::analytics::domain::Period;
use crate::backend::analytics::infrastructure::PgAnalyticsRepository;
use crate::shared::http::or_abort;

/// Dipasang di dalam grup `/admin/superadmin`.
pub fn routes(route: &mut Router) {
    route.get("/", dashboard).with_head(Head::new().title("Dashboard"));
    route
        .get("/business", business)
        .with_head(Head::new().title("Business Analytics"));
    route
        .get("/marketing", marketing)
        .with_head(Head::new().title("Marketing Analytics"));
    route
        .post("/api/exports", export::request)
        .middleware(Throttle::per_minute(5).bucket("export"));
    route.get("/api/exports/{token}", export::download);
}

#[laravel::query]
pub struct PeriodQuery {
    #[default]
    period: String,
}

fn service() -> AnalyticsService<'static, PgAnalyticsRepository> {
    AnalyticsService::new(&PgAnalyticsRepository)
}

async fn dashboard() -> laravel::Result<Page> {
    let data = or_abort(service().dashboard().await)?;
    Ok(inertia::render("Admin/Analytics/Dashboard", props! { data }))
}

async fn business(Query(query): Query<PeriodQuery>) -> laravel::Result<Page> {
    let period = Period::parse(&query.period);
    let data = or_abort(service().business(period).await)?;
    let period = period.as_str();
    Ok(inertia::render("Admin/Analytics/Business", props! { data, period }))
}

async fn marketing(Query(query): Query<PeriodQuery>) -> laravel::Result<Page> {
    let period = Period::parse(&query.period);
    let data = or_abort(service().marketing(period).await)?;
    let period = period.as_str();
    Ok(inertia::render("Admin/Analytics/Marketing", props! { data, period }))
}
