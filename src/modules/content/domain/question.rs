use super::types::QuestionKind;

#[derive(Debug, Clone, PartialEq)]
pub struct AnswerOption {
    pub label: String,
    pub body: String,
    pub is_correct: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Statement {
    pub body: String,
    pub correct: Option<bool>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Question {
    pub kind: QuestionKind,
    pub body: String,
    pub explanation: String,
    pub quick_trick: Option<String>,
    pub image_path: Option<String>,
    pub options: Vec<AnswerOption>,
    pub statements: Vec<Statement>,
    pub numeric_answer: Option<f64>,
    pub numeric_tolerance: f64,
}

impl Question {
    pub fn problems(&self) -> Vec<String> {
        let mut p = Vec::new();
        if self.body.trim().is_empty() {
            p.push("pertanyaan kosong".to_string());
        }
        if self.explanation.trim().is_empty() {
            p.push("pembahasan wajib diisi".to_string());
        }

        let correct = self.options.iter().filter(|o| o.is_correct).count();
        match self.kind {
            QuestionKind::Pg | QuestionKind::Majemuk => {
                if self.options.len() < 2 {
                    p.push("minimal 2 opsi".to_string());
                }
                if self.options.iter().any(|o| o.body.trim().is_empty()) {
                    p.push("teks opsi tidak boleh kosong".to_string());
                }
                if self.kind == QuestionKind::Pg && correct != 1 {
                    p.push("pilihan ganda harus tepat 1 kunci".to_string());
                }
                if self.kind == QuestionKind::Majemuk && correct == 0 {
                    p.push("pilihan majemuk minimal 1 kunci".to_string());
                }
            }
            QuestionKind::BenarSalah => {
                if self.statements.is_empty() {
                    p.push("minimal 1 pernyataan".to_string());
                }
                if self
                    .statements
                    .iter()
                    .any(|s| s.body.trim().is_empty() || s.correct.is_none())
                {
                    p.push("setiap pernyataan wajib punya teks dan kunci".to_string());
                }
            }
            QuestionKind::IsianAngka => {
                if self.numeric_answer.is_none() {
                    p.push("kunci angka wajib diisi".to_string());
                }
                if self.numeric_tolerance < 0.0 {
                    p.push("toleransi tidak boleh negatif".to_string());
                }
            }
        }
        p
    }
}

#[cfg(test)]
pub(crate) mod fixtures {
    use super::*;

    pub fn option(label: &str, is_correct: bool) -> AnswerOption {
        AnswerOption {
            label: label.into(),
            body: format!("Opsi {label}"),
            is_correct,
        }
    }

    pub fn question(kind: QuestionKind) -> Question {
        Question {
            kind,
            body: "Berapa 1 + 1?".into(),
            explanation: "Karena 1 + 1 = 2".into(),
            quick_trick: None,
            image_path: None,
            options: vec![],
            statements: vec![],
            numeric_answer: None,
            numeric_tolerance: 0.0,
        }
    }

    pub fn valid_pg() -> Question {
        Question {
            options: vec![option("A", true), option("B", false)],
            ..question(QuestionKind::Pg)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::*;
    use super::*;

    #[test]
    fn pg_lengkap_tanpa_masalah() {
        assert!(valid_pg().problems().is_empty());
    }

    #[test]
    fn pg_dua_kunci_ditolak() {
        let q = Question {
            options: vec![option("A", true), option("B", true)],
            ..question(QuestionKind::Pg)
        };
        assert!(q.problems().contains(&"pilihan ganda harus tepat 1 kunci".to_string()));
    }

    #[test]
    fn majemuk_boleh_banyak_kunci_tapi_minimal_satu() {
        let ok = Question {
            options: vec![option("A", true), option("B", true)],
            ..question(QuestionKind::Majemuk)
        };
        let bad = Question {
            options: vec![option("A", false), option("B", false)],
            ..question(QuestionKind::Majemuk)
        };
        assert!(ok.problems().is_empty());
        assert!(!bad.problems().is_empty());
    }

    #[test]
    fn benar_salah_semua_pernyataan_wajib_berkunci() {
        let mut q = question(QuestionKind::BenarSalah);
        q.statements = vec![
            Statement {
                body: "Pernyataan 1".into(),
                correct: Some(true),
            },
            Statement {
                body: "Pernyataan 2".into(),
                correct: None,
            },
        ];
        assert!(!q.problems().is_empty());
        q.statements[1].correct = Some(false);
        assert!(q.problems().is_empty());
    }

    #[test]
    fn isian_angka_wajib_kunci() {
        let mut q = question(QuestionKind::IsianAngka);
        assert!(!q.problems().is_empty());
        q.numeric_answer = Some(2.0);
        assert!(q.problems().is_empty());
    }

    #[test]
    fn pembahasan_wajib() {
        let q = Question {
            explanation: " ".into(),
            ..valid_pg()
        };
        assert!(q.problems().contains(&"pembahasan wajib diisi".to_string()));
    }
}
