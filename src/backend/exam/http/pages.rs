use std::collections::{BTreeMap, HashMap, HashSet};

use laravel::auth::{Auth, Authenticated};
use laravel::head::{self, Head};
use laravel::http::Download;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};
use tokio::sync::Semaphore;

use super::dto::ReviewQuestionDto;
use super::{now, service};
use crate::backend::access::application::{AccessRepository, ClaimRepository};
use crate::backend::access::infrastructure::{PgAccessRepository, PgClaimRepository};
use crate::backend::accounts::infrastructure::models::User;
use crate::backend::catalog::http::favorite_products;
use crate::backend::content::application::PublishedContent;
use crate::backend::content::infrastructure::{PgContentRepository, image_bytes};
use crate::backend::exam::application::{Attempt, ExamRepository, domain_scores};
use crate::backend::exam::domain::{MAX_ATTEMPTS, accuracy};
use crate::backend::exam::infrastructure::{MaterialQuestion, MaterialSection, PgExamRepository, material_pdf};
use crate::shared::AppError;
use crate::shared::http::{ApiResult, or_abort, respond};

/// Membuat PDF memakan CPU dan memori, jadi dibatasi supaya ujian yang sedang berjalan tidak terganggu.
static PDF_TURNS: Semaphore = Semaphore::const_new(2);

pub async fn owned(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let contents = or_abort(PgExamRepository.owned(user.id).await)?;
    let notices = or_abort(PgExamRepository.notices(user.id).await)?;
    let claim = or_abort(PgClaimRepository.latest(user.id).await)?;
    let max_attempts = MAX_ATTEMPTS;
    Ok(inertia::render(
        "MyTryouts/Index",
        props! { contents, max_attempts, notices, claim },
    ))
}

pub async fn detail(Params(id): Params<u64>, Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let owned = or_abort(PgExamRepository.owned(user.id).await)?;
    let content = owned.into_iter().find(|content| content.id == id).or_abort(404)?;
    let version = or_abort(PgContentRepository.published(id).await)?;
    let sections: Vec<Value> = or_abort(PgContentRepository.version(version.version_id).await)?
        .iter()
        .map(|s| {
            json!({
                "subtest": s.subtest.as_str(),
                "question_count": s.questions.len(),
                "duration_minutes": s.duration_minutes,
            })
        })
        .collect();
    let attempts = or_abort(PgExamRepository.history(user.id, id).await)?;
    let downloadable = or_abort(PgExamRepository.may_download(user.id, id).await)?;
    let max_attempts = MAX_ATTEMPTS;
    head::merge(Head::new().title(&content.title));
    Ok(inertia::render(
        "MyTryouts/Show",
        props! { content, sections, attempts, downloadable, max_attempts },
    ))
}

/// Percobaan selesai milik siswa yang aksesnya belum dicabut.
async fn finished(id: u64, user_id: u64) -> Result<Attempt, AppError> {
    let attempt = service().current(id, user_id, now()).await?;
    if !attempt.finished {
        return Err(AppError::NotFound);
    }
    if !PgAccessRepository.has_access(user_id, attempt.content_id).await? {
        return Err(AppError::Forbidden);
    }
    Ok(attempt)
}

pub async fn result(Params(id): Params<u64>, Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let attempt = or_abort(finished(id, user.id).await)?;
    let versions = or_abort(PgContentRepository.version(attempt.version_id).await)?;
    let scores = or_abort(PgExamRepository.scores(id).await)?;
    let answers = or_abort(PgExamRepository.answers(id).await)?;
    let excluded = or_abort(PgExamRepository.excluded(attempt.version_id).await)?;
    let (mut correct, mut wrong, mut blank, mut spent) = (0, 0, 0, 0);
    let mut sections = Vec::with_capacity(scores.len());
    for score in &scores {
        correct += score.correct;
        wrong += score.wrong;
        blank += score.blank;
        let timed = attempt
            .timeline
            .sections
            .iter()
            .find(|s| s.section_id == score.section_id);
        let seconds = timed
            .and_then(|s| Some(s.finished_at? - s.starts_at?))
            .unwrap_or(0)
            .max(0);
        spent += seconds;
        let section = versions.iter().find(|s| s.id == Some(score.section_id));
        let domains = section
            .map(|s| domain_scores(s, &answers, &excluded))
            .unwrap_or_default();
        sections.push(json!({
            "subtest": section.map(|s| s.subtest.as_str()), "domains": domains, "correct": score.correct, "wrong": score.wrong, "blank": score.blank,
            "accuracy": accuracy(score.correct, score.correct + score.wrong + score.blank), "seconds": seconds,
        }));
    }
    let result = json!({
        "id": id, "content_id": attempt.content_id, "title": attempt.title, "mode": attempt.mode,
        "attempt_no": attempt.attempt_no, "correct": correct, "wrong": wrong, "blank": blank,
        "accuracy": accuracy(correct, correct + wrong + blank), "seconds": spent, "sections": sections,
    });
    Ok(inertia::render("Results/Show", props! { result }))
}

