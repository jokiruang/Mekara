mod student;

use laravel::auth::Auth;
use laravel::head::Head;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::backend::access::application::{
    AccessFilter, AccessRepository, AccessService, ClaimFilter, ClaimRepository, ClaimService,
};
use crate::backend::access::domain::proof_label;
use crate::backend::access::infrastructure::{PgAccessRepository, PgClaimRepository};
use crate::backend::accounts::http::Operator;
use crate::backend::accounts::infrastructure::models::User;
use crate::backend::catalog::application::ProductRepository;
use crate::backend::catalog::infrastructure::PgProductRepository;
use crate::backend::content::infrastructure::{PgContentRepository, signed_url};
use crate::shared::AppError;
use crate::shared::http::{ApiResult, body, or_abort};

/// Dipasang di dalam grup siswa.
pub fn student_routes(route: &mut Router) {
    route
        .get("/claim/{product}", student::form)
        .with_head(Head::new().title("Klaim Gratis"));
    route
        .post("/api/claims/{product}", student::submit)
        .middleware(laravel::http::middleware::Throttle::per_minute(5).bucket("claim"));
}

/// Dipasang di dalam grup `/admin`.
pub fn routes(route: &mut Router) {
    route
        .get("/access", index)
        .with_head(Head::new().title("Tryout Access"));
    route.post("/api/access", grant);
    route.post("/api/access/{id}/revoke", revoke);
    route.get("/claims", claims).with_head(Head::new().title("Free Claim"));
    route.post("/api/claims/{id}/approve", approve);
    route.post("/api/claims/{id}/reject", reject);
}

#[laravel::query]
pub struct AccessQuery {
    #[default]
    q: String,
    #[default]
    source: String,
    #[default]
    status: String,
    #[default = 1]
    page: u32,
}

#[laravel::query]
pub struct ClaimQuery {
    #[default]
    q: String,
    #[default]
    status: String,
    #[default]
    product: String,
    #[default = 1]
    page: u32,
}

#[derive(Deserialize)]
struct GrantInput {
    email: String,
    target: String,
    target_id: u64,
    reason: String,
}

#[derive(Deserialize)]
struct ReasonInput {
    reason: String,
}

pub fn claim_service() -> ClaimService<'static, PgClaimRepository, PgAccessRepository, PgProductRepository> {
    ClaimService::new(&PgClaimRepository, &PgAccessRepository, &PgProductRepository)
}

async fn index(Query(query): Query<AccessQuery>) -> laravel::Result<Page> {
    let filters = json!({ "q": query.q, "source": query.source, "status": query.status });
    let filter = AccessFilter {
        q: query.q,
        source: query.source,
        status: query.status,
        page: query.page,
    };
    let entitlements = or_abort(PgAccessRepository.list(&filter).await)?;
    let products = or_abort(PgProductRepository.options().await)?;
    let contents = or_abort(PgContentRepository.ready_options().await)?;
    Ok(inertia::render(
        "Admin/Access/Index",
        props! { entitlements, filters, products, contents },
    ))
}

async fn grant(auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let input: GrantInput = body(&request)?;
    if input.reason.trim().is_empty() {
        return Ok(Json(ApiResult::fail(vec!["Alasan wajib diisi.".into()])));
    }
    let entry = operator
        .entry("access.grant")
        .on("user", "")
        .because(&input.reason)
        .with("target", format!("{} {}", input.target, input.target_id));
    operator
        .run(entry, async {
            let (content_ids, product_id) = match input.target.as_str() {
                "product" => {
                    let offer = PgProductRepository.offer(input.target_id).await?;
                    (offer.content_ids, Some(input.target_id))
                }
                "content" if PgContentRepository.is_ready(input.target_id).await? => (vec![input.target_id], None),
                _ => return Err(AppError::invalid("Konten belum Siap atau tidak ditemukan.")),
            };
            let user_id = AccessService::new(&PgAccessRepository)
                .grant_manual(&input.email, &content_ids, product_id, operator.actor.id, &input.reason)
                .await?;
            Ok(ApiResult::ok(user_id))
        })
        .await
}

async fn revoke(Params(id): Params<u64>, auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let ReasonInput { reason } = body(&request)?;
    let entry = operator.entry("access.revoke").on("entitlement", id).because(&reason);
    operator
        .run(entry, async {
            AccessService::new(&PgAccessRepository)
                .revoke(id, operator.is_superadmin(), operator.actor.id, reason.trim())
                .await?;
            Ok(ApiResult::ok(id))
        })
        .await
}

async fn claims(Query(query): Query<ClaimQuery>) -> laravel::Result<Page> {
    let filters = json!({ "q": query.q, "status": query.status, "product": query.product });
    let filter = ClaimFilter {
        q: query.q,
        status: query.status,
        product: query.product,
        page: query.page,
    };
    let page = or_abort(PgClaimRepository.list(&filter).await)?;
    let mut items = Vec::with_capacity(page.items.len());
    for claim in page.items {
        let mut proofs = Vec::with_capacity(claim.proofs.len());
        for proof in claim.proofs {
            let url = signed_url(Some(&proof.path), 10).await;
            proofs.push(json!({ "id": proof.id, "label": proof_label(&proof.kind), "url": url }));
        }
        items.push(json!({
            "id": claim.id, "code": claim.code, "user_name": claim.user_name, "user_email": claim.user_email,
            "product_name": claim.product_name, "status": claim.status, "reject_reason": claim.reject_reason,
            "reviewed_by": claim.reviewed_by, "submitted_at": claim.submitted_at, "proofs": proofs,
        }));
    }
    let claims = json!({ "items": items, "page": page.page, "per_page": page.per_page, "total": page.total });
    let products = or_abort(PgProductRepository.options().await)?;
    Ok(inertia::render(
        "Admin/Claims/Index",
        props! { claims, filters, products },
    ))
}

async fn approve(Params(id): Params<u64>, auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    operator
        .run(operator.entry("claim.approve").on("claim", id), async {
            claim_service().approve(id, operator.actor.id).await?;
            Ok(ApiResult::ok(id))
        })
        .await
}

async fn reject(Params(id): Params<u64>, auth: Auth<User>, request: Request) -> laravel::Result<Json<ApiResult>> {
    let operator = Operator::from(&auth, &request).await?;
    let ReasonInput { reason } = body(&request)?;
    let entry = operator.entry("claim.reject").on("claim", id).because(&reason);
    operator
        .run(entry, async {
            claim_service().reject(id, operator.actor.id, &reason).await?;
            Ok(ApiResult::ok(id))
        })
        .await
}
