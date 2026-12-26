use laravel::auth::Auth;
use laravel::http::Download;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use super::dto::{ContentInfo, ContentInput, ContentQuery, FileInput, IdsInput, QuestionDto, SaveQuestionInput};
use crate::backend::accounts::http::{Operator, write_log};
use crate::backend::accounts::infrastructure::models::User;
use crate::backend::content::application::{ContentFilter, ContentRepository, ContentService};
use crate::backend::content::domain::{Category, ContentStatus, Question, Section};
use crate::backend::content::infrastructure::{
    MediaStore, PgContentRepository, read_import, signed_url, template, template_csv, template_zip,
};
use crate::shared::AppError;
use crate::shared::http::{ApiResult, body, or_abort, respond};

const MAX_BULK: usize = 100;
pub const MAX_IMPORT_MB: usize = 50;

fn service() -> ContentService<'static, PgContentRepository, MediaStore> {
    ContentService::new(&PgContentRepository, &MediaStore)
}

pub async fn index(Query(query): Query<ContentQuery>) -> laravel::Result<Page> {
    let filters = json!({
        "q": query.q, "category": query.category, "status": query.status, "product": query.product,
        "domain": query.domain,
    });
    let filter = ContentFilter {
        q: query.q,
        category: query.category,
        status: query.status,
        product: query.product,
        domain: query.domain,
        page: query.page,
    };
    let contents = or_abort(PgContentRepository.list(&filter).await)?;
    Ok(inertia::render("Admin/Contents/Index", props! { contents, filters }))
}

pub async fn create() -> Page {
    inertia::render("Admin/Contents/Form", props! { content => None::<ContentInfo> })
}

async fn info(id: u64) -> Result<ContentInfo, AppError> {
    let content = PgContentRepository.find(id).await?;
    Ok(ContentInfo::new(&content, PgContentRepository.code(id).await?))
}

pub async fn edit(Params(id): Params<u64>) -> laravel::Result<Page> {
    let content = or_abort(info(id).await)?;
    Ok(inertia::render("Admin/Contents/Form", props! { content }))
}

pub async fn questions(Params(id): Params<u64>) -> laravel::Result<Page> {
    let (content, code, sections) = or_abort(
        async {
            let content = PgContentRepository.find(id).await?;
            content.ensure_editable()?;
            Ok::<_, AppError>((
                content,
                PgContentRepository.code(id).await?,
                PgContentRepository.slots(id).await?,
            ))
        }
        .await,
    )?;
    let content = json!({
        "id": id,
        "code": code,
        "title": content.title,
        "category": content.category.as_str(),
        "status": content.status.as_str(),
        "revising": content.status == ContentStatus::Ready,
        "sections": sections,
    });
    Ok(inertia::render("Admin/Contents/Questions", props! { content }))
}

pub async fn preview(Params(id): Params<u64>) -> laravel::Result<Page> {
    let content = or_abort(PgContentRepository.find(id).await)?;
    let mut sections = Vec::with_capacity(content.sections.len());
    for section in content.sections {
        let mut questions = Vec::with_capacity(section.questions.len());
        for question in section.questions {
            questions.push(QuestionDto::new(question).await);
        }
        sections.push(json!({
            "subtest": section.subtest.as_str(),
            "duration_minutes": section.duration_minutes,
            "questions": questions,
        }));
    }
    let content = json!({ "id": id, "title": content.title, "sections": sections });
    Ok(inertia::render("Admin/Contents/Preview", props! { content }))
}

fn sections_of(input: Vec<super::dto::SectionDto>) -> Result<Vec<Section>, AppError> {
    Ok(input.into_iter().map(Section::try_from).collect::<Result<_, _>>()?)
}

pub async fn store(auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let input: ContentInput = body(&request)?;
    let entry = operator
        .entry("content.create")
        .on("content", "")
        .with("judul", &input.title);
    let by = operator.actor.id;
    operator
        .run(entry, async {
            let sections = sections_of(input.sections)?;
            let category = Category::parse(&input.category)?;
            let id = service()
                .create(
                    &input.title,
                    category,
                    &input.internal_note,
                    input.transition_seconds,
                    sections,
                    by,
                )
                .await?;
            Ok(ApiResult::ok(id))
        })
        .await
}

pub async fn update(Params(id): Params<u64>, auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let input: ContentInput = body(&request)?;
    operator
        .run(operator.entry("content.update").on("content", id), async {
            let sections = sections_of(input.sections)?;
            service()
                .update(
                    id,
                    &input.title,
                    &input.internal_note,
                    input.transition_seconds,
                    sections,
                )
                .await?;
            Ok(ApiResult::ok(id))
        })
        .await
}

pub async fn ready(Params(id): Params<u64>, auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    operator
        .run(operator.entry("content.ready").on("content", id), async {
            service().mark_ready(id).await?;
            Ok(ApiResult::ok(id))
        })
        .await
}

pub async fn revise(Params(id): Params<u64>, auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    operator
        .run(operator.entry("content.revise").on("content", id), async {
            service().revise(id).await?;
            Ok(ApiResult::ok(id))
        })
        .await
}

pub async fn duplicate(
    Params(id): Params<u64>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let entry = operator.entry("content.duplicate").on("content", "").with("asal", id);
    let by = operator.actor.id;
    operator
        .run(entry, async { Ok(ApiResult::ok(service().duplicate(id, by).await?)) })
        .await
}

