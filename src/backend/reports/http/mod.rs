use laravel::auth::{Auth, Authenticated};
use laravel::head::Head;
use laravel::http::middleware::Throttle;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::backend::accounts::http::Operator;
use crate::backend::accounts::infrastructure::models::User;
use crate::backend::content::infrastructure::PgContentRepository;
use crate::backend::exam::infrastructure::PgExamRepository;
use crate::backend::reports::application::{ReportFilter, ReportService};
use crate::backend::reports::infrastructure::PgReportRepository;
use crate::shared::AppError;
use crate::shared::http::{ApiResult, body, or_abort, respond};

/// Dipasang di dalam grup `/admin`.
pub fn admin_routes(route: &mut Router) {
    route
        .get("/reports", index)
        .with_head(Head::new().title("Laporan Soal"));
    route.post("/api/reports/{id}", update);
    route.post("/api/questions/{id}/correct-key", correct_key);
    route.post("/api/questions/{id}/exclude", exclude);
}

/// Dipasang di dalam grup siswa.
pub fn student_routes(route: &mut Router) {
    route
        .post("/api/questions/{id}/report", submit)
        .middleware(Throttle::per_minute(10).bucket("question-report"));
}

#[laravel::query]
pub struct ReportQuery {
    #[default]
    q: String,
    #[default]
    kind: String,
    #[default]
    status: String,
    #[default = 1]
    page: u32,
}

#[derive(Deserialize)]
struct StatusInput {
    status: String,
    note: String,
}

#[derive(Deserialize)]
struct KeyInput {
    key: String,
    reason: String,
}

#[derive(Deserialize)]
struct ReasonInput {
    reason: String,
}

#[derive(Deserialize)]
struct ReportInput {
    kind: String,
    #[serde(default)]
    note: String,
}

fn service() -> ReportService<'static, PgReportRepository, PgContentRepository, PgExamRepository> {
    ReportService::new(&PgReportRepository, &PgContentRepository, &PgExamRepository)
}

fn required(reason: &str) -> Result<(), AppError> {
    if reason.trim().is_empty() {
        Err(AppError::invalid("Alasan wajib diisi."))
    } else {
        Ok(())
    }
}

async fn index(Query(query): Query<ReportQuery>) -> laravel::Result<Page> {
    let filters = json!({ "q": query.q, "kind": query.kind, "status": query.status });
    let filter = ReportFilter {
        q: query.q,
        kind: query.kind,
        status: query.status,
        page: query.page,
    };
    let reports = or_abort(service().list(&filter).await)?;
    Ok(inertia::render("Admin/Reports/Index", props! { reports, filters }))
}

async fn update(Params(id): Params<u64>, auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let StatusInput { status, note } = body(&request)?;
    let entry = operator.entry("report.update").on("report", id).with("status", &status);
    operator
        .run(entry, async {
            service().handle(id, &status, &note, operator.actor.id).await?;
            Ok(ApiResult::ok(id))
        })
        .await
}

async fn correct_key(Params(id): Params<u64>, auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let KeyInput { key, reason } = body(&request)?;
    let entry = operator
        .entry("question.correct_key")
        .on("question", id)
        .because(&reason)
        .with("kunci_baru", &key);
    operator
        .run(entry, async {
            required(&reason)?;
            let (_, affected) = service().correct_key(id, &key).await?;
            tracing::info!(
                question_id = id,
                affected,
                "kunci dikoreksi, nilai masuk antrean hitung ulang"
            );
            Ok(ApiResult::ok(id))
        })
        .await
}

async fn exclude(Params(id): Params<u64>, auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let ReasonInput { reason } = body(&request)?;
    let entry = operator.entry("question.exclude").on("question", id).because(&reason);
    operator
        .run(entry, async {
            required(&reason)?;
            service().exclude(id).await?;
            Ok(ApiResult::ok(id))
        })
        .await
}

async fn submit(
    Params(id): Params<u64>,
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Json<ApiResult>> {
    let ReportInput { kind, note } = body(&request)?;
    respond(service().submit(user.id, id, &kind, &note).await.map(ApiResult::ok))
}
