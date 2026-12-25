use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::prelude::*;

use super::home;

use crate::backend::accounts::application::{AccountsError, GoogleProfile, LoginWithGoogle};
use crate::backend::accounts::infrastructure::models::User;
use crate::backend::accounts::infrastructure::{PgInvitationRepository, PgUserRepository};
use crate::backend::audit::domain::{Action, ActivityEntry, Actor};
use crate::backend::audit::http::{context_from, record};

#[laravel::query]
pub struct RedirectQuery {
    #[default]
    kembali: String,
}

pub async fn redirect(
    Params(provider): Params<Provider>,
    Query(query): Query<RedirectQuery>,
    request: Request,
) -> laravel::Result<Redirect> {
    // Mekara hanya memakai Google.
    laravel::abort_unless(provider == Provider::GOOGLE, 404)?;
    if is_local_path(&query.kembali) {
        // Kunci yang dibaca `Redirect::intended`.
        request.session()?.put("url.intended", query.kembali);
    }
    social::provider(provider)
        .with([("prompt", "select_account")])
        .redirect()
}

pub async fn callback(
    Params(provider): Params<Provider>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(provider == Provider::GOOGLE, 404)?;

    let profile = social::user(provider).await?;

    if let Some(user) = auth.user().await? {
        let confirmed = super::reauth::finish(&auth, &request, &user, &profile.id).await?;
        return Ok(confirmed.unwrap_or_else(|| Redirect::to("/home")));
    }

    let input = GoogleProfile {
        google_id: profile.id.clone(),
        verified_email: profile.verified_email().map(str::to_string),
        name: profile.name.clone(),
    };

    // `input` berpindah ke use case, jadi konteks dan email disimpan dulu.
    let ctx = context_from(&request);
    let email = input.verified_email.clone();

    let login = LoginWithGoogle::new(&PgUserRepository, &PgInvitationRepository);

    let user = match login.execute(input).await {
        Ok(user) => user,
        Err(AccountsError::Repository(message)) => {
            tracing::error!(%message, "login Google gagal di repository");
            laravel::abort!(500);
        }
        Err(error) => {
            tracing::warn!(%error, "login Google ditolak");
            let mut entry = ActivityEntry::new(Action::new("auth.login_denied").expect("format aksi tetap"))
                .from_request(ctx)
                .with("alasan", error.to_string());
            if let Some(email) = email {
                entry = entry.with("email", email);
            }
            if let Err(err) = record(entry).await {
                tracing::error!(error = %err, "gagal mencatat login ditolak");
            }
            laravel::abort!(403);
        }
    };

    let Some(model) = User::find(user.id).await? else {
        laravel::abort!(500);
    };

    // Masuk lagi otomatis setelah sesinya habis, sampai batas `remember_for` di `app.rs`.
    auth.login(&model).remember(true).await?;

    if user.role.is_internal() {
        let session = request.session()?;
        let now = super::unix_now();
        session.put("internal_login_at", now);
        session.put("internal_last_seen", now);
        session.put(super::CONFIRMED_AT, now);

        let entry = ActivityEntry::new(Action::new("auth.login").expect("format aksi tetap"))
            .by(Actor {
                id: user.id,
                email: user.email.clone(),
                role: user.role.as_str().to_string(),
            })
            .from_request(ctx);
        if let Err(err) = record(entry).await {
            tracing::error!(error = %err, "gagal mencatat login");
        }
        Ok(Redirect::to("/admin"))
    } else {
        Ok(Redirect::intended(home::show, ()))
    }
}

/// Hanya path di situs ini, supaya tautan login tidak bisa dipakai mengarahkan ke situs lain.
fn is_local_path(path: &str) -> bool {
    path.starts_with('/') && !path.starts_with("//") && !path.contains(['\\', '\n', '\r'])
}

#[cfg(test)]
mod tests {
    use super::is_local_path;

    #[test]
    fn hanya_kembali_ke_situs_sendiri() {
        assert!(is_local_path("/catalog/3"));
        for path in ["", "//jahat.com", "https://jahat.com", "/\\jahat.com"] {
            assert!(!is_local_path(path), "{path}");
        }
    }
}
