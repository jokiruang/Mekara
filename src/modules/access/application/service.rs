use super::ports::{AccessRepository, ClaimRepository, ClaimState, NewClaim, NewProof};
use crate::modules::access::domain::{PROOF_KINDS, Source, may_revoke};
use crate::modules::catalog::application::ProductRepository;
use crate::shared::AppError;

pub struct AccessService<'a, R> {
    repo: &'a R,
}

impl<'a, R: AccessRepository> AccessService<'a, R> {
    pub fn new(repo: &'a R) -> Self {
        Self { repo }
    }

    pub async fn grant_manual(
        &self,
        email: &str,
        content_ids: &[u64],
        product_id: Option<u64>,
        by: u64,
        reason: &str,
    ) -> Result<u64, AppError> {
        let user_id = self
            .repo
            .student_id(&email.trim().to_lowercase())
            .await?
            .ok_or_else(|| AppError::invalid("Siswa dengan email itu tidak ditemukan."))?;
        let granted = self
            .repo
            .grant(user_id, content_ids, Source::Manual, product_id, Some(by), Some(reason))
            .await?;
        if granted == 0 {
            return Err(AppError::invalid(
                "Siswa ini sudah punya akses manual ke semua konten itu.",
            ));
        }
        Ok(user_id)
    }

    /// Aman dipanggil berulang untuk sumber yang sama: akses yang sudah ada tidak digandakan.
    pub async fn grant_purchase(
        &self,
        order_id: u64,
        user_id: u64,
        product_id: u64,
        content_ids: &[u64],
    ) -> Result<(), AppError> {
        self.repo
            .grant(
                user_id,
                content_ids,
                Source::Purchase(order_id),
                Some(product_id),
                None,
                None,
            )
            .await?;
        Ok(())
    }

    pub async fn revoke_purchase(&self, order_id: u64, by: Option<u64>, reason: &str) -> Result<(), AppError> {
        self.repo.revoke_source(Source::Purchase(order_id), by, reason).await
    }

    pub async fn revoke(&self, id: u64, is_superadmin: bool, by: u64, reason: &str) -> Result<(), AppError> {
        may_revoke(&self.repo.lock_active(id).await?, is_superadmin)?;
        self.repo.revoke(id, by, reason).await
    }
}

pub struct ClaimService<'a, C, A, P> {
    claims: &'a C,
    access: &'a A,
    products: &'a P,
}

impl<'a, C: ClaimRepository, A: AccessRepository, P: ProductRepository> ClaimService<'a, C, A, P> {
    pub fn new(claims: &'a C, access: &'a A, products: &'a P) -> Self {
        Self {
            claims,
            access,
            products,
        }
    }

    /// Dicek sebelum bukti diunggah, supaya berkas tidak tersimpan percuma.
    pub async fn ensure_can_claim(&self, user_id: u64, product_id: u64) -> Result<(), AppError> {
        let offer = self.products.offer(product_id).await?;
        if !offer.published || offer.price_idr != 0 {
            return Err(AppError::NotFound);
        }
        match self.claims.latest(user_id).await?.map(|claim| claim.status) {
            Some(status) if status == "pending_review" => {
                Err(AppError::invalid("Klaim kamu masih diperiksa. Tunggu hasilnya dulu."))
            }
            Some(status) if status == "approved" => Err(AppError::invalid(
                "Klaim gratis hanya berlaku sekali untuk setiap akun.",
            )),
            _ => Ok(()),
        }
    }

    pub async fn submit(&self, user_id: u64, product_id: u64, proofs: &[NewProof]) -> Result<u64, AppError> {
        self.ensure_can_claim(user_id, product_id).await?;
        if !PROOF_KINDS.iter().all(|kind| proofs.iter().any(|p| p.kind == *kind)) {
            return Err(AppError::invalid(
                "Lengkapi 5 bukti share grup dan 1 bukti Instagram Story.",
            ));
        }
        let offer = self.products.offer(product_id).await?;
        self.claims
            .insert(&NewClaim {
                user_id,
                product_id,
                product_name: &offer.name,
                content_ids: &offer.content_ids,
                proofs,
            })
            .await
    }

    async fn lock_pending(&self, id: u64) -> Result<ClaimState, AppError> {
        let claim = self.claims.lock(id).await?;
        if claim.status != "pending_review" {
            return Err(AppError::invalid("Klaim ini sudah diperiksa. Muat ulang halaman."));
        }
        Ok(claim)
    }

    pub async fn approve(&self, id: u64, by: u64) -> Result<(), AppError> {
        let claim = self.lock_pending(id).await?;
        self.claims.review(id, "approved", None, by).await?;
        self.access
            .grant(
                claim.user_id,
                &claim.content_ids,
                Source::Claim(id),
                Some(claim.product_id),
                Some(by),
                None,
            )
            .await?;
        Ok(())
    }

    pub async fn reject(&self, id: u64, by: u64, reason: &str) -> Result<(), AppError> {
        let reason = reason.trim();
        if reason.is_empty() {
            return Err(AppError::invalid("Alasan wajib diisi."));
        }
        self.lock_pending(id).await?;
        self.claims.review(id, "rejected", Some(reason), by).await
    }
}
