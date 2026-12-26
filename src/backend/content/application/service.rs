use std::collections::HashMap;

use super::import::{ImportFile, ImportPreview, parse_rows};
use super::ports::{BulkSummary, ContentRepository, ContentUsage, MediaLibrary};
use crate::backend::content::domain::{Category, Content, ContentError, ContentStatus, Question, Section, SubtestType};
use crate::shared::AppError;

pub struct ContentService<'a, R, M> {
    repo: &'a R,
    media: &'a M,
}

impl<'a, R: ContentRepository, M: MediaLibrary> ContentService<'a, R, M> {
    pub fn new(repo: &'a R, media: &'a M) -> Self {
        Self { repo, media }
    }

    pub async fn create(
        &self,
        title: &str,
        category: Category,
        note: &str,
        transition_seconds: u32,
        sections: Vec<Section>,
        by: u64,
    ) -> Result<u64, AppError> {
        let mut content = Content::new_draft(title, category, sections)?;
        content.internal_note = note.trim().chars().take(500).collect();
        content.transition_seconds = transition_seconds.min(300);
        self.repo.insert(&content, by).await
    }

    pub async fn update(
        &self,
        id: u64,
        title: &str,
        note: &str,
        transition_seconds: u32,
        sections: Vec<Section>,
    ) -> Result<(), AppError> {
        let mut content = self.repo.lock(id).await?;
        // LBI boleh diganti LIP. Domain soalnya masih kosong, jadi tiap soal harus ditinjau sebelum terbit.
        let replaced = |s: &Section| {
            s.subtest.is_retired()
                && sections
                    .iter()
                    .any(|new| new.id == s.id && new.subtest == SubtestType::Lip)
        };
        let mut before: Vec<_> = content
            .sections
            .iter()
            .map(|s| (s.id, if replaced(s) { SubtestType::Lip } else { s.subtest }.as_str()))
            .collect();
        let mut after: Vec<_> = sections.iter().map(|s| (s.id, s.subtest.as_str())).collect();
        before.sort_unstable();
        after.sort_unstable();
        // Subtes tidak bisa ditambah atau dibuang di sini, supaya soal tidak ikut hilang diam-diam.
        if before != after {
            return Err(ContentError::InvalidSections.into());
        }
        content.configure(title, sections)?;
        content.internal_note = note.trim().chars().take(500).collect();
        content.transition_seconds = transition_seconds.min(300);
        self.repo.save_info(&content).await
    }

    pub async fn save_question(
        &self,
        content_id: u64,
        section_id: u64,
        id: Option<u64>,
        mut question: Question,
    ) -> Result<(u64, bool), AppError> {
        let content = self.repo.lock(content_id).await?;
        content.ensure_editable()?;
        let section = content
            .sections
            .iter()
            .find(|s| s.id == Some(section_id))
            .ok_or(AppError::NotFound)?;
        if !section.subtest.has_domain() {
            question.domain = None;
        } else if question.domain.is_none() {
            return Err(ContentError::MissingDomain.into());
        }
        if let Some(path) = &question.image_path
            && !self.media.exists(path).await?
        {
            return Err(AppError::invalid("Gambar tidak dikenal. Unggah ulang gambarnya."));
        }
        let id = self.repo.save_question(section_id, id, &question).await?;
        Ok((id, section.question_problems(&question).is_empty()))
    }

    pub async fn delete_questions(&self, content_id: u64, ids: &[u64]) -> Result<(), AppError> {
        self.repo.lock(content_id).await?.ensure_editable()?;
        self.repo.delete_questions(content_id, ids).await
    }

    pub async fn mark_ready(&self, id: u64) -> Result<(), AppError> {
        self.repo.lock(id).await?.mark_ready()?;
        self.repo.publish(id).await
    }

    pub async fn revise(&self, id: u64) -> Result<(), AppError> {
        self.repo.lock(id).await?.begin_revision()?;
        self.repo.copy_version(id, id).await
    }

