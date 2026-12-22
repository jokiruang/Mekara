use laravel::auth::Auth;
use laravel::prelude::*;
use serde::Serialize;

use super::current_actor;
use crate::models::User;
use crate::modules::accounts::application::{AccountsError, ManageInvitations};
use crate::modules::accounts::infrastructure::{PgInvitationRepository, PgUserRepository};
use crate::modules::audit::application::AuditError;
use crate::modules::audit::domain::{Action, ActivityEntry, Actor, RequestContext};
use crate::modules::audit::http::{context_from, record};
use crate::modules::audit::infrastructure::PgActivityLogRepository;
use crate::modules::settings::application::{SetMaintenance, SetMaintenanceInput, SettingsError, SettingsRepository};
use crate::modules::settings::infrastructure::PgSettingsRepository;

#[laravel::input]
pub struct InviteInput {
    pub email: String,
    pub reason: String,
}

#[laravel::input]
pub struct ReasonInput {
    pub reason: String,
}

#[laravel::input]
pub struct MaintenanceInput {
    pub enable: bool,
    pub message: String,
    pub reason: String,
}

#[derive(Serialize)]
pub struct InvitationDto {
    pub id: u64,
    pub email: String,
}

#[derive(Serialize)]
pub struct MaintenanceDto {
    pub enabled: bool,
    pub message: Option<String>,
}

#[derive(Serialize)]
pub struct ApiResult {
    pub ok: bool,
    pub problems: Vec<String>,
}

impl ApiResult {
    fn ok() -> Json<Self> {
        Json(Self {
            ok: true,
            problems: vec![],
        })
    }

    fn fail(problems: Vec<String>) -> Json<Self> {
        Json(Self { ok: false, problems })
    }
}

async fn audit_first(
    actor: &Actor,
    action: &str,
    reason: &str,
    target: String,
    ctx: RequestContext,
) -> Result<(), Vec<String>> {
    let entry = ActivityEntry::new(Action::new(action).expect("format aksi tetap"))
        .by(actor.clone())
        .because(reason)
        .with("target", target)
        .from_request(ctx);
    match record(entry).await {
        Ok(()) => Ok(()),
        Err(AuditError::ReasonRequired) => Err(vec!["alasan wajib diisi".to_string()]),
        Err(err) => {
            tracing::error!(error = %err, "gagal mencatat aksi sensitif");
            Err(vec!["gagal mencatat log, aksi dibatalkan".to_string()])
        }
    }
}

fn accounts_failure(err: AccountsError) -> laravel::Result<Json<ApiResult>> {
    if let AccountsError::Repository(e) = &err {
        tracing::error!(error = %e, "gagal mengakses akun");
        laravel::abort!(500);
    }
    Ok(ApiResult::fail(vec![err.to_string()]))
}

pub async fn invitations(_auth: Auth<User>) -> laravel::Result<Json<Vec<InvitationDto>>> {
    match ManageInvitations::new(&PgUserRepository, &PgInvitationRepository)
        .list()
        .await
    {
        Ok(list) => Ok(Json(
            list.into_iter()
                .map(|i| InvitationDto {
                    id: i.id,
                    email: i.email,
                })
                .collect(),
        )),
        Err(e) => {
            tracing::error!(error = %e, "gagal memuat undangan");
            laravel::abort!(500)
        }
    }
}

pub async fn invite(auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let actor = current_actor(&auth).await?;
    let InviteInput { email, reason } = request.json()?;
    if let Err(problems) = audit_first(&actor, "admin.invite", &reason, email.clone(), context_from(&request)).await {
        return Ok(ApiResult::fail(problems));
    }
    match ManageInvitations::new(&PgUserRepository, &PgInvitationRepository)
        .invite(&email, actor.id)
        .await
    {
        Ok(_) => Ok(ApiResult::ok()),
        Err(e) => accounts_failure(e),
    }
}

pub async fn revoke(Params(id): Params<u64>, auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let actor = current_actor(&auth).await?;
    let ReasonInput { reason } = request.json()?;
    if let Err(problems) = audit_first(
        &actor,
        "admin.invitation_revoke",
        &reason,
        id.to_string(),
        context_from(&request),
    )
    .await
    {
        return Ok(ApiResult::fail(problems));
    }
    match ManageInvitations::new(&PgUserRepository, &PgInvitationRepository)
        .revoke(id)
        .await
    {
        Ok(()) => Ok(ApiResult::ok()),
        Err(e) => accounts_failure(e),
    }
}

pub async fn maintenance(_auth: Auth<User>) -> laravel::Result<Json<MaintenanceDto>> {
    match PgSettingsRepository.get_maintenance_mode().await {
        Ok(mode) => Ok(Json(MaintenanceDto {
            enabled: mode.is_enabled(),
            message: mode.message().map(str::to_string),
        })),
        Err(e) => {
            tracing::error!(error = %e, "gagal membaca maintenance");
            laravel::abort!(500)
        }
    }
}

pub async fn update_maintenance(auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let actor = current_actor(&auth).await?;
    let MaintenanceInput {
        enable,
        message,
        reason,
    } = request.json()?;
    let input = SetMaintenanceInput {
        actor,
        enable,
        message,
        reason,
        context: context_from(&request),
    };
    match SetMaintenance::new(&PgSettingsRepository, &PgActivityLogRepository)
        .execute(input)
        .await
    {
        Ok(_) => Ok(ApiResult::ok()),
        Err(SettingsError::Forbidden) => laravel::abort!(403),
        Err(SettingsError::Audit(AuditError::ReasonRequired)) => Ok(ApiResult::fail(vec!["alasan wajib diisi".into()])),
        Err(SettingsError::Domain(e)) => Ok(ApiResult::fail(vec![e.to_string()])),
        Err(e) => {
            tracing::error!(error = %e, "gagal mengubah maintenance");
            laravel::abort!(500)
        }
    }
}
