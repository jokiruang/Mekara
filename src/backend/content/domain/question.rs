use std::collections::BTreeSet;

use serde_json::Value;

use super::error::ContentError;
use super::types::{Difficulty, Domain, QuestionKind, parse_number};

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
    pub id: Option<u64>,
    pub kind: QuestionKind,
    /// Hanya terisi untuk soal LIP.
    pub domain: Option<Domain>,
    pub topic: String,
    pub difficulty: Difficulty,
    pub stimulus: String,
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

    /// Nilai satu jawaban. `None` berarti kosong. Semua tipe dinilai semua atau tidak sama sekali.
    pub fn grade(&self, answer: Option<&Value>) -> Option<bool> {
        let answer = answer.filter(|value| !value.is_null())?;
        match self.kind {
            QuestionKind::Pg => {
                let choice = answer.as_str().filter(|text| !text.is_empty())?;
                Some(self.options.iter().any(|o| o.is_correct && o.label == choice))
            }
            QuestionKind::Majemuk => {
                let chosen: BTreeSet<&str> = answer.as_array()?.iter().filter_map(Value::as_str).collect();
                if chosen.is_empty() {
                    return None;
                }
                let keys: BTreeSet<&str> = self
                    .options
                    .iter()
                    .filter(|o| o.is_correct)
                    .map(|o| o.label.as_str())
                    .collect();
                Some(chosen == keys)
            }
            QuestionKind::BenarSalah => {
                let values: Vec<Option<bool>> = answer.as_array()?.iter().map(Value::as_bool).collect();
                if values.iter().all(Option::is_none) {
                    return None;
                }
                Some(
                    values.len() == self.statements.len()
                        && values
                            .iter()
                            .zip(&self.statements)
                            .all(|(value, statement)| value.is_some() && *value == statement.correct),
                )
            }
            QuestionKind::IsianAngka => {
                let text = answer.as_str().filter(|text| !text.trim().is_empty())?;
                let correct = parse_number(text)
                    .zip(self.numeric_answer)
                    // Selisih kecil dari pembulatan biner tidak boleh menyalahkan jawaban di tepi toleransi.
                    .is_some_and(|(given, key)| (given - key).abs() <= self.numeric_tolerance + 1e-9);
                Some(correct)
            }
        }
    }

    /// Bentuk tulisan kunci: `A`, `A,C`, `B,S,B`, atau angka.
    pub fn key_text(&self) -> String {
        match self.kind {
            QuestionKind::Pg | QuestionKind::Majemuk => {
                let keys: Vec<&str> = self
                    .options
                    .iter()
                    .filter(|o| o.is_correct)
                    .map(|o| o.label.as_str())
                    .collect();
                keys.join(",")
            }
            QuestionKind::BenarSalah => {
                let keys: Vec<&str> = self
                    .statements
                    .iter()
                    .map(|s| match s.correct {
                        Some(true) => "B",
                        Some(false) => "S",
                        None => "?",
                    })
                    .collect();
                keys.join(",")
            }
            QuestionKind::IsianAngka => self.numeric_answer.map(|n| n.to_string()).unwrap_or_default(),
        }
    }

    /// Pasang kunci dari bentuk tulisannya. Dipakai import Excel dan koreksi kunci.
    pub fn set_key(&mut self, text: &str) -> Result<(), ContentError> {
        let invalid = || ContentError::InvalidValue("kunci", text.trim().to_string());
        if self.kind == QuestionKind::IsianAngka {
            self.numeric_answer = Some(parse_number(text).ok_or_else(invalid)?);
            return Ok(());
        }
        let parts: Vec<String> = text
            .split([',', ';'])
            .map(|part| part.trim().to_uppercase())
            .filter(|part| !part.is_empty())
            .collect();
        if self.kind == QuestionKind::BenarSalah {
            if parts.len() != self.statements.len() {
                return Err(invalid());
            }
            for (statement, part) in self.statements.iter_mut().zip(&parts) {
                statement.correct = Some(match part.as_str() {
                    "B" | "BENAR" => true,
                    "S" | "SALAH" => false,
                    _ => return Err(invalid()),
                });
            }
            return Ok(());
        }
        let known = |part: &String| self.options.iter().any(|o| &o.label == part);
        if parts.is_empty() || !parts.iter().all(known) || (self.kind == QuestionKind::Pg && parts.len() != 1) {
            return Err(invalid());
        }
        for option in &mut self.options {
            option.is_correct = parts.contains(&option.label);
        }
        Ok(())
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
            id: None,
            kind,
            domain: None,
            topic: String::new(),
            difficulty: Difficulty::Sedang,
            stimulus: String::new(),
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
    fn penilaian_semua_tipe() {
        use serde_json::json;

        let pg = valid_pg();
        assert_eq!(pg.grade(Some(&json!("A"))), Some(true));
        assert_eq!(pg.grade(Some(&json!("B"))), Some(false));
        assert_eq!(pg.grade(None), None);
        assert_eq!(pg.grade(Some(&Value::Null)), None);

        let majemuk = Question {
            options: vec![option("A", true), option("B", false), option("C", true)],
            ..question(QuestionKind::Majemuk)
        };
        assert_eq!(majemuk.grade(Some(&json!(["C", "A"]))), Some(true));
        assert_eq!(majemuk.grade(Some(&json!(["A"]))), Some(false));
        assert_eq!(majemuk.grade(Some(&json!([]))), None);

        let mut bs = question(QuestionKind::BenarSalah);
        bs.statements = vec![
            Statement {
                body: "1".into(),
                correct: Some(true),
            },
            Statement {
                body: "2".into(),
                correct: Some(false),
            },
        ];
        assert_eq!(bs.grade(Some(&json!([true, false]))), Some(true));
        assert_eq!(bs.grade(Some(&json!([true, null]))), Some(false));
        assert_eq!(bs.grade(Some(&json!([null, null]))), None);

        let mut angka = question(QuestionKind::IsianAngka);
        angka.numeric_answer = Some(2.5);
        angka.numeric_tolerance = 0.1;
        assert_eq!(angka.grade(Some(&json!("2,6"))), Some(true));
        assert_eq!(angka.grade(Some(&json!("2.61"))), Some(false));
        assert_eq!(angka.grade(Some(&json!("abc"))), Some(false));
    }

    #[test]
    fn kunci_bolak_balik_teks() {
        let mut q = Question {
            options: vec![option("A", false), option("B", false), option("C", false)],
            ..question(QuestionKind::Majemuk)
        };
        q.set_key("a, C").unwrap();
        assert_eq!(q.key_text(), "A,C");
        assert!(q.set_key("Z").is_err());

        q.kind = QuestionKind::Pg;
        assert!(q.set_key("A,B").is_err());

        let mut bs = question(QuestionKind::BenarSalah);
        bs.statements = vec![
            Statement {
                body: "1".into(),
                correct: None,
            },
            Statement {
                body: "2".into(),
                correct: None,
            },
        ];
        assert!(bs.set_key("B").is_err());
        bs.set_key("B,S").unwrap();
        assert_eq!(bs.key_text(), "B,S");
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
