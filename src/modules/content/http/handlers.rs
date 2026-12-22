use laravel::auth::Auth;
use laravel::prelude::*;

use super::dto::{ActionResult, ContentDto, NewContentDto, SummaryDto};
use crate::models::User;
use crate::modules::accounts::http::current_actor;
use crate::modules::audit::domain::{Action, ActivityEntry, Actor, RequestContext};
use crate::modules::audit::http::{context_from, record};
use crate::modules::content::application::{ContentAppError, ContentService};
use crate::modules::content::domain::{ContentError, ContentKind, ContentMode, Section};
use crate::modules::content::infrastructure::PgContentRepository;

async fn log(actor: &Actor, action: &str, id: u64, ctx: RequestContext) {
    let entry = ActivityEntry::new(Action::new(action).expect("format aksi tetap"))
        .by(actor.clone())
        .on("content", id)
        .from_request(ctx);
    if let Err(err) = record(entry).await {
        tracing::error!(error = %err, "gagal mencatat aktivitas bank soal");
    }
}

async fn respond(
    outcome: Result<u64, ContentAppError>,
    actor: &Actor,
    action: &str,
    ctx: RequestContext,
) -> laravel::Result<Json<ActionResult>> {
    match outcome {
        Ok(id) => {
            log(actor, action, id, ctx).await;
            Ok(Json(ActionResult {
                ok: true,
                id: Some(id),
                problems: vec![],
            }))
        }
        Err(ContentAppError::NotFound) => laravel::abort!(404),
        Err(ContentAppError::Repository(e)) => {
            tracing::error!(error = %e, "gagal mengakses bank soal");
            laravel::abort!(500)
        }
        Err(ContentAppError::Domain(ContentError::NotReady(problems))) => Ok(Json(ActionResult {
            ok: false,
            id: None,
            problems,
        })),
        Err(ContentAppError::Domain(e)) => Ok(Json(ActionResult {
            ok: false,
            id: None,
            problems: vec![e.to_string()],
        })),
    }
}

pub async fn index() -> laravel::Result<Json<Vec<SummaryDto>>> {
    match ContentService::new(&PgContentRepository).list().await {
        Ok(list) => Ok(Json(list.iter().map(SummaryDto::from).collect())),
        Err(e) => {
            tracing::error!(error = %e, "gagal memuat daftar konten");
            laravel::abort!(500)
        }
    }
}

pub async fn show(Params(id): Params<u64>) -> laravel::Result<Json<ContentDto>> {
    match ContentService::new(&PgContentRepository).get(id).await {
        Ok(content) => Ok(Json(ContentDto::from(&content))),
        Err(ContentAppError::NotFound) => laravel::abort!(404),
        Err(e) => {
            tracing::error!(error = %e, "gagal memuat konten");
            laravel::abort!(500)
        }
    }
}

pub async fn store(auth: Auth<User>, request: Request) -> laravel::Result<Json<ActionResult>> {
    let actor = current_actor(&auth).await?;
    let NewContentDto { title, kind, mode } = request.json()?;
    let ctx = context_from(&request);
    let outcome: Result<u64, ContentAppError> = async {
        let kind = ContentKind::parse(&kind)?;
        let mode = mode.as_deref().map(ContentMode::parse).transpose()?;
        ContentService::new(&PgContentRepository)
            .create(&title, kind, mode, actor.id)
            .await
    }
    .await;
    respond(outcome, &actor, "content.create", ctx).await
}

pub async fn save(auth: Auth<User>, Params(id): Params<u64>, request: Request) -> laravel::Result<Json<ActionResult>> {
    let actor = current_actor(&auth).await?;
    let ContentDto { title, sections, .. } = request.json()?;
    let ctx = context_from(&request);
    let outcome: Result<u64, ContentAppError> = async {
        let sections = sections
            .into_iter()
            .map(Section::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        ContentService::new(&PgContentRepository)
            .save_draft(id, &title, sections)
            .await?;
        Ok(id)
    }
    .await;
    respond(outcome, &actor, "content.update", ctx).await
}

pub async fn ready(Params(id): Params<u64>, auth: Auth<User>, request: Request) -> laravel::Result<Json<ActionResult>> {
    let actor = current_actor(&auth).await?;
    let outcome = ContentService::new(&PgContentRepository)
        .mark_ready(id)
        .await
        .map(|_| id);
    respond(outcome, &actor, "content.ready", context_from(&request)).await
}

pub async fn archive(
    Params(id): Params<u64>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Json<ActionResult>> {
    let actor = current_actor(&auth).await?;
    let outcome = ContentService::new(&PgContentRepository).archive(id).await.map(|_| id);
    respond(outcome, &actor, "content.archive", context_from(&request)).await
}

pub async fn duplicate(
    Params(id): Params<u64>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Json<ActionResult>> {
    let actor = current_actor(&auth).await?;
    let outcome = ContentService::new(&PgContentRepository).duplicate(id, actor.id).await;
    respond(outcome, &actor, "content.duplicate", context_from(&request)).await
}
