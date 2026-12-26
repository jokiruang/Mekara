use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::backend::content::domain::{
    AnswerOption, Difficulty, Domain, Question, QuestionKind, Statement, SubtestType, parse_number,
};

/// `gambar` dan `domain` boleh tidak ada, supaya file dari template lama tetap terbaca.
pub const HEADERS: [&str; 17] = [
    "subtes",
    "tipe",
    "topik",
    "kesulitan",
    "stimulus",
    "pertanyaan",
    "opsi_a",
    "opsi_b",
    "opsi_c",
    "opsi_d",
    "opsi_e",
    "kunci",
    "toleransi",
    "pembahasan",
    "trik_cepat",
    "gambar",
    "domain",
];
/// Banyak kolom di belakang yang boleh tidak ada.
pub const OPTIONAL_COLUMNS: usize = 2;
pub const IMAGE: usize = 15;
const DOMAIN: usize = 16;
pub const MAX_ROWS: usize = 500;

/// Isi lembar pertama tanpa baris judul. Nomor baris mengikuti Excel supaya mudah dicari.
pub struct QuestionSheet {
    pub rows: Vec<(u32, Vec<String>)>,
}

/// File yang diunggah. `images` hanya terisi bila asalnya ZIP, dengan nama file huruf kecil sebagai kunci.
pub struct ImportFile {
    pub sheet: QuestionSheet,
    pub images: BTreeMap<String, Vec<u8>>,
}

