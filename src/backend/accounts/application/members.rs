use std::future::Future;

use serde::{Deserialize, Serialize};

use crate::backend::accounts::domain::{AccountStatus, User};
use crate::shared::{AppError, Page};

#[derive(Debug, Default)]
pub struct MemberFilter {
    pub q: String,
    pub source: String,
    pub status: String,
    pub page: u32,
    pub limit: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StudentListItem {
    pub id: u64,
    pub code: String,
    pub name: String,
    pub email: String,
    pub school: Option<String>,
    pub domicile: Option<String>,
    pub source: Option<String>,
    pub status: String,
    pub registered_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StudentAccess {
    pub entitlement_id: u64,
    pub source: String,
    pub content_title: String,
    pub attempts_left: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StudentDetail {
    pub registered_at: String,
    pub last_login_at: Option<String>,
    pub paid_total_idr: i64,
    pub accesses: Vec<StudentAccess>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AdminListItem {
    pub id: u64,
    pub code: String,
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub role: String,
    pub status: String,
    pub is_self: bool,
}

pub type Member = User;

pub struct Profile<'a> {
    pub name: &'a str,
    pub school: &'a str,
    pub domicile: &'a str,
}

pub trait MemberRepository: Send + Sync {
    fn students(&self, filter: &MemberFilter) -> impl Future<Output = Result<Page<StudentListItem>, AppError>> + Send;
    fn student(&self, id: u64) -> impl Future<Output = Result<StudentDetail, AppError>> + Send;
    fn admins(
        &self,
        filter: &MemberFilter,
        viewer: u64,
    ) -> impl Future<Output = Result<Page<AdminListItem>, AppError>> + Send;
    fn lock(&self, id: u64) -> impl Future<Output = Result<Member, AppError>> + Send;
    /// Kunci semua Superadmin aktif lalu hitung, supaya dua penonaktifan bersamaan tidak lolos.
    fn active_superadmins(&self) -> impl Future<Output = Result<i64, AppError>> + Send;
    fn set_status(&self, id: u64, status: AccountStatus) -> impl Future<Output = Result<(), AppError>> + Send;
    /// Cabut role internal, termasuk undangan yang belum dipakai supaya login berikutnya tidak menaikkannya lagi.
    fn demote(&self, member: &Member) -> impl Future<Output = Result<(), AppError>> + Send;
    /// Pesanan, akses, klaim, ujian, laporan, atau berkas yang harus tetap punya pemilik.
    fn has_history(&self, id: u64) -> impl Future<Output = Result<bool, AppError>> + Send;
    fn delete(&self, id: u64) -> impl Future<Output = Result<(), AppError>> + Send;
    fn end_sessions(&self, id: u64) -> impl Future<Output = Result<(), AppError>> + Send;
    fn save_profile(&self, id: u64, profile: &Profile<'_>) -> impl Future<Output = Result<(), AppError>> + Send;
    /// Sumber hanya disimpan sekali, pada onboarding pertama.
    fn onboard(&self, id: u64, source: &str, note: &str) -> impl Future<Output = Result<(), AppError>> + Send;
}