/// Soal lengkap dengan kunci. Pemanggil wajib memastikan siswanya berhak.
async fn unlocked_sections(version_id: u64, user_id: u64, attempt_id: Option<u64>) -> Result<Vec<Value>, AppError> {
    let excluded: HashSet<u64> = PgExamRepository.excluded(version_id).await?.into_iter().collect();
    let favorites: HashSet<u64> = PgExamRepository.favorite_ids(user_id).await?.into_iter().collect();
    let answers: HashMap<u64, _> = match attempt_id {
        Some(id) => PgExamRepository
            .answers(id)
            .await?
            .into_iter()
            .map(|answer| (answer.question_id, answer))
            .collect(),
        None => HashMap::new(),
    };
    let mut sections = Vec::new();
    for section in PgContentRepository.version(version_id).await? {
        let mut questions = Vec::with_capacity(section.questions.len());
        for question in &section.questions {
            let id = question.id.unwrap_or_default();
            questions.push(
                ReviewQuestionDto::new(
                    question,
                    answers.get(&id),
                    excluded.contains(&id),
                    favorites.contains(&id),
                )
                .await,
            );
        }
        sections.push(json!({ "subtest": section.subtest.as_str(), "questions": questions }));
    }
    Ok(sections)
}

pub async fn review(Params(id): Params<u64>, Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let attempt = or_abort(finished(id, user.id).await)?;
    let sections = or_abort(unlocked_sections(attempt.version_id, user.id, Some(id)).await)?;
    let attempt =
        json!({ "id": id, "content_id": attempt.content_id, "title": attempt.title, "attempt_no": attempt.attempt_no });
    Ok(inertia::render("Results/Review", props! { attempt, sections }))
}

/// Materi berbentuk PDF. Tanpa jawaban dan nilai pribadi, dan tidak berlaku untuk akses klaim.
pub async fn material(Params(id): Params<u64>, Authenticated(user): Authenticated<User>) -> laravel::Result<Download> {
    let version_id = or_abort(PgExamRepository.may_download(user.id, id).await)?.or_abort(403)?;
    let title = or_abort(PgContentRepository.published(id).await)?.title;
    let sections = or_abort(material_sections(version_id).await)?;
    let name = format!("Materi {}.pdf", title.replace(['/', '\\'], "-"));
    let _turn = PDF_TURNS.acquire().await?;
    let pdf = tokio::task::spawn_blocking(move || material_pdf(&title, sections))
        .await
        .map_err(AppError::system);
    Ok(Download::new(name, or_abort(pdf.and_then(|pdf| pdf))?).content_type("application/pdf"))
}

async fn material_sections(version_id: u64) -> Result<Vec<MaterialSection>, AppError> {
    let excluded: HashSet<u64> = PgExamRepository.excluded(version_id).await?.into_iter().collect();
    let mut sections = Vec::new();
    for section in PgContentRepository.version(version_id).await? {
        let mut questions = Vec::with_capacity(section.questions.len());
        for question in section.questions {
            questions.push(MaterialQuestion {
                excluded: question.id.is_some_and(|id| excluded.contains(&id)),
                image: image_bytes(question.image_path.as_deref()).await,
                question,
            });
        }
        sections.push(MaterialSection {
            subtest: section.subtest,
            questions,
        });
    }
    Ok(sections)
}

pub async fn performance(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let points = or_abort(PgExamRepository.tracker(user.id).await)?;
    Ok(inertia::render("Performance/Index", props! { points }))
}

pub async fn favorites(auth: Auth<User>, Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let products = favorite_products(&auth).await?;
    let favorites = or_abort(PgExamRepository.favorites(user.id).await)?;
    let mut groups: BTreeMap<String, Vec<ReviewQuestionDto>> = BTreeMap::new();
    for (question_id, title) in favorites {
        let question = or_abort(PgContentRepository.question_by_id(question_id).await)?;
        groups
            .entry(title)
            .or_default()
            .push(ReviewQuestionDto::new(&question, None, false, true).await);
    }
    let groups: Vec<Value> = groups
        .into_iter()
        .map(|(title, questions)| json!({ "title": title, "questions": questions }))
        .collect();
    Ok(inertia::render("Favorites/Index", props! { products, groups }))
}

pub async fn toggle_favorite(
    Params(question): Params<u64>,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Json<ApiResult>> {
    respond(
        async {
            if !PgExamRepository.reviewed_question(user.id, question).await? {
                return Err(AppError::NotFound);
            }
            let favorite = PgExamRepository.toggle_favorite(user.id, question).await?;
            ApiResult::data(json!({ "favorite": favorite }))
        }
        .await,
    )
}
