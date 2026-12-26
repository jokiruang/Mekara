use std::collections::HashSet;

use super::error::ContentError;
use super::question::Question;
use super::types::{Category, ContentStatus, Domain, SubtestType};

#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    pub id: Option<u64>,
    pub subtest: SubtestType,
    pub question_target: u32,
    pub duration_minutes: u32,
    /// Jumlah soal Saintek di LIP, sisanya Soshum. `None` berarti campurannya bebas.
    pub saintek_target: Option<u32>,
    pub questions: Vec<Question>,
}

impl Section {
    pub fn question_problems(&self, question: &Question) -> Vec<String> {
        let mut problems = question.problems();
        if self.subtest.has_domain() && question.domain.is_none() {
            problems.push("domain wajib dipilih: Saintek atau Soshum".to_string());
        }
        problems
    }

    fn domain_mix_problem(&self) -> Option<String> {
        let target = self.saintek_target?;
        let count = |domain| self.questions.iter().filter(|q| q.domain == Some(domain)).count();
        let (saintek, soshum) = (count(Domain::Saintek), count(Domain::Soshum));
        let soshum_target = self.question_target.saturating_sub(target);
        (saintek != target as usize || soshum != soshum_target as usize)
            .then(|| format!("harus {target} soal Saintek dan {soshum_target} Soshum, sekarang {saintek} dan {soshum}"))
    }
}

/// Konten beserta versi yang sedang dikerjakan. `has_draft` salah berarti semua versinya beku.
#[derive(Debug, Clone, PartialEq)]
pub struct Content {
    pub id: Option<u64>,
    pub title: String,
    pub category: Category,
    pub status: ContentStatus,
    pub internal_note: String,
    pub transition_seconds: u32,
    pub has_draft: bool,
    pub sections: Vec<Section>,
}

impl Content {
    pub fn new_draft(title: &str, category: Category, sections: Vec<Section>) -> Result<Self, ContentError> {
        if sections.iter().any(|s| s.subtest.is_retired()) {
            return Err(ContentError::RetiredSubtest);
        }
        let mut content = Self {
            id: None,
            title: String::new(),
            category,
            status: ContentStatus::Draft,
            internal_note: String::new(),
            transition_seconds: 0,
            has_draft: true,
            sections: vec![],
        };
        content.configure(title, sections)?;
        Ok(content)
    }

    pub fn ensure_editable(&self) -> Result<(), ContentError> {
        if self.status == ContentStatus::Archived {
            return Err(ContentError::Archived);
        }
        if !self.has_draft {
            return Err(ContentError::Frozen);
        }
        Ok(())
    }

    /// Ubah judul dan susunan subtes. Soal tetap menempel di section asalnya.
    pub fn configure(&mut self, title: &str, sections: Vec<Section>) -> Result<(), ContentError> {
        self.ensure_editable()?;
        let title = title.trim();
        if title.is_empty() || title.chars().count() > 200 {
            return Err(ContentError::EmptyTitle);
        }
        let subtests: HashSet<_> = sections.iter().map(|s| s.subtest.as_str()).collect();
        let count_fits = match self.category {
            Category::Subtes => sections.len() == 1,
            _ => !sections.is_empty(),
        };
        let limits_fit = sections
            .iter()
            .all(|s| (1..=200).contains(&s.question_target) && s.duration_minutes <= 300);
        if !count_fits || !limits_fit || subtests.len() != sections.len() {
            return Err(ContentError::InvalidSections);
        }
        let mix_fits = |s: &Section| match s.saintek_target {
            Some(target) => s.subtest.has_domain() && target <= s.question_target,
            None => true,
        };
        if !sections.iter().all(mix_fits) {
            return Err(ContentError::InvalidDomainMix);
        }
        self.title = title.to_string();
        self.sections = sections;
        Ok(())
    }

