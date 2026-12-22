use laravel::http::{Next, Request, Response, middleware};

use crate::modules::settings::application::CheckMaintenance;
use crate::modules::settings::infrastructure::PgSettingsRepository;

#[middleware]
pub async fn block_during_maintenance(request: Request, next: Next) -> laravel::Result<Response> {
    match CheckMaintenance::new(&PgSettingsRepository)
        .blocks(request.path())
        .await
    {
        Ok(true) => laravel::abort!(503),
        Ok(false) => {}
        Err(err) => tracing::error!(error = %err, "gagal membaca status maintenance"),
    }

    Ok(next.run(request).await)
}
