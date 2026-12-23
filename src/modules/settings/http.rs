use laravel::http::{Next, Request, Response, StatusCode, middleware};
use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::modules::settings::application::CheckSiteMode;
use crate::modules::settings::domain::Closure;
use crate::modules::settings::infrastructure::PgSettingsRepository;

/// Dipasang setelah middleware Inertia, karena halamannya dirender lewat Inertia.
#[middleware]
pub async fn block_while_closed(request: Request, next: Next) -> laravel::Result<Response> {
    let closure = CheckSiteMode::new(&PgSettingsRepository)
        .closure_for(request.path())
        .await
        .unwrap_or_else(|err| {
            tracing::error!(error = %err, "gagal membaca mode situs");
            None
        });

    let Some(closure) = closure else {
        return Ok(next.run(request).await);
    };
    if request.expects_json() {
        let body = Json(serde_json::json!({ "message": closure.message() }));
        return Ok((StatusCode::SERVICE_UNAVAILABLE, body).into_response());
    }
    let component = match closure {
        Closure::Maintenance => "Maintenance",
        Closure::ComingSoon => "ComingSoon",
    };
    Ok(inertia::render(component, props! {})
        .with_status(StatusCode::SERVICE_UNAVAILABLE)
        .into_response())
}
