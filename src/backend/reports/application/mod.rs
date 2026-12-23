use std::future::Future;

use serde::{Deserialize, Serialize};

use crate::backend::content::application::PublishedContent;
use crate::backend::exam::application::ExamRepository;
use crate::backend::reports::domain::{KINDS, ReportStatus};
use crate::shared::{AppError, Page};

#[derive(Debug, Default)]
pub struct ReportFilter {
    pub q: String,
    pub kind: String,
    pub status: String,
    pub page: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ReportListItem {
    pub id: u64,
    pub question_id: u64,
    pub content_id: u64,
    pub content_title: String,
    pub location: String,
    pub question_body: String,
    #[serde(default)]
    pub current_key: String,
    pub excluded: bool,
    pub kind: String,
    pub note: String,
    pub user_name: String,
    pub status: String,
    pub resolution_note: Option<String>,
    pub created_at: String,
}

pub trait ReportRepository: Send + Sync {
    fn list(&self, filter: &ReportFilter) -> impl Future<Output = Result<Page<ReportListItem>, AppError>> + Send;
    fn insert(
        &self,
        question_id: u64,
        user_id: u64,
        kind: &str,
        note: &str,
    ) -> impl Future<Output = Result<u64, AppError>> + Send;
    fn set_status(
        &self,
        id: u64,
        status: ReportStatus,
        note: &str,
        by: u64,
    ) -> impl Future<Output = Result<bool, AppError>> + Send;
    fn exclude(&self, question_id: u64) -> impl Future<Output = Result<bool, AppError>> + Send;
}

pub struct ReportService<'a, R, C, E> {
    reports: &'a R,
    contents: &'a C,
    exams: &'a E,
}

impl<'a, R: ReportRepository, C: PublishedContent, E: ExamRepository> ReportService<'a, R, C, E> {
    pub fn new(reports: &'a R, contents: &'a C, exams: &'a E) -> Self {
        Self {
            reports,
            contents,
            exams,
        }
    }

    pub async fn list(&self, filter: &ReportFilter) -> Result<Page<ReportListItem>, AppError> {
        let mut page = self.reports.list(filter).await?;
        for report in &mut page.items {
            report.current_key = self.contents.question_by_id(report.question_id).await?.key_text();
        }
        Ok(page)
    }

    pub async fn submit(&self, user_id: u64, question_id: u64, kind: &str, note: &str) -> Result<u64, AppError> {
        if !KINDS.contains(&kind) || note.chars().count() > 1000 {
            return Err(AppError::invalid("Isi laporan tidak sesuai."));
        }
        if !self.exams.reviewed_question(user_id, question_id).await? {
            return Err(AppError::NotFound);
        }
        self.reports.insert(question_id, user_id, kind, note.trim()).await
    }

    /// Menutup laporan tidak menyentuh nilai. Nilai hanya berubah lewat koreksi kunci atau pembatalan soal.
    pub async fn handle(&self, id: u64, status: &str, note: &str, by: u64) -> Result<(), AppError> {
        let status = ReportStatus::parse(status).ok_or_else(|| AppError::invalid("Status laporan tidak dikenal."))?;
        let note = note.trim();
        if status.is_closed() && note.is_empty() {
            return Err(AppError::invalid(
                "Catatan penanganan wajib diisi sebelum laporan ditutup.",
            ));
        }
        if note.chars().count() > 1000 {
            return Err(AppError::invalid("Catatan maksimal 1.000 karakter."));
        }
        if self.reports.set_status(id, status, note, by).await? {
            Ok(())
        } else {
            Err(AppError::NotFound)
        }
    }

    /// Kembalikan kunci lama dan jumlah percobaan yang akan dihitung ulang.
    pub async fn correct_key(&self, question_id: u64, key: &str) -> Result<(String, u64), AppError> {
        let mut question = self.contents.question_by_id(question_id).await?;
        let before = question.key_text();
        question.set_key(key)?;
        let problems = question.problems();
        if !problems.is_empty() {
            return Err(AppError::Invalid(problems));
        }
        if question.key_text() == before {
            return Err(AppError::invalid("Kunci baru sama dengan kunci sekarang."));
        }
        self.contents.replace_key(question_id, &question).await?;
        Ok((before, self.exams.mark_regrade(question_id).await?))
    }

    pub async fn exclude(&self, question_id: u64) -> Result<u64, AppError> {
        if !self.reports.exclude(question_id).await? {
            return Err(AppError::invalid("Soal ini sudah dibatalkan."));
        }
        self.exams.mark_regrade(question_id).await
    }
}
