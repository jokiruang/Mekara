use std::collections::HashMap;
use std::collections::hash_map::Entry;

use super::ports::{AnswerInput, Attempt, DomainScore, ExamRepository, Graded, SavedAnswer, SectionScore};
use crate::backend::access::application::AccessRepository;
use crate::backend::content::application::{Domain, PublishedContent, Section};
use crate::backend::exam::domain::{
    GRACE_SECS, MAX_ATTEMPTS, Mode, SectionStatus, TimedSection, Timeline, accuracy, is_answer,
};
use crate::shared::AppError;
use crate::shared::db::atomic;

pub struct ExamService<'a, E, C, A> {
    exams: &'a E,
    contents: &'a C,
    access: &'a A,
}

fn elsewhere() -> AppError {
    AppError::invalid("Ujian ini sedang dibuka di perangkat lain.")
}

impl<'a, E: ExamRepository, C: PublishedContent, A: AccessRepository> ExamService<'a, E, C, A> {
    pub fn new(exams: &'a E, contents: &'a C, access: &'a A) -> Self {
        Self {
            exams,
            contents,
            access,
        }
    }

    /// `shuffle` mengacak urutan subtes simulasi. Diberikan dari luar supaya bisa dites.
    pub async fn start(
        &self,
        user_id: u64,
        content_id: u64,
        token: &str,
        now: i64,
        shuffle: impl FnOnce(&mut Vec<TimedSection>) + Send,
    ) -> Result<u64, AppError> {
        self.exams.lock_student(user_id).await?;
        self.ensure_unlocked(user_id, content_id, now).await?;
        if !self.access.has_access(user_id, content_id).await? {
            return Err(AppError::Forbidden);
        }
        if let Some(open) = self.exams.open_id(user_id, content_id).await? {
            return Ok(open);
        }
        let used = self.exams.count(user_id, content_id).await?;
        if used >= MAX_ATTEMPTS {
            return Err(AppError::invalid(format!(
                "Kesempatan mengerjakan sudah habis ({MAX_ATTEMPTS} kali)."
            )));
        }
        let published = self.contents.published(content_id).await?;
        let mode = Mode::parse(&published.category).ok_or_else(|| AppError::system("kategori konten tidak dikenal"))?;
        let mut sections: Vec<TimedSection> = self
            .contents
            .version(published.version_id)
            .await?
            .iter()
            .map(|section| TimedSection {
                section_id: section.id.unwrap_or_default(),
                duration_secs: i64::from(section.duration_minutes) * 60,
                status: SectionStatus::Waiting,
                starts_at: None,
                deadline_at: None,
                finished_at: None,
            })
            .collect();
        if mode == Mode::Simulasi {
            shuffle(&mut sections);
        }
        let mut timeline = Timeline {
            mode,
            transition_secs: i64::from(published.transition_seconds),
            sections,
        };
        timeline.begin(now);
        self.exams
            .insert(
                user_id,
                content_id,
                published.version_id,
                used + 1,
                &published.category,
                token,
                &timeline,
            )
            .await
    }

    /// Hanya satu ujian boleh mengunci akun. Di sela subtes latihan, akun tidak terkunci.
    async fn ensure_unlocked(&self, user_id: u64, content_id: u64, now: i64) -> Result<(), AppError> {
        let Some(id) = self.exams.locked_id(user_id).await? else {
            return Ok(());
        };
        let attempt = self.advance(id, now).await?;
        if attempt.content_id != content_id && attempt.timeline.active().is_some() {
            return Err(AppError::invalid(format!(
                "Selesaikan dulu ujian {} yang masih berjalan.",
                attempt.title
            )));
        }
        Ok(())
    }

    /// Ujian yang sedang mengunci akun saat ini, kalau ada.
    pub async fn locking(&self, user_id: u64, now: i64) -> Result<Option<u64>, AppError> {
        let Some(id) = self.exams.locked_id(user_id).await? else {
            return Ok(None);
        };
        let attempt = self.current(id, user_id, now).await?;
        Ok(attempt.timeline.active().map(|_| id))
    }

