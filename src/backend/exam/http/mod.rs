mod dto;
mod pages;
mod room;

use laravel::auth::Auth;
use laravel::http::middleware::Throttle;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::backend::access::infrastructure::PgAccessRepository;
use crate::backend::accounts::infrastructure::models::User;
use crate::backend::content::infrastructure::PgContentRepository;
use crate::backend::exam::application::ExamService;
use crate::backend::exam::infrastructure::PgExamRepository;
use crate::shared::http::or_abort;

pub fn service() -> ExamService<'static, PgExamRepository, PgContentRepository, PgAccessRepository> {
    ExamService::new(&PgExamRepository, &PgContentRepository, &PgAccessRepository)
}

fn now() -> i64 {
    laravel::now().timestamp().as_second()
}

/// Dipasang di dalam grup siswa.
pub fn routes(route: &mut Router) {
    route.get("/dashboard", pages::dashboard);
    route.get("/my-tryouts", pages::owned);
    route.get("/my-tryouts/{id}", pages::detail);
    route.get("/my-tryouts/{id}/material", pages::material);
    route.get("/results/{id}", pages::result);
    route.get("/results/{id}/review", pages::review);
    route.get("/performance", pages::performance);
    route.get("/favorites", pages::favorites);
    route.post("/api/favorites/{question}", pages::toggle_favorite);

    route.get("/exam/{id}", room::show);
    route
        .post("/api/attempts", room::start)
        .middleware(Throttle::per_minute(20).bucket("exam-start"));
    route.get("/api/attempts/{id}", room::state);
    route
        .post("/api/attempts/{id}/answers", room::save)
        .middleware(Throttle::per_minute(120).bucket("exam-answers"));
    route.post("/api/attempts/{id}/sections/{section}/open", room::open_section);
    route.post("/api/attempts/{id}/sections/{section}/finish", room::finish_section);
    route.post("/api/attempts/{id}/takeover", room::take_over);
}

/// Selama subtes berjalan, halaman lain mengarah kembali ke ruang ujian.
#[middleware]
pub async fn return_to_exam(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let is_page =
        request.method() == "GET" && !request.path().starts_with("/api/") && !request.path().starts_with("/exam/");
    if is_page
        && let Some(user) = auth.user().await?
        && user.role == "user"
        && let Some(id) = or_abort(service().locking(user.id, now()).await)?
    {
        return Ok(Redirect::to(format!("/exam/{id}")).into_response());
    }
    Ok(next.run(request).await)
}

/// Penjadwal: tutup ujian yang ditinggalkan dan hitung ulang nilai yang kuncinya dikoreksi.
pub async fn tidy() -> laravel::Result<()> {
    or_abort(service().close_overdue(now()).await)?;
    or_abort(service().regrade_pending().await)
}
