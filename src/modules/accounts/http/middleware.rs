use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};

use crate::modules::accounts::domain::{self, Role};
use crate::modules::accounts::infrastructure::models::User;

#[middleware]
pub async fn require_role(auth: Auth<User>, request: Request, next: Next, required: Role) -> laravel::Result<Response> {
    let Some(model) = auth.user().await? else {
        laravel::abort!(401);
    };

    let Ok(user) = domain::User::try_from(&model) else {
        laravel::abort!(403);
    };

    if !user.can_login() {
        auth.logout_current_device().await?;
        laravel::abort!(403);
    }

    laravel::abort_unless(user.can_access(required), 403)?;

    Ok(next.run(request).await)
}
