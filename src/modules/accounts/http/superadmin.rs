use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use super::{Operator, current_actor};
use crate::models::User;
use crate::modules::accounts::application::{
    AccountsError, ManageInvitations, ManageMembers, MemberFilter, MemberRepository, StudentDetail,
};
use crate::modules::accounts::domain::AccountStatus;
use crate::modules::accounts::infrastructure::{PgInvitationRepository, PgMemberRepository, PgUserRepository};
use crate::modules::settings::application::SettingsRepository;
use crate::modules::settings::domain::Closure;
use crate::modules::settings::infrastructure::PgSettingsRepository;
use crate::shared::http::{ApiResult, body, or_abort};
use crate::shared::{AppError, PER_PAGE};

#[laravel::query]
pub struct MemberQuery {
    #[default]
    q: String,
    #[default]
    source: String,
    #[default]
    status: String,
    #[default = 1]
    page: u32,
}

#[derive(Deserialize)]
struct InviteInput {
    email: String,
    #[serde(default)]
    phone: String,
    reason: String,
}

#[derive(Deserialize)]
struct ReasonInput {
    reason: String,
}

#[derive(Deserialize)]
struct StatusInput {
    status: String,
    reason: String,
}

#[derive(Deserialize)]
struct ClosureInput {
    enable: bool,
    reason: String,
}

impl From<AccountsError> for AppError {
    fn from(error: AccountsError) -> Self {
        match error {
            AccountsError::Repository(message) => Self::System(message),
            other => Self::invalid(other.to_string()),
        }
    }
}

fn parse_status(value: &str) -> Result<AccountStatus, AppError> {
    value
        .parse()
        .map_err(|_| AppError::invalid("Status akun tidak dikenal."))
}

pub async fn users(Query(query): Query<MemberQuery>) -> laravel::Result<Page> {
    let filters = json!({ "q": query.q, "source": query.source, "status": query.status });
    let filter = MemberFilter {
        q: query.q,
        source: query.source,
        status: query.status,
        page: query.page,
        limit: PER_PAGE,
    };
    let users = or_abort(PgMemberRepository.students(&filter).await)?;
    Ok(inertia::render("Admin/Users/Index", props! { users, filters }))
}

pub async fn user(Params(id): Params<u64>) -> laravel::Result<Json<StudentDetail>> {
    Ok(Json(or_abort(PgMemberRepository.student(id).await)?))
}

pub async fn user_status(
    Params(id): Params<u64>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let StatusInput { status, reason } = body(&request)?;
    let entry = operator
        .entry("user.status")
        .on("user", id)
        .because(&reason)
        .with("status", &status);
    operator
        .run(entry, async {
            ManageMembers::new(&PgMemberRepository)
                .set_student_status(id, parse_status(&status)?)
                .await?;
            Ok(ApiResult::ok(id))
        })
        .await
}

pub async fn admins(auth: Auth<User>, Query(query): Query<MemberQuery>) -> laravel::Result<Page> {
    let actor = current_actor(&auth).await?;
    let filters = json!({ "q": query.q, "status": query.status });
    let filter = MemberFilter {
        q: query.q,
        status: query.status,
        page: query.page,
        limit: PER_PAGE,
        ..MemberFilter::default()
    };
    let admins = or_abort(PgMemberRepository.admins(&filter, actor.id).await)?;
    Ok(inertia::render("Admin/Admins/Index", props! { admins, filters }))
}

pub async fn admin_status(
    Params(id): Params<u64>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let StatusInput { status, reason } = body(&request)?;
    let entry = operator
        .entry("admin.status")
        .on("user", id)
        .because(&reason)
        .with("status", &status);
    operator
        .run(entry, async {
            ManageMembers::new(&PgMemberRepository)
                .set_admin_status(operator.actor.id, id, parse_status(&status)?)
                .await?;
            Ok(ApiResult::ok(id))
        })
        .await
}

pub async fn invite(auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let InviteInput { email, phone, reason } = body(&request)?;
    let entry = operator
        .entry("admin.invite")
        .on("invitation", "")
        .because(&reason)
        .with("email", &email);
    operator
        .run(entry, async {
            let phone = Some(phone.trim()).filter(|phone| !phone.is_empty());
            if phone.is_some_and(|phone| phone.len() > 20) {
                return Err(AppError::invalid("Nomor telepon maksimal 20 karakter."));
            }
            let invitation = ManageInvitations::new(&PgUserRepository, &PgInvitationRepository)
                .invite(&email, phone, operator.actor.id)
                .await?;
            Ok(ApiResult::ok(invitation.id))
        })
        .await
}

pub async fn revoke(Params(id): Params<u64>, auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let ReasonInput { reason } = body(&request)?;
    let entry = operator
        .entry("admin.invitation_revoke")
        .on("invitation", id)
        .because(&reason);
    operator
        .run(entry, async {
            ManageInvitations::new(&PgUserRepository, &PgInvitationRepository)
                .revoke(id)
                .await?;
            Ok(ApiResult::ok(id))
        })
        .await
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
