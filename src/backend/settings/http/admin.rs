use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Deserialize;

use crate::backend::accounts::http::Operator;
use crate::backend::accounts::infrastructure::models::User;
use crate::backend::settings::application::SettingsRepository;
use crate::backend::settings::domain::Closure;
use crate::backend::settings::infrastructure::PgSettingsRepository;
use crate::shared::AppError;
use crate::shared::http::{ApiResult, body, or_abort};

#[derive(Deserialize)]
struct ClosureInput {
    enable: bool,
    reason: String,
}

pub async fn settings() -> laravel::Result<Page> {
    let mode = or_abort(PgSettingsRepository.get_site_mode().await.map_err(AppError::system))?;
    Ok(inertia::render(
        "Admin/Settings/Index",
        props! { maintenance => mode.maintenance, coming_soon => mode.coming_soon },
    ))
}

pub async fn update_maintenance(auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    update_closure(&auth, &request, Closure::Maintenance).await
}

pub async fn update_coming_soon(auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    update_closure(&auth, &request, Closure::ComingSoon).await
}

async fn update_closure(auth: &Auth<User>, request: &Request, closure: Closure) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(auth, request).await?;
    let ClosureInput { enable, reason } = body(request)?;
    let action = match (closure, enable) {
        (Closure::Maintenance, true) => "maintenance.enable",
        (Closure::Maintenance, false) => "maintenance.disable",
        (Closure::ComingSoon, true) => "coming_soon.enable",
        (Closure::ComingSoon, false) => "coming_soon.disable",
    };
    let entry = operator.entry(action).on("site_settings", 1).because(&reason);
    operator
        .run(entry, async {
            PgSettingsRepository
                .set_closure(closure, enable, operator.actor.id)
                .await
                .map_err(AppError::system)?;
            Ok(ApiResult::ok(1))
        })
        .await
}