    pub async fn duplicate(&self, id: u64, by: u64) -> Result<u64, AppError> {
        let source = self.repo.lock(id).await?;
        let title: String = source.title.chars().take(190).collect();
        let copy = Content {
            id: None,
            title: format!("{title} (salinan)"),
            status: ContentStatus::Draft,
            has_draft: true,
            sections: vec![],
            ..source
        };
        let copy_id = self.repo.insert(&copy, by).await?;
        self.repo.copy_version(id, copy_id).await?;
        Ok(copy_id)
    }

    pub async fn archive(&self, id: u64) -> Result<(), AppError> {
        self.repo.lock(id).await?;
        self.repo.archive(id).await
    }

    pub async fn unarchive(&self, id: u64) -> Result<(), AppError> {
        if self.repo.lock(id).await?.status != ContentStatus::Archived {
            return Err(AppError::invalid("Konten ini tidak sedang diarsipkan."));
        }
        self.repo.unarchive(id).await
    }

    pub async fn bulk_summary(&self, ids: &[u64]) -> Result<BulkSummary, AppError> {
        let mut summary = BulkSummary::default();
        for usage in self.repo.usage(ids).await? {
            if usage.deletable {
                summary.deletable.push(usage.title);
            } else {
                let line = format!("{} ({})", usage.title, usage.reason);
                if usage.archived {
                    summary.kept.push(line);
                } else {
                    summary.archivable.push(line);
                }
            }
        }
        Ok(summary)
    }

    /// Yang belum pernah dipakai siswa dihapus, sisanya diarsipkan. Pemakaiannya dicek ulang setelah dikunci.
    pub async fn bulk_remove(&self, ids: &[u64]) -> Result<Vec<ContentUsage>, AppError> {
        let mut ids = ids.to_vec();
        ids.sort_unstable();
        ids.dedup();
        for id in &ids {
            self.repo.lock(*id).await?;
        }
        let mut usages = self.repo.usage(&ids).await?;
        usages.retain(|usage| usage.deletable || !usage.archived);
        if usages.is_empty() {
            return Err(AppError::invalid("Konten ini sudah diarsipkan dan tidak bisa dihapus."));
        }
        for usage in &usages {
            if usage.deletable {
                self.repo.delete(usage.id).await?;
            } else {
                self.repo.archive(usage.id).await?;
            }
        }
        Ok(usages)
    }

    pub async fn preview_import(
        &self,
        content_id: u64,
        file_name: &str,
        mut file: ImportFile,
        by: u64,
    ) -> Result<ImportPreview, AppError> {
        let content = self.repo.find(content_id).await?;
        content.ensure_editable()?;
        let allowed: Vec<_> = content.sections.iter().map(|s| s.subtest).collect();
        let (mut preview, mut questions) = parse_rows(&file, &allowed);
        // File yang masih bermasalah tidak bisa dikonfirmasi, jadi gambarnya belum perlu disimpan.
        if preview.invalid == 0 {
            let mut stored: HashMap<String, String> = HashMap::new();
            for question in &mut questions {
                let Some(name) = question.image().map(str::to_lowercase) else {
                    continue;
                };
                if let Some(bytes) = file.images.remove(&name) {
                    stored.insert(name.clone(), self.media.store(bytes, by).await?);
                }
                question.set_image(stored.get(&name).cloned().ok_or(AppError::NotFound)?);
            }
        }
        preview.batch_id = self
            .repo
            .save_import(content_id, file_name, &preview, &questions, by)
            .await?;
        Ok(preview)
    }

    pub async fn confirm_import(&self, batch_id: u64) -> Result<(u64, usize), AppError> {
        let (content_id, questions) = self.repo.take_import(batch_id).await?;
        let content = self.repo.lock(content_id).await?;
        content.ensure_editable()?;
        for parsed in &questions {
            let (subtest, question) = parsed.build().map_err(AppError::Invalid)?;
            let section_id = content
                .sections
                .iter()
                .find(|s| s.subtest == subtest)
                .and_then(|s| s.id)
                .ok_or(ContentError::InvalidSections)?;
            self.repo.save_question(section_id, None, &question).await?;
        }
        Ok((content_id, questions.len()))
    }
}
