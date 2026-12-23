use std::future::Future;

use serde::{Deserialize, Serialize};

use crate::backend::access::domain::Source;
use crate::shared::{AppError, Page};

#[derive(Debug, Default)]
pub struct AccessFilter {
    pub q: String,
    pub source: String,
    pub status: String,
    pub page: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AccessListItem {
    pub id: u64,
    pub user_name: String,
    pub user_email: String,
    pub content_title: String,
    pub content_code: String,
    pub source: String,
    pub reason: Option<String>,
    pub granted_by: Option<String>,
    pub created_at: String,
    pub revoked_at: Option<String>,
    pub revoke_reason: Option<String>,
}

pub trait AccessRepository: Send + Sync {
    fn list(&self, filter: &AccessFilter) -> impl Future<Output = Result<Page<AccessListItem>, AppError>> + Send;
    fn grant(
        &self,
        user_id: u64,
        content_ids: &[u64],
        source: Source,
        product_id: Option<u64>,
        by: Option<u64>,
        reason: Option<&str>,
    ) -> impl Future<Output = Result<u64, AppError>> + Send;
    /// Kunci satu akses aktif dan kembalikan jenis sumbernya.
    fn lock_active(&self, id: u64) -> impl Future<Output = Result<String, AppError>> + Send;
    fn revoke(&self, id: u64, by: u64, reason: &str) -> impl Future<Output = Result<(), AppError>> + Send;
    fn revoke_source(
        &self,
        source: Source,
        by: Option<u64>,
        reason: &str,
    ) -> impl Future<Output = Result<(), AppError>> + Send;
    fn has_access(&self, user_id: u64, content_id: u64) -> impl Future<Output = Result<bool, AppError>> + Send;
    fn owned(&self, user_id: u64) -> impl Future<Output = Result<Vec<u64>, AppError>> + Send;
    fn student_id(&self, email: &str) -> impl Future<Output = Result<Option<u64>, AppError>> + Send;
}

#[derive(Debug, Default)]
pub struct ClaimFilter {
    pub q: String,
    pub status: String,
    pub product: String,
    pub page: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Proof {
    pub id: u64,
    pub kind: String,
    pub path: String,
}

#[derive(Debug, Deserialize)]
pub struct ClaimListItem {
    pub id: u64,
    pub code: String,
    pub user_name: String,
    pub user_email: String,
    pub product_name: String,
    pub status: String,
    pub reject_reason: Option<String>,
    pub reviewed_by: Option<String>,
    pub submitted_at: String,
    pub proofs: Vec<Proof>,
}

#[derive(Debug, Deserialize)]
pub struct ClaimState {
    pub status: String,
    pub user_id: u64,
    pub product_id: u64,
    pub content_ids: Vec<u64>,
}

/// Klaim terakhir milik siswa, untuk ditampilkan ke siswa itu sendiri.
#[derive(Debug, Serialize, Deserialize)]
pub struct ClaimSummary {
    pub code: String,
    pub product_id: u64,
    pub product_name: String,
    pub status: String,
    pub reject_reason: Option<String>,
    pub submitted_at: String,
}

pub struct NewProof {
    pub kind: &'static str,
    pub path: String,
    pub mime: &'static str,
    pub size: i64,
}

pub struct NewClaim<'a> {
    pub user_id: u64,
    pub product_id: u64,
    pub product_name: &'a str,
    pub content_ids: &'a [u64],
    pub proofs: &'a [NewProof],
}

pub trait ClaimRepository: Send + Sync {
    fn list(&self, filter: &ClaimFilter) -> impl Future<Output = Result<Page<ClaimListItem>, AppError>> + Send;
    fn pending_count(&self) -> impl Future<Output = Result<i64, AppError>> + Send;
    fn latest(&self, user_id: u64) -> impl Future<Output = Result<Option<ClaimSummary>, AppError>> + Send;
    fn insert(&self, claim: &NewClaim<'_>) -> impl Future<Output = Result<u64, AppError>> + Send;
    fn lock(&self, id: u64) -> impl Future<Output = Result<ClaimState, AppError>> + Send;
    fn review(
        &self,
        id: u64,
        status: &str,
        reason: Option<&str>,
        by: u64,
    ) -> impl Future<Output = Result<(), AppError>> + Send;
}
