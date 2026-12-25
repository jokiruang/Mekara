use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use super::dto::ExamQuestionDto;
use super::{now, service};
use crate::backend::accounts::infrastructure::models::User;
use crate::backend::content::application::PublishedContent;
use crate::backend::content::infrastructure::PgContentRepository;
use crate::backend::exam::application::{AnswerInput, Attempt, ExamRepository};
use crate::backend::exam::domain::SectionStatus;
use crate::backend::exam::infrastructure::PgExamRepository;
use crate::shared::AppError;
use crate::shared::db::atomic;
use crate::shared::http::{ApiResult, body, or_abort, respond};

const DEVICE: &str = "exam_device";

/// Satu sesi login di satu browser dianggap satu perangkat.
fn device_token(request: &Request) -> laravel::Result<String> {
    let session = request.session()?;
    if let Some(token) = session.get::<String>(DEVICE) {
        return Ok(token);
    }
    let token = laravel::str::uuid().to_string();
    session.put(DEVICE, token.clone());
    Ok(token)
}

#[derive(Deserialize)]
struct StartInput {
    content_id: u64,
}

#[derive(Deserialize)]
struct AnswersInput {
    answers: Vec<AnswerInput>,
}

/// Keadaan ruang ujian. Isi soal hanya dikirim untuk subtes yang sedang berjalan.
async fn snapshot(attempt: &Attempt, token: &str) -> Result<Value, AppError> {
    let now = now();
    let sections = PgContentRepository.version(attempt.version_id).await?;
    let active = attempt.timeline.active();
    let mut list = Vec::with_capacity(attempt.timeline.sections.len());
    let mut questions = Vec::new();
    for timed in &attempt.timeline.sections {
        let Some(section) = sections.iter().find(|s| s.id == Some(timed.section_id)) else {
            continue;
        };
        list.push(json!({
            "id": timed.section_id,
            "subtest": section.subtest.as_str(),
            "question_count": section.questions.len(),
            "duration_minutes": section.duration_minutes,
            "status": timed.status.as_str(),
            "starts_at": timed.starts_at,
            "deadline_at": timed.deadline_at,
        }));
        if timed.status == SectionStatus::Active && timed.starts_at.is_some_and(|at| at <= now) {
            for question in &section.questions {
                questions.push(ExamQuestionDto::new(question).await);
            }
        }
    }
    let answers: Vec<Value> = PgExamRepository
        .answers(attempt.id)
        .await?
        .into_iter()
        .filter(|answer| questions.iter().any(|q| q.id == answer.question_id))
        .map(|a| json!({ "question_id": a.question_id, "answer": a.answer, "flagged": a.flagged, "revision": a.revision }))
        .collect();
    Ok(json!({
        "id": attempt.id,
        "content_id": attempt.content_id,
        "title": attempt.title,
        "mode": attempt.mode,
        "attempt_no": attempt.attempt_no,
        "finished": attempt.finished,
        "now": now,
        "owned": active.is_none() || attempt.device_token == token,
        "sections": list,
        "questions": questions,
        "answers": answers,
    }))
}

pub async fn show(
    Params(id): Params<u64>,
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Response> {
    let attempt = or_abort(service().current(id, user.id, now()).await)?;
    if attempt.finished {
        return Ok(Redirect::to(format!("/results/{id}")).into_response());
    }
    let room = or_abort(snapshot(&attempt, &device_token(&request)?).await)?;
    head::merge(Head::new().title(attempt.title));
    let page: Page = inertia::render("Exam/Room", props! { room });
    Ok(page.into_response())
}

pub async fn state(
    Params(id): Params<u64>,
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Json<Value>> {
    let attempt = or_abort(service().current(id, user.id, now()).await)?;
    Ok(Json(or_abort(snapshot(&attempt, &device_token(&request)?).await)?))
}

pub async fn start(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let StartInput { content_id } = body(&request)?;
    let token = device_token(&request)?;
    let outcome = atomic(service().start(user.id, content_id, &token, now(), |sections| {
        sections.sort_by_cached_key(|_| laravel::str::uuid());
    }))
    .await;
    respond(outcome.map(ApiResult::ok))
}

pub async fn save(
    Params(id): Params<u64>,
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Json<ApiResult>> {
    let AnswersInput { answers } = body(&request)?;
    let token = device_token(&request)?;
    respond(
        service()
            .save_answers(id, user.id, &token, &answers)
            .await
            .map(|()| ApiResult::ok(id)),
    )
}

pub async fn open_section(
    Params((id, section)): Params<(u64, u64)>,
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Json<ApiResult>> {
    let token = device_token(&request)?;
    let outcome = atomic(service().open_section(id, user.id, &token, section, now())).await;
    respond(outcome.map(|()| ApiResult::ok(id)))
}

pub async fn finish_section(
    Params((id, section)): Params<(u64, u64)>,
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Json<ApiResult>> {
    let token = device_token(&request)?;
    let outcome = atomic(service().finish_section(id, user.id, &token, section, now())).await;
    respond(outcome.map(|()| ApiResult::ok(id)))
}

pub async fn take_over(
    Params(id): Params<u64>,
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Json<ApiResult>> {
    let token = device_token(&request)?;
    let outcome = atomic(service().take_over(id, user.id, &token, now())).await;
    respond(outcome.map(|()| ApiResult::ok(id)))
}
