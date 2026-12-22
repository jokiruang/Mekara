use super::error::ContentError;
use super::question::Question;
use super::types::{ContentKind, ContentMode, ContentStatus, SubtestType};

#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    pub subtest: SubtestType,
    pub duration_minutes: u32,
    pub questions: Vec<Question>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Content {
    pub id: Option<u64>,
    pub title: String,
    pub kind: ContentKind,
    pub mode: Option<ContentMode>,
    pub status: ContentStatus,
    pub is_trial_only: bool,
    pub sections: Vec<Section>,
}

impl Content {
    pub fn new_draft(title: &str, kind: ContentKind, mode: Option<ContentMode>) -> Result<Self, ContentError> {
        let title = title.trim();
        if title.is_empty() {
            return Err(ContentError::EmptyTitle);
        }
        Ok(Self {
            id: None,
            title: title.to_string(),
            kind,
            mode: if kind == ContentKind::Subtest { None } else { mode },
            status: ContentStatus::Draft,
            is_trial_only: false,
            sections: vec![],
        })
    }

    pub fn total_minutes(&self) -> u32 {
        self.sections.iter().map(|s| s.duration_minutes).sum()
    }

    pub fn total_questions(&self) -> usize {
        self.sections.iter().map(|s| s.questions.len()).sum()
    }

    fn ensure_editable(&self) -> Result<(), ContentError> {
        if self.status == ContentStatus::Archived {
            return Err(ContentError::Archived);
        }
        Ok(())
    }

    pub fn rename(&mut self, title: &str) -> Result<(), ContentError> {
        self.ensure_editable()?;
        let title = title.trim();
        if title.is_empty() {
            return Err(ContentError::EmptyTitle);
        }
        self.title = title.to_string();
        Ok(())
    }

    /// Konten Ready tetap boleh diedit, asal hasil editnya tetap lengkap.
    pub fn replace_sections(&mut self, sections: Vec<Section>) -> Result<(), ContentError> {
        self.ensure_editable()?;
        let previous = std::mem::replace(&mut self.sections, sections);
        if self.status == ContentStatus::Ready {
            let problems = self.readiness_problems();
            if !problems.is_empty() {
                self.sections = previous;
                return Err(ContentError::NotReady(problems));
            }
        }
        Ok(())
    }

    pub fn readiness_problems(&self) -> Vec<String> {
        let mut p = Vec::new();
        if self.kind == ContentKind::Tryout && self.mode.is_none() {
            p.push("tryout wajib punya mode latihan atau simulasi".to_string());
        }
        if self.kind == ContentKind::Subtest && self.sections.len() != 1 {
            p.push("konten subtes harus tepat 1 section".to_string());
        }
        if self.sections.is_empty() {
            p.push("belum ada section".to_string());
        }
        for (i, section) in self.sections.iter().enumerate() {
            let name = format!("section {} ({})", i + 1, section.subtest.as_str());
            if section.duration_minutes == 0 {
                p.push(format!("{name}: durasi harus lebih dari 0"));
            }
            if section.questions.is_empty() {
                p.push(format!("{name}: belum ada soal"));
            }
            for (j, question) in section.questions.iter().enumerate() {
                for problem in question.problems() {
                    p.push(format!("{name} soal {}: {problem}", j + 1));
                }
            }
        }
        p
    }

    pub fn mark_ready(&mut self) -> Result<(), ContentError> {
        self.ensure_editable()?;
        let problems = self.readiness_problems();
        if !problems.is_empty() {
            return Err(ContentError::NotReady(problems));
        }
        self.status = ContentStatus::Ready;
        Ok(())
    }

    pub fn archive(&mut self) {
        self.status = ContentStatus::Archived;
    }

    pub fn duplicate(&self) -> Self {
        Self {
            id: None,
            title: format!("{} (salinan)", self.title),
            status: ContentStatus::Draft,
            ..self.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::content::domain::question::fixtures::valid_pg;

    fn section(duration: u32) -> Section {
        Section {
            subtest: SubtestType::Pu,
            duration_minutes: duration,
            questions: vec![valid_pg()],
        }
    }

    fn tryout() -> Content {
        Content::new_draft("TO 1", ContentKind::Tryout, Some(ContentMode::Simulasi)).unwrap()
    }

    #[test]
    fn judul_kosong_ditolak() {
        assert_eq!(
            Content::new_draft("  ", ContentKind::Tryout, None),
            Err(ContentError::EmptyTitle)
        );
    }

    #[test]
    fn konten_lengkap_bisa_ready() {
        let mut c = tryout();
        c.replace_sections(vec![section(30), section(20)]).unwrap();
        c.mark_ready().unwrap();
        assert_eq!(c.status, ContentStatus::Ready);
        assert_eq!(c.total_minutes(), 50);
    }

    #[test]
    fn durasi_nol_tidak_bisa_ready() {
        let mut c = tryout();
        c.replace_sections(vec![section(0)]).unwrap();
        assert!(matches!(c.mark_ready(), Err(ContentError::NotReady(_))));
    }

    #[test]
    fn konten_ready_tidak_boleh_diedit_jadi_rusak() {
        let mut c = tryout();
        c.replace_sections(vec![section(30)]).unwrap();
        c.mark_ready().unwrap();
        assert!(c.replace_sections(vec![]).is_err());
        assert_eq!(c.sections.len(), 1);
    }

    #[test]
    fn konten_arsip_tidak_bisa_diubah() {
        let mut c = tryout();
        c.archive();
        assert_eq!(c.rename("Baru"), Err(ContentError::Archived));
    }

    #[test]
    fn duplikat_jadi_draft_baru() {
        let mut c = tryout();
        c.replace_sections(vec![section(30)]).unwrap();
        c.mark_ready().unwrap();
        let copy = c.duplicate();
        assert_eq!(copy.status, ContentStatus::Draft);
        assert_eq!(copy.id, None);
        assert_eq!(copy.title, "TO 1 (salinan)");
    }

    #[test]
    fn subtes_tidak_punya_mode() {
        let c = Content::new_draft("PU 1", ContentKind::Subtest, Some(ContentMode::Latihan)).unwrap();
        assert_eq!(c.mode, None);
    }
}