    pub fn readiness_problems(&self) -> Vec<String> {
        let mut p = Vec::new();
        if self.sections.is_empty() {
            p.push("belum ada subtes".to_string());
        }
        for section in &self.sections {
            let name = section.subtest.as_str().to_uppercase();
            if section.subtest.is_retired() {
                p.push(format!(
                    "{name}: sudah diganti LIP. Ubah subtesnya di Atur Subtes, lalu tinjau dan pilih domain tiap soal"
                ));
            }
            if section.duration_minutes == 0 {
                p.push(format!("{name}: durasi harus lebih dari 0"));
            }
            if section.questions.len() != section.question_target as usize {
                p.push(format!(
                    "{name}: baru ada {} dari {} soal",
                    section.questions.len(),
                    section.question_target
                ));
            }
            for (index, question) in section.questions.iter().enumerate() {
                for problem in section.question_problems(question) {
                    p.push(format!("{name} soal {}: {problem}", index + 1));
                }
            }
            if let Some(problem) = section.domain_mix_problem() {
                p.push(format!("{name}: {problem}"));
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
        self.has_draft = false;
        Ok(())
    }

    pub fn begin_revision(&mut self) -> Result<(), ContentError> {
        match self.status {
            ContentStatus::Ready if !self.has_draft => {
                self.has_draft = true;
                Ok(())
            }
            ContentStatus::Archived => Err(ContentError::Archived),
            _ => Err(ContentError::InvalidValue("status", self.status.as_str().into())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::content::domain::question::fixtures::valid_pg;

    fn section(subtest: SubtestType, duration: u32) -> Section {
        Section {
            id: None,
            subtest,
            question_target: 1,
            duration_minutes: duration,
            saintek_target: None,
            questions: vec![valid_pg()],
        }
    }

    fn tryout(sections: Vec<Section>) -> Content {
        Content::new_draft("TO 1", Category::Simulasi, sections).unwrap()
    }

    #[test]
    fn judul_kosong_ditolak() {
        let result = Content::new_draft("  ", Category::Latihan, vec![section(SubtestType::Pu, 1)]);
        assert_eq!(result, Err(ContentError::EmptyTitle));
    }

    #[test]
    fn konten_lengkap_bisa_ready_lalu_beku() {
        let mut c = tryout(vec![section(SubtestType::Pu, 30), section(SubtestType::Pk, 20)]);
        c.mark_ready().unwrap();
        assert_eq!(c.status, ContentStatus::Ready);
        assert_eq!(c.ensure_editable(), Err(ContentError::Frozen));
    }

    #[test]
    fn durasi_nol_dan_soal_kurang_tidak_bisa_ready() {
        let mut c = tryout(vec![section(SubtestType::Pu, 0)]);
        assert!(matches!(c.mark_ready(), Err(ContentError::NotReady(_))));
        let mut c = tryout(vec![section(SubtestType::Pu, 10)]);
        c.sections[0].question_target = 2;
        assert!(matches!(c.mark_ready(), Err(ContentError::NotReady(_))));
    }

    #[test]
    fn revisi_hanya_dari_ready() {
        let mut c = tryout(vec![section(SubtestType::Pu, 10)]);
        assert!(c.begin_revision().is_err());
        c.mark_ready().unwrap();
        c.begin_revision().unwrap();
        assert!(c.ensure_editable().is_ok());
        assert_eq!(c.status, ContentStatus::Ready);
    }

    #[test]
    fn arsip_tidak_bisa_diubah() {
        let mut c = tryout(vec![section(SubtestType::Pu, 10)]);
        c.status = ContentStatus::Archived;
        assert_eq!(c.configure("Baru", vec![]), Err(ContentError::Archived));
        assert_eq!(c.begin_revision(), Err(ContentError::Archived));
    }

    #[test]
    fn subtes_ganda_dan_konten_subtes_lebih_dari_satu_ditolak() {
        let twice = vec![section(SubtestType::Pu, 1), section(SubtestType::Pu, 1)];
        assert!(Content::new_draft("X", Category::Latihan, twice).is_err());
        let two = vec![section(SubtestType::Pu, 1), section(SubtestType::Pk, 1)];
        assert!(Content::new_draft("X", Category::Subtes, two).is_err());
    }

    fn lip(target: u32, saintek_target: Option<u32>, domains: &[Option<Domain>]) -> Section {
        Section {
            question_target: target,
            saintek_target,
            questions: domains
                .iter()
                .map(|domain| Question {
                    domain: *domain,
                    ..valid_pg()
                })
                .collect(),
            ..section(SubtestType::Lip, 10)
        }
    }

    #[test]
    fn lbi_tidak_bisa_dibuat_atau_diterbitkan_lagi() {
        let old = section(SubtestType::Lbi, 10);
        let new = Content::new_draft("X", Category::Subtes, vec![old.clone()]);
        assert_eq!(new, Err(ContentError::RetiredSubtest));
        let mut c = tryout(vec![section(SubtestType::Pu, 10)]);
        c.sections = vec![old];
        assert!(matches!(c.mark_ready(), Err(ContentError::NotReady(_))));
    }

    #[test]
    fn soal_lip_tanpa_domain_tidak_bisa_terbit() {
        let mut c = tryout(vec![lip(1, None, &[None])]);
        assert!(matches!(c.mark_ready(), Err(ContentError::NotReady(_))));
        let mut c = tryout(vec![lip(1, None, &[Some(Domain::Soshum)])]);
        c.mark_ready().unwrap();
    }

    #[test]
    fn campuran_domain_harus_sesuai_pengaturan() {
        let (saintek, soshum) = (Some(Domain::Saintek), Some(Domain::Soshum));
        for (target, questions, fits) in [
            (Some(2), [saintek, saintek, soshum], true),
            (Some(1), [saintek, saintek, soshum], false),
            (Some(3), [saintek, saintek, saintek], true),
            (Some(0), [soshum, soshum, soshum], true),
            (None, [saintek, soshum, soshum], true),
        ] {
            let mut c = tryout(vec![lip(3, target, &questions)]);
            assert_eq!(c.mark_ready().is_ok(), fits, "{target:?}");
        }
        let over = Content::new_draft("X", Category::Subtes, vec![lip(3, Some(4), &[])]);
        assert_eq!(over, Err(ContentError::InvalidDomainMix));
    }
}
