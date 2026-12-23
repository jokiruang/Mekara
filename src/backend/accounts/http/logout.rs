use laravel::auth::Auth;
use laravel::inertia::Inertia;
use laravel::prelude::*;

use super::current_actor;
use crate::backend::accounts::infrastructure::models::User;
use crate::backend::audit::domain::{Action, ActivityEntry};
use crate::backend::audit::http::{context_from, record};

pub async fn logout(auth: Auth<User>, inertia: Inertia, request: Request) -> laravel::Result<Redirect> {
    let actor = current_actor(&auth).await?;
    if actor.role != "user" {
        let entry = ActivityEntry::new(Action::new("auth.logout").expect("format aksi tetap"))
            .by(actor)
            .from_request(context_from(&request));
        if let Err(err) = record(entry).await {
            tracing::error!(error = %err, "gagal mencatat logout");
        }
    }

    auth.logout_current_device().await?;
    inertia.clear_history();

    Ok(Redirect::to("/"))
}
