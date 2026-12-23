use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::prelude::*;

use super::{CONFIRMED_AT, Operator, unix_now, write_log};
use crate::backend::accounts::infrastructure::models::User;
use crate::shared::http::or_abort;

const RETURN_TO: &str = "internal_reauth_to";

#[laravel::query]
pub struct ReauthQuery {
    #[default]
    kembali: String,
}

/// Hanya path panel di situs ini, supaya tautan ini tidak bisa dipakai mengarahkan ke situs lain.
fn panel_path(path: &str) -> &str {
    let safe = (path == "/admin" || path.starts_with("/admin/")) && !path.contains(['\\', '\n', '\r']);
    if safe { path } else { "/admin" }
}

pub async fn start(Query(query): Query<ReauthQuery>, request: Request) -> laravel::Result<Redirect> {
    request
        .session()?
        .put(RETURN_TO, panel_path(&query.kembali).to_string());
    social::provider(Provider::GOOGLE)
        .with([("prompt", "select_account")])
        .redirect()
}

/// Selesaikan konfirmasi G7. `None` berarti ini bukan alur konfirmasi.
pub async fn finish(
    auth: &Auth<User>,
    request: &Request,
    user: &User,
    google_id: &str,
) -> laravel::Result<Option<Redirect>> {
    let Some(path) = request.session()?.pull::<String>(RETURN_TO) else {
        return Ok(None);
    };
    let operator = Operator::from(auth, request).await?;
    if user.provider_id.as_deref() != Some(google_id) {
        or_abort(write_log(operator.entry("auth.reauth_denied")).await)?;
        laravel::abort!(403, "Gunakan akun Google yang sama dengan akun panel ini.");
    }
    request.session()?.put(CONFIRMED_AT, unix_now());
    or_abort(write_log(operator.entry("auth.reauth")).await)?;
    Ok(Some(Redirect::to(path)))
}

#[cfg(test)]
mod tests {
    use super::panel_path;

    #[test]
    fn hanya_kembali_ke_panel() {
        assert_eq!(
            panel_path("/admin/superadmin/users?page=2"),
            "/admin/superadmin/users?page=2"
        );
        for bad in ["https://jahat.test", "//jahat.test", "/adminx", "", "/admin/\\jahat"] {
            assert_eq!(panel_path(bad), "/admin", "{bad}");
        }
    }
}