    /// Ambil percobaan milik siswa dengan jadwal yang sudah dikejar sampai `now`.
    pub async fn current(&self, id: u64, user_id: u64, now: i64) -> Result<Attempt, AppError> {
        let attempt = self.exams.find(id).await?;
        if attempt.user_id != user_id {
            return Err(AppError::NotFound);
        }
        let mut probe = attempt.timeline.clone();
        if attempt.finished || !probe.catch_up(now, GRACE_SECS) {
            return Ok(attempt);
        }
        atomic(self.advance(id, now)).await
    }

    async fn advance(&self, id: u64, now: i64) -> Result<Attempt, AppError> {
        let mut attempt = self.exams.lock(id).await?;
        if !attempt.finished && attempt.timeline.catch_up(now, GRACE_SECS) {
            self.persist(&mut attempt, true).await?;
        }
        Ok(attempt)
    }

    async fn persist(&self, attempt: &mut Attempt, automatic: bool) -> Result<(), AppError> {
        self.exams.save_timeline(attempt.id, &attempt.timeline).await?;
        if attempt.timeline.is_complete() {
            self.grade(attempt.id, attempt.version_id, automatic).await?;
            attempt.finished = true;
        }
        Ok(())
    }

    async fn own(&self, id: u64, user_id: u64, token: &str, now: i64) -> Result<Attempt, AppError> {
        let attempt = self.advance(id, now).await?;
        if attempt.user_id != user_id {
            return Err(AppError::NotFound);
        }
        if attempt.timeline.active().is_some() && attempt.device_token != token {
            return Err(elsewhere());
        }
        Ok(attempt)
    }

    pub async fn open_section(
        &self,
        id: u64,
        user_id: u64,
        token: &str,
        section_id: u64,
        now: i64,
    ) -> Result<(), AppError> {
        self.exams.lock_student(user_id).await?;
        let mut attempt = self.own(id, user_id, token, now).await?;
        self.ensure_unlocked(user_id, attempt.content_id, now).await?;
        if !self.access.has_access(user_id, attempt.content_id).await? {
            return Err(AppError::Forbidden);
        }
        if attempt.finished || !attempt.timeline.open(section_id, now) {
            return Err(AppError::invalid("Subtes ini tidak bisa dibuka sekarang."));
        }
        self.exams.set_device(id, token).await?;
        self.persist(&mut attempt, false).await
    }

    /// Diam kalau subtesnya sudah ditutup lebih dulu oleh waktu, supaya klik ganda tidak menutup dua subtes.
    pub async fn finish_section(
        &self,
        id: u64,
        user_id: u64,
        token: &str,
        section_id: u64,
        now: i64,
    ) -> Result<(), AppError> {
        let mut attempt = self.own(id, user_id, token, now).await?;
        let is_active = attempt.timeline.active().is_some_and(|s| s.section_id == section_id);
        if !attempt.finished && is_active && attempt.timeline.finish_active(now) {
            self.persist(&mut attempt, false).await?;
        }
        Ok(())
    }

    pub async fn save_answers(
        &self,
        id: u64,
        user_id: u64,
        token: &str,
        answers: &[AnswerInput],
    ) -> Result<(), AppError> {
        if answers.len() > 200 || !answers.iter().all(|a| is_answer(&a.answer) && a.revision >= 0) {
            return Err(AppError::invalid("Bentuk jawaban tidak sesuai."));
        }
        if !self.exams.save_answers(id, user_id, token, answers).await? {
            return Err(AppError::invalid(
                "Jawaban tidak tersimpan. Subtes sudah ditutup atau ujian dibuka di perangkat lain.",
            ));
        }
        Ok(())
    }

    pub async fn take_over(&self, id: u64, user_id: u64, token: &str, now: i64) -> Result<(), AppError> {
        let attempt = self.advance(id, now).await?;
        if attempt.user_id != user_id {
            return Err(AppError::NotFound);
        }
        self.exams.set_device(id, token).await
    }

    async fn grade(&self, id: u64, version_id: u64, automatic: bool) -> Result<(), AppError> {
        let sections = self.contents.version(version_id).await?;
        self.grade_with(id, version_id, &sections, automatic).await
    }