pub async fn archive(Params(id): Params<u64>, auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    operator
        .run(operator.entry("content.archive").on("content", id), async {
            service().archive(id).await?;
            Ok(ApiResult::ok(id))
        })
        .await
}

pub async fn unarchive(
    Params(id): Params<u64>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    operator
        .run(operator.entry("content.unarchive").on("content", id), async {
            service().unarchive(id).await?;
            Ok(ApiResult::ok(id))
        })
        .await
}

fn check_bulk(ids: &[u64]) -> Result<(), AppError> {
    if ids.is_empty() || ids.len() > MAX_BULK {
        return Err(AppError::invalid(format!("Pilih 1 sampai {MAX_BULK} data.")));
    }
    Ok(())
}

pub async fn bulk_summary(request: Request) -> laravel::Result<Json<ApiResult>> {
    let IdsInput { ids, .. } = body(&request)?;
    respond(
        async {
            check_bulk(&ids)?;
            ApiResult::data(service().bulk_summary(&ids).await?)
        }
        .await,
    )
}

pub async fn bulk_remove(auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let IdsInput { ids, reason } = body(&request)?;
    if reason.trim().is_empty() {
        return Ok(Json(ApiResult::fail(vec!["Alasan wajib diisi.".into()])));
    }
    let entry = operator
        .entry("content.bulk_remove")
        .because(&reason)
        .with("jumlah", ids.len());
    operator
        .run(entry, async {
            check_bulk(&ids)?;
            for usage in service().bulk_remove(&ids).await? {
                let action = if usage.deletable {
                    "content.delete"
                } else {
                    "content.archive"
                };
                let entry = operator.entry(action).on("content", usage.id).because(&reason);
                write_log(entry.with("judul", usage.title)).await?;
            }
            Ok(ApiResult::ok(0))
        })
        .await
}

pub async fn show_question(Params((id, question)): Params<(u64, u64)>) -> laravel::Result<Json<QuestionDto>> {
    let question = or_abort(PgContentRepository.question(id, question).await)?;
    Ok(Json(QuestionDto::new(question).await))
}

pub async fn save_question(
    Params(id): Params<u64>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let input: SaveQuestionInput = body(&request)?;
    let action = if input.id.is_some() {
        "question.update"
    } else {
        "question.create"
    };
    operator
        .run(operator.entry(action).on("question", "").with("konten", id), async {
            let question = Question::try_from(input.question)?;
            let (question_id, complete) = service()
                .save_question(id, input.section_id, input.id, question)
                .await?;
            Ok(ApiResult {
                id: Some(question_id),
                ..ApiResult::data(json!({ "complete": complete }))?
            })
        })
        .await
}

pub async fn delete_questions(
    Params(id): Params<u64>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let IdsInput { ids, .. } = body(&request)?;
    operator
        .run(
            operator
                .entry("question.bulk_delete")
                .on("content", id)
                .with("soal", format!("{ids:?}")),
            async {
                check_bulk(&ids)?;
                service().delete_questions(id, &ids).await?;
                Ok(ApiResult::ok(id))
            },
        )
        .await
}

pub async fn import(
    Params(id): Params<u64>,
    auth: Auth<User>,
    input: laravel::validation::ValidRequest<FileInput>,
) -> laravel::Result<Json<ApiResult>> {
    let (FileInput { file }, request) = input.into_parts();
    let operator = Operator::from(&auth, &request).await?;
    respond(
        async {
            if file.size() > (MAX_IMPORT_MB * 1024 * 1024) as u64 {
                return Err(AppError::invalid(format!("Ukuran file maksimal {MAX_IMPORT_MB} MB.")));
            }
            let bytes = file.bytes().await.map_err(AppError::system)?.to_vec();
            let import = tokio::task::spawn_blocking(move || read_import(bytes))
                .await
                .map_err(AppError::system)??;
            let name: String = file.client_name().chars().take(200).collect();
            ApiResult::data(service().preview_import(id, &name, import, operator.actor.id).await?)
        }
        .await,
    )
}

pub async fn confirm_import(
    Params(batch): Params<u64>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    operator
        .run(
            operator.entry("question.import").on("content", "").with("batch", batch),
            async {
                let (content_id, _) = service().confirm_import(batch).await?;
                Ok(ApiResult::ok(content_id))
            },
        )
        .await
}

pub async fn import_template() -> laravel::Result<Download> {
    Ok(Download::new("template-soal-mekara.xlsx", template()?))
}

pub async fn import_template_csv() -> laravel::Result<Download> {
    Ok(Download::new("template-soal-mekara.csv", template_csv()?))
}

pub async fn import_template_zip() -> laravel::Result<Download> {
    Ok(Download::new(
        "template-soal-gambar-mekara.zip",
        or_abort(template_zip())?,
    ))
}

pub async fn upload(
    auth: Auth<User>,
    input: laravel::validation::ValidRequest<FileInput>,
) -> laravel::Result<Json<ApiResult>> {
    let (FileInput { file }, request) = input.into_parts();
    let operator = Operator::from(&auth, &request).await?;
    respond(
        async {
            let media = MediaStore.put_image("media", &file).await?;
            MediaStore.register(&media, operator.actor.id).await?;
            let url = signed_url(Some(&media.path), 60).await;
            ApiResult::data(json!({ "path": media.path, "url": url }))
        }
        .await,
    )
}
