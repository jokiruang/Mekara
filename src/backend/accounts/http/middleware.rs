use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};

use crate::backend::accounts::domain::{self, Role, SessionCheck, check_internal_session};
use crate::backend::accounts::infrastructure::models::User;
use crate::backend::audit::domain::{Action, ActivityEntry, Actor};
use crate::backend::audit::http::{context_from, record};

#[middleware]
pub async fn require_role(auth: Auth<User>, request: Request, next: Next, required: Role) -> laravel::Result<Response> {
    let Some(model) = auth.user().await? else {
        laravel::abort!(401);
    };

    let Ok(user) = domain::User::try_from(&model) else {
        laravel::abort!(403);
    };

    if !user.can_login() {
        let entry = ActivityEntry::new(Action::new("auth.forced_logout").expect("format aksi tetap"))
            .by(Actor {
                id: user.id,
                email: user.email.clone(),
                role: user.role.as_str().to_string(),
            })
            .from_request(context_from(&request))
            .with("status", user.status.as_str());
        if let Err(err) = record(entry).await {
            tracing::error!(error = %err, "gagal mencatat logout paksa");
        }
        auth.logout_current_device().await?;
        laravel::abort!(403);
    }

    laravel::abort_unless(user.can_access(required), 403)?;

    let check = {
        let session = request.session()?;
        let now = super::unix_now();
        let check = check_internal_session(session.get("internal_login_at"), session.get("internal_last_seen"), now);

        if check == SessionCheck::Active {
            session.put("internal_last_seen", now);
        }
        check
    };

    if check != SessionCheck::Active {
        let entry = ActivityEntry::new(Action::new("auth.session_expired").expect("format aksi tetap"))
            .by(Actor {
                id: user.id,
                email: user.email.clone(),
                role: user.role.as_str().to_string(),
            })
            .from_request(context_from(&request))
            .with("alasan", check.reason());

        if let Err(err) = record(entry).await {
            tracing::error!(error = %err, "gagal mencatat sesi kedaluwarsa");
        }

        auth.logout_current_device().await?;
        laravel::abort!(401);
    }

    Ok(next.run(request).await)
}