    async fn grade_with(
        &self,
        id: u64,
        version_id: u64,
        sections: &[Section],
        automatic: bool,
    ) -> Result<(), AppError> {
        let excluded = self.exams.excluded(version_id).await?;
        let answers: HashMap<u64, _> = self
            .exams
            .answers(id)
            .await?
            .into_iter()
            .map(|answer| (answer.question_id, answer.answer))
            .collect();
        let (graded, scores) = score(sections, &answers, &excluded);
        self.exams.save_result(id, &graded, &scores, automatic).await
    }

    /// Kerjakan antrean nilai yang perlu dihitung ulang setelah kunci dikoreksi atau soal dibatalkan.
    pub async fn regrade_pending(&self) -> Result<(), AppError> {
        let mut versions: HashMap<u64, Vec<Section>> = HashMap::new();
        for (id, version_id) in self.exams.awaiting_regrade().await? {
            let sections = match versions.entry(version_id) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(entry) => entry.insert(self.contents.version(version_id).await?),
            };
            let graded = atomic(async {
                self.exams.lock(id).await?;
                self.grade_with(id, version_id, sections, false).await
            })
            .await;
            if let Err(error) = graded {
                tracing::error!(%error, attempt_id = id, "nilai gagal dihitung ulang");
            }
        }
        Ok(())
    }

    /// Dipanggil penjadwal untuk ujian yang ditinggalkan.
    pub async fn close_overdue(&self, now: i64) -> Result<(), AppError> {
        for id in self.exams.overdue().await? {
            if let Err(error) = atomic(self.advance(id, now)).await {
                tracing::error!(%error, attempt_id = id, "ujian lewat waktu gagal ditutup");
            }
        }
        Ok(())
    }
}

/// Versi soal yang dikerjakan sudah beku, jadi domainnya tidak berubah walau soalnya direvisi kemudian.
/// Domain tanpa soal tidak ikut dikembalikan.
pub fn domain_scores(section: &Section, answers: &[SavedAnswer], excluded: &[u64]) -> Vec<DomainScore> {
    let results: HashMap<u64, Option<bool>> = answers.iter().map(|a| (a.question_id, a.is_correct)).collect();
    [Domain::Saintek, Domain::Soshum]
        .into_iter()
        .filter_map(|domain| {
            let (mut correct, mut wrong, mut blank) = (0, 0, 0);
            for question in section.questions.iter().filter(|q| q.domain == Some(domain)) {
                let id = question.id.unwrap_or_default();
                if excluded.contains(&id) {
                    continue;
                }
                match results.get(&id).copied().flatten() {
                    Some(true) => correct += 1,
                    Some(false) => wrong += 1,
                    None => blank += 1,
                }
            }
            let accuracy = accuracy(correct, correct + wrong + blank);
            accuracy.is_some().then_some(DomainScore {
                domain: domain.as_str(),
                correct,
                wrong,
                blank,
                accuracy,
            })
        })
        .collect()
}

fn score(
    sections: &[Section],
    answers: &HashMap<u64, Option<serde_json::Value>>,
    excluded: &[u64],
) -> (Vec<Graded>, Vec<SectionScore>) {
    let mut graded = Vec::new();
    let mut scores = Vec::with_capacity(sections.len());
    for section in sections {
        let mut score = SectionScore {
            section_id: section.id.unwrap_or_default(),
            ..SectionScore::default()
        };
        for question in &section.questions {
            let question_id = question.id.unwrap_or_default();
            if excluded.contains(&question_id) {
                graded.push(Graded {
                    question_id,
                    is_correct: None,
                });
                continue;
            }
            let is_correct = question.grade(answers.get(&question_id).and_then(Option::as_ref));
            match is_correct {
                Some(true) => score.correct += 1,
                Some(false) => score.wrong += 1,
                None => score.blank += 1,
            }
            graded.push(Graded {
                question_id,
                is_correct,
            });
        }
        scores.push(score);
    }
    (graded, scores)
}