/// Satu baris sebagai teks. Disimpan di batch, lalu diurai lagi saat dikonfirmasi.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ParsedQuestion {
    pub cells: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportRow {
    pub row: u32,
    pub subtest: String,
    pub body: String,
    pub kind: String,
    pub problems: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportPreview {
    pub batch_id: u64,
    pub valid: usize,
    pub invalid: usize,
    /// Jumlah gambar yang dipakai soal.
    pub images: usize,
    pub unused_images: Vec<String>,
    pub rows: Vec<ImportRow>,
}

impl ParsedQuestion {
    fn cell(&self, index: usize) -> &str {
        self.cells.get(index).map(|c| c.trim()).unwrap_or_default()
    }

    /// Sebelum disimpan berisi nama file di dalam ZIP, sesudahnya path di penyimpanan.
    pub fn image(&self) -> Option<&str> {
        Some(self.cell(IMAGE)).filter(|name| !name.is_empty())
    }

    pub fn set_image(&mut self, path: String) {
        self.cells.resize(HEADERS.len(), String::new());
        self.cells[IMAGE] = path;
    }

    pub fn build(&self) -> Result<(SubtestType, Question), Vec<String>> {
        let mut problems = Vec::new();
        let subtest = SubtestType::parse(&self.cell(0).to_lowercase())
            .map_err(|_| problems.push("subtes harus pu, ppu, pbm, pk, lip, lbe, atau pm".to_string()));
        let kind = QuestionKind::parse(&self.cell(1).to_lowercase())
            .map_err(|_| problems.push("tipe harus pg, majemuk, benar_salah, atau isian_angka".to_string()));
        let difficulty = match self.cell(3) {
            "" => Ok(Difficulty::Sedang),
            text => Difficulty::parse(&text.to_lowercase()),
        }
        .map_err(|_| problems.push("kesulitan harus mudah, sedang, atau sulit".to_string()));
        let domain = match self.cell(DOMAIN) {
            "" => Ok(None),
            text => Domain::parse(&text.to_lowercase()).map(Some),
        }
        .map_err(|_| problems.push("domain harus saintek atau soshum".to_string()));
        if let Ok(subtest) = subtest {
            if subtest.is_retired() {
                problems.push(
                    "LBI sudah diganti LIP. Tinjau soalnya, lalu tulis lip di kolom subtes dan isi domain".to_string(),
                );
            } else if subtest.has_domain() && domain == Ok(None) {
                problems.push("soal LIP wajib punya domain: saintek atau soshum".to_string());
            } else if !subtest.has_domain() && matches!(domain, Ok(Some(_))) {
                problems.push("domain hanya untuk soal LIP, kosongkan kolomnya".to_string());
            }
        }
        let (Ok(subtest), Ok(kind), Ok(difficulty), Ok(domain)) = (subtest, kind, difficulty, domain) else {
            return Err(problems);
        };

        let filled: Vec<&str> = (6..11).map(|i| self.cell(i)).collect();
        let last = filled.iter().rposition(|cell| !cell.is_empty()).map_or(0, |i| i + 1);
        let choices = &filled[..last];
        let mut question = Question {
            id: None,
            kind,
            domain,
            topic: self.cell(2).to_string(),
            difficulty,
            stimulus: self.cell(4).to_string(),
            body: self.cell(5).to_string(),
            explanation: self.cell(13).to_string(),
            quick_trick: Some(self.cell(14).to_string()).filter(|t| !t.is_empty()),
            image_path: self.image().map(str::to_string),
            options: vec![],
            statements: vec![],
            numeric_answer: None,
            numeric_tolerance: 0.0,
        };
        match kind {
            QuestionKind::Pg | QuestionKind::Majemuk => {
                question.options = choices
                    .iter()
                    .zip('A'..)
                    .map(|(body, label)| AnswerOption {
                        label: label.to_string(),
                        body: (*body).to_string(),
                        is_correct: false,
                    })
                    .collect();
            }
            QuestionKind::BenarSalah => {
                question.statements = choices
                    .iter()
                    .map(|body| Statement {
                        body: (*body).to_string(),
                        correct: None,
                    })
                    .collect();
            }
            QuestionKind::IsianAngka => {}
        }
        match self.cell(12) {
            "" => {}
            text => match parse_number(text) {
                Some(number) => question.numeric_tolerance = number,
                None => problems.push("toleransi harus angka".to_string()),
            },
        }
        if question.set_key(self.cell(11)).is_err() {
            problems.push("kunci tidak cocok dengan tipe soal".to_string());
        }
        problems.extend(question.problems());
        if problems.is_empty() {
            Ok((subtest, question))
        } else {
            Err(problems)
        }
    }
}

/// Urai seluruh lembar. Subtes yang tidak ada di konten dan gambar yang tidak ada di ZIP ikut dilaporkan.
pub fn parse_rows(file: &ImportFile, allowed: &[SubtestType]) -> (ImportPreview, Vec<ParsedQuestion>) {
    let mut rows = Vec::with_capacity(file.sheet.rows.len());
    let mut accepted = Vec::new();
    let mut used = BTreeSet::new();
    for (number, cells) in &file.sheet.rows {
        let parsed = ParsedQuestion { cells: cells.clone() };
        let mut problems = match parsed.build() {
            Ok((subtest, _)) if !allowed.contains(&subtest) => {
                vec![format!(
                    "konten ini tidak punya subtes {}",
                    subtest.as_str().to_uppercase()
                )]
            }
            Ok(_) => vec![],
            Err(problems) => problems,
        };
        if let Some(name) = parsed.image() {
            let key = name.to_lowercase();
            if file.images.contains_key(&key) {
                used.insert(key);
            } else if file.images.is_empty() {
                problems.push(format!("gambar {name} hanya bisa diimport lewat ZIP"));
            } else {
                problems.push(format!("gambar {name} tidak ada di dalam ZIP"));
            }
        }
        rows.push(ImportRow {
            row: *number,
            subtest: parsed.cell(0).to_string(),
            body: parsed.cell(5).chars().take(120).collect(),
            kind: parsed.cell(1).to_string(),
            problems: problems.clone(),
        });
        if problems.is_empty() {
            accepted.push(parsed);
        }
    }
    let preview = ImportPreview {
        batch_id: 0,
        valid: accepted.len(),
        invalid: rows.len() - accepted.len(),
        images: used.len(),
        unused_images: file
            .images
            .keys()
            .filter(|name| !used.contains(*name))
            .cloned()
            .collect(),
        rows,
    };
    (preview, accepted)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(rows: Vec<(u32, Vec<String>)>) -> ImportFile {
        ImportFile {
            sheet: QuestionSheet { rows },
            images: BTreeMap::new(),
        }
    }

    fn row(kind: &str, options: [&str; 5], key: &str) -> Vec<String> {
        let mut cells = vec!["PU", kind, "Logika", "", "", "Pertanyaan"];
        cells.extend(options);
        cells.extend([key, "", "Pembahasan", ""]);
        cells.into_iter().map(String::from).collect()
    }

    #[test]
    fn empat_tipe_soal_terbaca() {
        let sheet = file(vec![
            (2, row("pg", ["a", "b", "c", "d", "e"], "B")),
            (3, row("majemuk", ["a", "b", "c", "", ""], "A,C")),
            (4, row("benar_salah", ["x", "y", "z", "", ""], "B,S,B")),
            (5, row("isian_angka", [""; 5], "12,5")),
        ]);
        let (preview, accepted) = parse_rows(&sheet, &[SubtestType::Pu]);
        assert_eq!((preview.valid, preview.invalid), (4, 0));
        assert_eq!(accepted[2].build().unwrap().1.key_text(), "B,S,B");
    }

    #[test]
    fn baris_salah_dilaporkan_dengan_nomornya() {
        let sheet = file(vec![
            (7, row("pg", ["a", "b", "", "", ""], "E")),
            (8, row("esai", [""; 5], "")),
        ]);
        let (preview, accepted) = parse_rows(&sheet, &[SubtestType::Pu]);
        assert!(accepted.is_empty());
        assert_eq!(preview.rows[0].row, 7);
        assert!(!preview.rows[1].problems.is_empty());
    }

    #[test]
    fn domain_wajib_untuk_lip_dan_dilarang_untuk_subtes_lain() {
        for (subtest, domain, accepted) in [
            ("lip", "Saintek", true),
            ("LIP", "soshum", true),
            ("lip", "", false),
            ("lip", "campuran", false),
            ("lbi", "", false),
            ("lbi", "saintek", false),
            ("pu", "", true),
            ("pu", "saintek", false),
        ] {
            let mut cells = row("pg", ["a", "b", "", "", ""], "A");
            cells[0] = subtest.into();
            cells.extend([String::new(), domain.into()]);
            let sheet = file(vec![(2, cells)]);
            let (preview, _) = parse_rows(&sheet, &[SubtestType::Pu, SubtestType::Lip, SubtestType::Lbi]);
            assert_eq!(preview.valid == 1, accepted, "{subtest} {domain}");
        }
    }

    #[test]
    fn subtes_di_luar_konten_ditolak() {
        let sheet = file(vec![(2, row("pg", ["a", "b", "", "", ""], "A"))]);
        assert_eq!(parse_rows(&sheet, &[SubtestType::Pm]).0.invalid, 1);
    }
}
