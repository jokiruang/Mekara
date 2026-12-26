use std::future::Future;

use serde::{Deserialize, Serialize};

use super::import::{ImportPreview, ParsedQuestion};
use crate::backend::content::domain::{Content, Question, Section};
use crate::shared::{AppError, Page};

#[derive(Debug, Default, Clone)]
pub struct ContentFilter {
    pub q: String,
    pub category: String,
    pub status: String,
    pub product: String,
    pub domain: String,
    pub page: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ContentListItem {
    pub id: u64,
    pub code: String,
    pub title: String,
    pub category: String,
    pub product: Option<String>,
    pub question_count: i64,
    pub duration_minutes: i64,
    pub status: String,
    pub revising: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Slot {
    pub id: u64,
    pub complete: bool,
    pub domain: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SectionSlots {
    pub id: u64,
    pub subtest: String,
    pub question_target: u32,
    pub duration_minutes: u32,
    pub saintek_target: Option<u32>,
    pub questions: Vec<Slot>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ContentUsage {
    pub id: u64,
    pub title: String,
    pub deletable: bool,
    pub archived: bool,
    /// Alasan tidak bisa dihapus. Kosong bila bisa.
    pub reason: String,
}

#[derive(Debug, Default, Serialize)]
pub struct BulkSummary {
    pub deletable: Vec<String>,
    pub archivable: Vec<String>,
    /// Sudah diarsipkan dan tidak bisa dihapus.
    pub kept: Vec<String>,
}

pub trait ContentRepository: Send + Sync {
    fn list(&self, filter: &ContentFilter) -> impl Future<Output = Result<Page<ContentListItem>, AppError>> + Send;
    fn code(&self, id: u64) -> impl Future<Output = Result<String, AppError>> + Send;
    fn insert(&self, content: &Content, by: u64) -> impl Future<Output = Result<u64, AppError>> + Send;
    /// Kunci baris konten, lalu muat versi kerja (atau versi terbit kalau tidak ada draft).
    fn lock(&self, id: u64) -> impl Future<Output = Result<Content, AppError>> + Send;
    fn find(&self, id: u64) -> impl Future<Output = Result<Content, AppError>> + Send;
    fn slots(&self, id: u64) -> impl Future<Output = Result<Vec<SectionSlots>, AppError>> + Send;
    fn save_info(&self, content: &Content) -> impl Future<Output = Result<(), AppError>> + Send;
    fn question(&self, content_id: u64, id: u64) -> impl Future<Output = Result<Question, AppError>> + Send;
    fn save_question(
        &self,
        section_id: u64,
        id: Option<u64>,
        question: &Question,
    ) -> impl Future<Output = Result<u64, AppError>> + Send;
    fn delete_questions(&self, content_id: u64, ids: &[u64]) -> impl Future<Output = Result<(), AppError>> + Send;
    fn publish(&self, id: u64) -> impl Future<Output = Result<(), AppError>> + Send;
    fn copy_version(&self, from_content: u64, to_content: u64) -> impl Future<Output = Result<(), AppError>> + Send;
    fn archive(&self, id: u64) -> impl Future<Output = Result<(), AppError>> + Send;
    /// Kembali ke Siap bila pernah terbit, selain itu ke Draft.
    fn unarchive(&self, id: u64) -> impl Future<Output = Result<(), AppError>> + Send;
    /// Ikut mengeluarkan konten dari produknya.
    fn delete(&self, id: u64) -> impl Future<Output = Result<(), AppError>> + Send;
    fn usage(&self, ids: &[u64]) -> impl Future<Output = Result<Vec<ContentUsage>, AppError>> + Send;
    fn save_import(
        &self,
        content_id: u64,
        file_name: &str,
        preview: &ImportPreview,
        questions: &[ParsedQuestion],
        by: u64,
    ) -> impl Future<Output = Result<u64, AppError>> + Send;
    /// Ambil batch sekali saja; panggilan kedua mendapat `NotFound`.
    fn take_import(&self, batch_id: u64) -> impl Future<Output = Result<(u64, Vec<ParsedQuestion>), AppError>> + Send;
}

/// Versi beku untuk modul lain (ujian dan laporan). Kunci ikut termuat, jadi jangan diteruskan ke browser.
pub trait PublishedContent: Send + Sync {
    fn published(&self, content_id: u64) -> impl Future<Output = Result<Published, AppError>> + Send;
    fn version(&self, version_id: u64) -> impl Future<Output = Result<Vec<Section>, AppError>> + Send;
    fn question_by_id(&self, id: u64) -> impl Future<Output = Result<Question, AppError>> + Send;
    fn replace_key(&self, id: u64, question: &Question) -> impl Future<Output = Result<(), AppError>> + Send;
}

#[derive(Debug, Clone, Deserialize)]
pub struct Published {
    pub version_id: u64,
    pub title: String,
    pub category: String,
    pub transition_seconds: u32,
}

pub trait MediaLibrary: Send + Sync {
    fn exists(&self, path: &str) -> impl Future<Output = Result<bool, AppError>> + Send;
    /// Simpan gambar soal dan kembalikan path-nya.
    fn store(&self, bytes: Vec<u8>, by: u64) -> impl Future<Output = Result<String, AppError>> + Send;
}
