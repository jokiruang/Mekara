use laravel::{db, storage};
use serde_json::Value;

use crate::backend::access::application::{
    ClaimFilter, ClaimListItem, ClaimRepository, ClaimState, ClaimSummary, NewClaim,
};
use crate::shared::db::{decode, decode_page, like, next_code};
use crate::shared::{AppError, PER_PAGE, Page};

pub struct PgClaimRepository;

impl ClaimRepository for PgClaimRepository {
    async fn list(&self, filter: &ClaimFilter) -> Result<Page<ClaimListItem>, AppError> {
        let (q, pattern) = (filter.q.trim(), like(&filter.q));
        let (status, product) = (&filter.status, &filter.product);
        let offset = Page::<()>::offset(filter.page);
        let rows = db::query!(
            "WITH matched AS (
                SELECT f.id, f.code, u.name AS user_name, u.email AS user_email, f.product_name, f.status,
                    f.reject_reason, r.name AS reviewed_by, f.created_at AS submitted_at
                FROM free_trial_claims f
                JOIN users u ON u.id = f.user_id
                LEFT JOIN users r ON r.id = f.reviewed_by
                WHERE ({q}::text = '' OR u.name ILIKE {pattern} OR u.email ILIKE {pattern} OR f.code ILIKE {pattern})
                    AND ({status}::text = '' OR f.status = {status})
                    AND ({product}::text = '' OR f.product_id::text = {product})
            )
            SELECT json_build_object('total', (SELECT count(*) FROM matched),
                'items', COALESCE((SELECT json_agg(t) FROM (
                    SELECT m.*, COALESCE((SELECT json_agg(json_build_object('id', p.id, 'kind', p.kind, 'path', p.path)
                        ORDER BY p.kind) FROM claim_proofs p WHERE p.claim_id = m.id), '[]') AS proofs
                    FROM matched m ORDER BY m.status = 'pending_review' DESC, m.id DESC
                    LIMIT {PER_PAGE} OFFSET {offset}) t), '[]'))"
        )
        .scalar::<Value>()
        .await?;
        decode_page(rows, filter.page)
    }

    async fn pending_count(&self) -> Result<i64, AppError> {
        Ok(
            db::query!("SELECT count(*) FROM free_trial_claims WHERE status = 'pending_review'")
                .scalar::<i64>()
                .await?
                .unwrap_or(0),
        )
    }

    async fn latest(&self, user_id: u64) -> Result<Option<ClaimSummary>, AppError> {
        let row = db::query!(
            "SELECT json_build_object('code', code, 'product_id', product_id, 'product_name', product_name,
                'status', status, 'reject_reason', reject_reason, 'submitted_at', created_at)
             FROM free_trial_claims WHERE user_id = {user_id}
             ORDER BY status IN ('approved', 'pending_review') DESC, id DESC LIMIT 1"
        )
        .scalar::<Value>()
        .await?;
        decode(row)
    }

    async fn insert(&self, claim: &NewClaim<'_>) -> Result<u64, AppError> {
        let code = next_code(&format!("CLM-{:02}", laravel::now().year() % 100)).await?;
        let (user_id, product_id, name) = (claim.user_id, claim.product_id, claim.product_name);
        let contents = serde_json::json!(claim.content_ids);
        let id = db::query!(
            "INSERT INTO free_trial_claims (code, user_id, product_id, product_name, content_ids)
             VALUES ({code}, {user_id}, {product_id}, {name}, {contents}) RETURNING id"
        )
        .scalar::<u64>()
        .await
        .map_err(|error| {
            if db::is_unique_violation(&error) {
                AppError::invalid("Klaim kamu sudah terkirim.")
            } else {
                error.into()
            }
        })?
        .ok_or_else(|| AppError::system("klaim tidak terbuat"))?;
        for proof in claim.proofs {
            let (kind, path, mime, size) = (proof.kind, &proof.path, proof.mime, proof.size);
            db::query!(
                "INSERT INTO claim_proofs (claim_id, kind, path, mime, size)
                 VALUES ({id}, {kind}, {path}, {mime}, {size})"
            )
            .insert()
            .await?;
        }
        Ok(id)
    }

    async fn lock(&self, id: u64) -> Result<ClaimState, AppError> {
        db::query!("SELECT id FROM free_trial_claims WHERE id = {id} FOR UPDATE")
            .scalar::<u64>()
            .await?
            .ok_or(AppError::NotFound)?;
        let row = db::query!(
            "SELECT json_build_object('status', status, 'user_id', user_id, 'product_id', product_id,
                'content_ids', content_ids) FROM free_trial_claims WHERE id = {id}"
        )
        .scalar::<Value>()
        .await?;
        decode(row)
    }

    async fn review(&self, id: u64, status: &str, reason: Option<&str>, by: u64) -> Result<(), AppError> {
        db::query!(
            "UPDATE free_trial_claims SET status = {status}, reject_reason = {reason}, reviewed_by = {by},
                reviewed_at = now() WHERE id = {id}"
        )
        .update()
        .await?;
        Ok(())
    }
}

/// Bukti klaim dihapus 90 hari setelah diperiksa. Catatan klaimnya tetap ada.
pub async fn purge_old_proofs() -> laravel::Result<()> {
    let paths = db::query!(
        "DELETE FROM claim_proofs p USING free_trial_claims f
         WHERE f.id = p.claim_id AND f.reviewed_at < now() - interval '90 days' RETURNING p.path"
    )
    .select_as::<String>()
    .await?;
    for path in paths {
        if let Err(error) = storage::delete(&path).await {
            tracing::warn!(%error, %path, "bukti klaim gagal dihapus");
        }
    }
    Ok(())
}
