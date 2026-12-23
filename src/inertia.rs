use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::backend::access::application::ClaimRepository;
use crate::backend::access::infrastructure::PgClaimRepository;
use crate::config::services::Support;
use crate::shared::http::or_abort;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<crate::backend::accounts::infrastructure::models::User> = request.user().await?;
        let in_panel = request.path().starts_with("/admin") && user.as_ref().is_some_and(|u| u.role != "user");
        let pending_claims = if in_panel {
            or_abort(PgClaimRepository.pending_count().await)?
        } else {
            0
        };
        let user = user.map(|u| serde_json::json!({ "name": u.name, "email": u.email, "role": u.role }));

        Ok(props! {
            name => laravel::config().app.name.clone(),
            pending_claims => pending_claims,
            whatsapp => laravel::config().section::<Support>().whatsapp.clone(),
            auth => serde_json::json!({ "user": user }),
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
