use std::future::Future;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::backend::exam::domain::Timeline;
use crate::shared::AppError;

#[derive(Debug, Clone)]
pub struct Attempt {
    pub id: u64,
    pub user_id: u64,
    pub content_id: u64,
    pub version_id: u64,
    pub title: String,
    pub mode: String,
    pub attempt_no: i32,
    pub finished: bool,
    pub device_token: String,
    pub timeline: Timeline,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnswerInput {
    pub question_id: u64,
    pub answer: Value,
    pub flagged: bool,
    /// Naik setiap perubahan di browser, supaya simpanan lama yang datang terlambat tidak menimpa yang baru.
    pub revision: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedAnswer {
    pub question_id: u64,
    pub answer: Option<Value>,
    pub flagged: bool,
    pub is_correct: Option<bool>,
    pub revision: i64,
}

#[derive(Debug, Serialize)]
pub struct Graded {
    pub question_id: u64,
    pub is_correct: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SectionScore {
    pub section_id: u64,
    pub correct: i64,
    pub wrong: i64,
    pub blank: i64,
}

/// Nilai satu domain LIP di dalam satu percobaan.
#[derive(Debug, PartialEq, Serialize)]
pub struct DomainScore {
    pub domain: &'static str,
    pub correct: i64,
    pub wrong: i64,
    pub blank: i64,
    pub accuracy: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AttemptRow {
    pub id: u64,
    pub attempt_no: i32,
    pub status: String,
    pub correct_count: Option<i64>,
    pub valid_count: Option<i64>,
    pub started_at: String,
    pub finished_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OwnedContent {
    pub id: u64,
    pub code: String,
    pub title: String,
    pub category: String,
    pub product_name: Option<String>,
    pub question_count: i64,
    pub duration_minutes: i64,
    pub attempts_used: i64,
    pub active_attempt_id: Option<u64>,
    pub best_accuracy: Option<f64>,
}

/// Percobaan pertama tiap konten. Pengulangan tidak dihitung supaya grafiknya jujur.
#[derive(Debug, Serialize, Deserialize)]
pub struct TrackerPoint {
    pub attempt_id: u64,
    pub title: String,
    pub category: String,
    pub finished_at: String,
    pub correct: i64,
    pub valid: i64,
    pub sections: Vec<TrackerSection>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TrackerSection {
    pub subtest: String,
    pub correct: i64,
    pub valid: i64,
}

/// Kabar singkat di Paket Saya: klaim, pembayaran, dan perubahan akses 14 hari terakhir.
#[derive(Debug, Serialize, Deserialize)]
pub struct Notice {
    pub kind: String,
    pub text: String,
    pub href: String,
    pub at: String,
}

pub trait ExamRepository: Send + Sync {
    /// Kunci akun siswa supaya dua klik "Mulai" tidak membuat dua percobaan.
    fn lock_student(&self, user_id: u64) -> impl Future<Output = Result<(), AppError>> + Send;
    /// Percobaan yang sedang mengunci akun, yaitu yang punya subtes aktif.
    fn locked_id(&self, user_id: u64) -> impl Future<Output = Result<Option<u64>, AppError>> + Send;
    /// Percobaan konten ini yang belum selesai.
    fn open_id(&self, user_id: u64, content_id: u64) -> impl Future<Output = Result<Option<u64>, AppError>> + Send;
    fn count(&self, user_id: u64, content_id: u64) -> impl Future<Output = Result<i64, AppError>> + Send;
    #[allow(clippy::too_many_arguments)]
    fn insert(
        &self,
        user_id: u64,
        content_id: u64,
        version_id: u64,
        attempt_no: i64,
        mode: &str,
        device_token: &str,
        timeline: &Timeline,
    ) -> impl Future<Output = Result<u64, AppError>> + Send;
    fn find(&self, id: u64) -> impl Future<Output = Result<Attempt, AppError>> + Send;
    fn lock(&self, id: u64) -> impl Future<Output = Result<Attempt, AppError>> + Send;
    fn save_timeline(&self, id: u64, timeline: &Timeline) -> impl Future<Output = Result<(), AppError>> + Send;
    fn set_device(&self, id: u64, token: &str) -> impl Future<Output = Result<(), AppError>> + Send;
    /// Simpan sekaligus. Jawaban di luar subtes aktif atau di luar waktu tidak ikut tersimpan.
    /// `false` bila tidak ada subtes aktif untuk perangkat ini.
    fn save_answers(
        &self,
        id: u64,
        user_id: u64,
        token: &str,
        answers: &[AnswerInput],
    ) -> impl Future<Output = Result<bool, AppError>> + Send;
    fn answers(&self, id: u64) -> impl Future<Output = Result<Vec<SavedAnswer>, AppError>> + Send;
    fn save_result(
        &self,
        id: u64,
        graded: &[Graded],
        scores: &[SectionScore],
        automatic: bool,
    ) -> impl Future<Output = Result<(), AppError>> + Send;
    fn scores(&self, id: u64) -> impl Future<Output = Result<Vec<SectionScore>, AppError>> + Send;
    /// Soal yang dibatalkan. Tidak dihitung benar, salah, maupun kosong.
    fn excluded(&self, version_id: u64) -> impl Future<Output = Result<Vec<u64>, AppError>> + Send;
    fn mark_regrade(&self, question_id: u64) -> impl Future<Output = Result<u64, AppError>> + Send;
    /// Id percobaan dan versinya, sebagian saja per panggilan.
    fn awaiting_regrade(&self) -> impl Future<Output = Result<Vec<(u64, u64)>, AppError>> + Send;
    fn overdue(&self) -> impl Future<Output = Result<Vec<u64>, AppError>> + Send;
    fn history(&self, user_id: u64, content_id: u64) -> impl Future<Output = Result<Vec<AttemptRow>, AppError>> + Send;
    fn owned(&self, user_id: u64) -> impl Future<Output = Result<Vec<OwnedContent>, AppError>> + Send;
    fn tracker(&self, user_id: u64) -> impl Future<Output = Result<Vec<TrackerPoint>, AppError>> + Send;
    fn reviewed_question(&self, user_id: u64, question_id: u64) -> impl Future<Output = Result<bool, AppError>> + Send;
    fn notices(&self, user_id: u64) -> impl Future<Output = Result<Vec<Notice>, AppError>> + Send;
    /// Versi terakhir yang diselesaikan siswa, kalau ia berhak mengunduh materinya.
    fn may_download(&self, user_id: u64, content_id: u64)
    -> impl Future<Output = Result<Option<u64>, AppError>> + Send;
    fn favorite_ids(&self, user_id: u64) -> impl Future<Output = Result<Vec<u64>, AppError>> + Send;
    /// Id soal dan judul kontennya, hanya untuk konten yang aksesnya masih aktif.
    fn favorites(&self, user_id: u64) -> impl Future<Output = Result<Vec<(u64, String)>, AppError>> + Send;
    fn toggle_favorite(&self, user_id: u64, question_id: u64) -> impl Future<Output = Result<bool, AppError>> + Send;
}
