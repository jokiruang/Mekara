use laravel::auth::{Auth, Authenticated};
use laravel::http::{Next, middleware};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::modules::accounts::application::{ManageMembers, Profile};
use crate::modules::accounts::infrastructure::PgMemberRepository;
use crate::modules::accounts::infrastructure::models::User;
use crate::shared::db::atomic;
use crate::shared::http::{ApiResult, body, respond};

#[derive(Deserialize)]
struct OnboardingInput {
    name: String,
    school: String,
    domicile: String,
    source: String,
    #[serde(default)]
    note: String,
}

#[derive(Deserialize)]
struct ProfileInput {
    name: String,
    school: String,
    domicile: String,
}

/// Akun internal tidak memakai halaman siswa, dan siswa baru wajib melengkapi profil dulu.
#[middleware]
pub async fn require_student(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(401);
    };
    if user.status != "active" {
        auth.logout_current_device().await?;
        laravel::abort!(403, "Akunmu sedang dinonaktifkan. Hubungi Service Center.");
    }
    if user.role != "user" {
        return Ok(Redirect::to("/admin").into_response());
    }
    let path = request.path().to_string();
    let finishing_profile = matches!(path.as_str(), "/onboarding" | "/api/onboarding" | "/logout");
    if user.onboarded_at.is_none() && !finishing_profile {
        laravel::abort_if(path.starts_with("/api/"), 403)?;
        return Ok(Redirect::to("/onboarding").into_response());
    }
    Ok(next.run(request).await)
}

pub async fn onboarding(Authenticated(user): Authenticated<User>) -> Response {
    if user.onboarded_at.is_some() {
        return Redirect::to("/dashboard").into_response();
    }
    let name = user.name.clone();
    inertia::render("Onboarding/Index", props! { name }).into_response()
}

pub async fn save_onboarding(
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Json<ApiResult>> {
    let input: OnboardingInput = body(&request)?;
    let profile = Profile {
        name: &input.name,
        school: &input.school,
        domicile: &input.domicile,
    };
    let members = ManageMembers::new(&PgMemberRepository);
    respond(
        atomic(members.onboard(user.id, &profile, &input.source, &input.note))
            .await
            .map(|()| ApiResult::ok(user.id)),
    )
}

pub async fn profile(Authenticated(user): Authenticated<User>) -> Page {
    let profile = json!({
        "name": user.name, "email": user.email, "school": user.school, "domicile": user.domicile,
        "referral_source": user.referral_source,
    });
    inertia::render("Profile/Index", props! { profile })
}

pub async fn save_profile(
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Json<ApiResult>> {
    let input: ProfileInput = body(&request)?;
    let profile = Profile {
        name: &input.name,
        school: &input.school,
        domicile: &input.domicile,
    };
    respond(
        ManageMembers::new(&PgMemberRepository)
            .update_profile(user.id, &profile)
            .await
            .map(|()| ApiResult::ok(user.id)),
    )
}

pub async fn support() -> Page {
    inertia::render("Support/Index", props! {})
}

pub async fn coming_soon() -> Page {
    inertia::render("ComingSoon", props! {})
}

pub async fn info(Params(topic): Params<String>) -> laravel::Result<Page> {
    laravel::abort_unless(matches!(topic.as_str(), "tentang" | "syarat" | "privasi"), 404)?;
    Ok(inertia::render("Info/Show", props! { topic }))
}
