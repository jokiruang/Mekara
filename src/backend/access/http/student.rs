use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::ValidRequest;
use serde_json::json;

use super::claim_service;
use crate::backend::access::application::{ClaimRepository, NewProof};
use crate::backend::access::domain::PROOF_KINDS;
use crate::backend::access::infrastructure::PgClaimRepository;
use crate::backend::accounts::infrastructure::models::User;
use crate::backend::catalog::application::ProductRepository;
use crate::backend::catalog::infrastructure::PgProductRepository;
use crate::backend::content::infrastructure::MediaStore;
use crate::shared::AppError;
use crate::shared::db::atomic;
use crate::shared::http::{ApiResult, or_abort, respond};

#[laravel::input]
#[validate(authenticated)]
pub struct ProofInput {
    #[validate(required)]
    community: UploadedFile,
    #[validate(required)]
    ig_follow: UploadedFile,
    #[validate(required)]
    group_1: UploadedFile,
    #[validate(required)]
    group_2: UploadedFile,
    #[validate(required)]
    group_3: UploadedFile,
    #[validate(required)]
    ig_story: UploadedFile,
}

pub async fn form(Params(product): Params<u64>, Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let offer = or_abort(PgProductRepository.offer(product).await)?;
    laravel::abort_unless(offer.published && offer.price_idr == 0, 404)?;
    let claim = or_abort(PgClaimRepository.latest(user.id).await)?;
    let product = json!({ "id": product, "name": offer.name });
    Ok(inertia::render("Claims/Create", props! { product, claim }))
}

pub async fn submit(
    Params(product): Params<u64>,
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<ProofInput>,
) -> laravel::Result<Json<ApiResult>> {
    let (files, _) = input.into_parts();
    let files = [
        files.community,
        files.ig_follow,
        files.group_1,
        files.group_2,
        files.group_3,
        files.ig_story,
    ];
    let service = claim_service();
    let mut proofs = Vec::with_capacity(files.len());
    let outcome: Result<u64, AppError> = async {
        service.ensure_can_claim(user.id, product).await?;
        for (kind, file) in PROOF_KINDS.into_iter().zip(&files) {
            let media = MediaStore.put_image("claims", file).await?;
            proofs.push(NewProof {
                kind,
                path: media.path,
                mime: media.mime,
                size: media.size,
            });
        }
        atomic(service.submit(user.id, product, &proofs)).await
    }
    .await;
    if outcome.is_err() {
        for proof in &proofs {
            if let Err(error) = storage::delete(&proof.path).await {
                tracing::warn!(%error, "bukti klaim yang batal gagal dihapus");
            }
        }
    }
    respond(outcome.map(ApiResult::ok))
}
