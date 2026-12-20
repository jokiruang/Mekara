use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::prelude::*;

use crate::modules::accounts::application::{AccountsError, GoogleProfile, LoginWithGoogle};
use crate::modules::accounts::infrastructure::models::User;
use crate::modules::accounts::infrastructure::{PgInvitationRepository, PgUserRepository};

pub async fn redirect(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    // Mekara hanya memakai Google.
    laravel::abort_unless(provider == Provider::GOOGLE, 404)?;
    social::redirect(provider)
}

pub async fn callback(Params(provider): Params<Provider>, auth: Auth<User>) -> laravel::Result<Redirect> {
    laravel::abort_unless(provider == Provider::GOOGLE, 404)?;

    let profile = social::user(provider).await?;

    let input = GoogleProfile {
        google_id: profile.id.clone(),
        verified_email: profile.verified_email().map(str::to_string),
        name: profile.name.clone(),
    };

    let login = LoginWithGoogle::new(&PgUserRepository, &PgInvitationRepository);

    let user = match login.execute(input).await {
        Ok(user) => user,
        Err(AccountsError::Repository(message)) => {
            tracing::error!(%message, "login Google gagal di repository");
            laravel::abort!(500);
        }
        Err(error) => {
            tracing::warn!(%error, "login Google ditolak");
            laravel::abort!(403);
        }
    };

    let Some(model) = User::find(user.id).await? else {
        laravel::abort!(500);
    };

    // G6: tanpa remember me.
    auth.login(&model).await?;

    if user.role.is_internal() {
        Ok(Redirect::to("/admin"))
    } else {
        Ok(Redirect::to("/home"))
    }
}
