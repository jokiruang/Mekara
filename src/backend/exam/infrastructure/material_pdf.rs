use std::collections::HashMap;
use std::panic::catch_unwind;
use std::sync::LazyLock;

use serde_json::{Value, json};
use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_layout::PagedDocument;
use typst_pdf::PdfOptions;

use crate::backend::content::domain::{Question, QuestionKind, SubtestType};
use crate::shared::AppError;

const TEMPLATE: &str = include_str!("../../../../resources/pdf/material.typ");
const PROBE: &str = r#"#let part = json("data.json")
#if "math" in part { math.equation(eval(part.math, mode: "math")) } else { image(part.image) }"#;
const LOGO: &[u8] = include_bytes!("../../../frontend/assets/brand/logo.svg");
const OUTFIT: [&[u8]; 2] = [
    include_bytes!("../../../../resources/pdf/Outfit-Regular.ttf"),
    include_bytes!("../../../../resources/pdf/Outfit-SemiBold.ttf"),
];

static LIBRARY: LazyLock<LazyHash<Library>> = LazyLock::new(|| LazyHash::new(Library::default()));
static FONTS: LazyLock<(LazyHash<FontBook>, Vec<Font>)> = LazyLock::new(|| {
    let fonts: Vec<Font> = OUTFIT
        .into_iter()
        .chain(typst_assets::fonts())
        .flat_map(|data| Font::iter(Bytes::new(data)))
        .collect();
    (LazyHash::new(FontBook::from_fonts(&fonts)), fonts)
});

pub struct MaterialSection {
    pub subtest: SubtestType,
    pub questions: Vec<MaterialQuestion>,
}

pub struct MaterialQuestion {
    pub question: Question,
    pub excluded: bool,
    pub image: Option<Vec<u8>>,
}

/// Menyusun PDF soal beserta kunci, pembahasan, dan trik cepat. Berat di CPU, jadi jalankan di `spawn_blocking`.
pub fn material_pdf(title: &str, sections: Vec<MaterialSection>) -> Result<Vec<u8>, AppError> {
    let mut files = HashMap::from([(file_id("logo.svg"), Bytes::new(LOGO))]);
    let mut data = describe(title, sections, &mut files);
    let pdf = compile(TEMPLATE, &data, &files).or_else(|_| {
        // Satu rumus atau gambar rusak tidak boleh menggagalkan seluruh berkas.
        replace_broken(&mut data, &files);
        compile(TEMPLATE, &data, &files)
    });
    comemo::evict(0);
    pdf.map_err(AppError::System)
}

fn describe(title: &str, sections: Vec<MaterialSection>, files: &mut HashMap<FileId, Bytes>) -> Value {
    let sections: Vec<Value> = sections
        .into_iter()
        .map(|section| {
            let questions: Vec<Value> = section
                .questions
                .into_iter()
                .map(|item| {
                    let image = item.image.map(|bytes| {
                        let name = format!("image-{}", files.len());
                        files.insert(file_id(&name), Bytes::new(bytes));
                        json!({ "image": name })
                    });
                    describe_question(&item.question, item.excluded, image)
                })
                .collect();
            json!({ "name": subtest_name(section.subtest), "questions": questions })
        })
        .collect();
    json!({ "title": title, "sections": sections })
}

fn describe_question(question: &Question, excluded: bool, image: Option<Value>) -> Value {
    let options: Vec<Value> = question
        .options
        .iter()
        .map(|option| json!({ "label": option.label, "body": rich_text(&option.body), "correct": option.is_correct }))
        .collect();
    let statements: Vec<Value> = question
        .statements
        .iter()
        .map(|statement| json!({ "body": rich_text(&statement.body), "correct": statement.correct }))
        .collect();
    let kind = match question.kind {
        QuestionKind::Pg => "Pilihan Ganda",
        QuestionKind::Majemuk => "Pilihan Ganda Kompleks",
        QuestionKind::BenarSalah => "Benar atau Salah",
        QuestionKind::IsianAngka => "Isian Angka",
    };
    let key = match question.kind {
        QuestionKind::BenarSalah => question
            .statements
            .iter()
            .enumerate()
            .map(|(index, statement)| format!("{}. {}", index + 1, verdict(statement.correct)))
            .collect::<Vec<_>>()
            .join("   "),
        _ => question.key_text().replace(',', ", "),
    };
    json!({
        "kind": kind,
        "excluded": excluded,
        "stimulus": rich_text(&question.stimulus),
        "image": image,
        "body": rich_text(&question.body),
        "options": options,
        "statements": statements,
        "key": key,
        "explanation": rich_text(&question.explanation),
        "trick": rich_text(question.quick_trick.as_deref().unwrap_or_default()),
    })
}

fn verdict(correct: Option<bool>) -> &'static str {
    match correct {
        Some(true) => "Benar",
        Some(false) => "Salah",
        None => "?",
    }
}

fn subtest_name(subtest: SubtestType) -> &'static str {
    match subtest {
        SubtestType::Pu => "Penalaran Umum",
        SubtestType::Ppu => "Pengetahuan dan Pemahaman Umum",
        SubtestType::Pbm => "Pemahaman Bacaan dan Menulis",
        SubtestType::Pk => "Pengetahuan Kuantitatif",
        SubtestType::Lbi => "Literasi Bahasa Indonesia",
        SubtestType::Lip => "Literasi Ilmu Pengetahuan",
        SubtestType::Lbe => "Literasi Bahasa Inggris",
        SubtestType::Pm => "Penalaran Matematika",
    }
}

/// Aturan penulisannya harus sama dengan `src/frontend/lib/rich-text.ts`.
fn rich_text(source: &str) -> Vec<Value> {
    let mut blocks: Vec<Value> = Vec::new();
    let mut text: Vec<&str> = Vec::new();
    let mut rows: Vec<Value> = Vec::new();
    for line in source.lines().chain([""]) {
        let row = line.trim();
        if row.len() > 1 && row.starts_with('|') && row.ends_with('|') {
            flush_text(&mut text, &mut blocks);
            if !row.chars().all(|c| c.is_whitespace() || matches!(c, '|' | ':' | '-')) {
                let cells: Vec<Value> = row[1..row.len() - 1]
                    .split('|')
                    .map(|cell| json!(inline(cell.trim())))
                    .collect();
                rows.push(json!(cells));
            }
        } else {
            if !rows.is_empty() {
                blocks.push(json!({ "rows": std::mem::take(&mut rows) }));
            }
            text.push(line);
        }
    }
    flush_text(&mut text, &mut blocks);
    blocks
}

fn flush_text(text: &mut Vec<&str>, blocks: &mut Vec<Value>) {
    let joined = text.join("\n");
    text.clear();
    if !joined.trim().is_empty() {
        blocks.push(json!({ "parts": inline(joined.trim()) }));
    }
}

fn inline(source: &str) -> Vec<Value> {
    let mut parts = Vec::new();
    let mut text = String::new();
    let mut rest = source;
    while let Some(start) = next_dollar(rest) {
        let after = &rest[start + 1..];
        let formula = next_dollar(after)
            .map(|end| &after[..end])
            .filter(|formula| !formula.is_empty() && !formula.contains('\n'));
        text.push_str(&rest[..start]);
        if let Some(formula) = formula {
            push_text(&mut parts, &mut text);
            parts.push(math(formula));
            rest = &after[formula.len() + 1..];
        } else {
            text.push('$');
            rest = after;
        }
    }
    text.push_str(rest);
    push_text(&mut parts, &mut text);
    parts
}

fn next_dollar(source: &str) -> Option<usize> {
    source
        .match_indices('$')
        .map(|(index, _)| index)
        .find(|&index| !source[..index].ends_with('\\'))
}

fn push_text(parts: &mut Vec<Value>, text: &mut String) {
    if !text.is_empty() {
        parts.push(json!({ "text": std::mem::take(text).replace("\\$", "$") }));
    }
}

fn math(formula: &str) -> Value {
    match catch_unwind(|| tylax::latex_to_typst(formula)) {
        Ok(converted) => json!({ "math": converted, "source": formula }),
        Err(_) => json!({ "text": formula }),
    }
}

fn replace_broken(value: &mut Value, files: &HashMap<FileId, Bytes>) {
    match value {
        Value::Array(items) => items.iter_mut().for_each(|item| replace_broken(item, files)),
        Value::Object(fields) => {
            let image = fields.get("image").is_some_and(Value::is_string);
            if !image && !fields.contains_key("math") {
                fields.values_mut().for_each(|field| replace_broken(field, files));
            } else if compile(PROBE, value, files).is_err() {
                *value = if image {
                    Value::Null
                } else {
                    json!({ "text": value["source"] })
                };
            }
        }
        _ => {}
    }
}

/// Dokumen hanya bisa membaca berkas yang didaftarkan di sini, bukan disk server.
struct Workspace<'a> {
    main: Source,
    data: Bytes,
    files: &'a HashMap<FileId, Bytes>,
}

fn file_id(name: &str) -> FileId {
    let path = VirtualPath::new(name).expect("nama berkas PDF selalu sah");
    RootedPath::new(VirtualRoot::Project, path).intern()
}

fn compile(template: &str, data: &Value, files: &HashMap<FileId, Bytes>) -> Result<Vec<u8>, String> {
    let workspace = Workspace {
        main: Source::new(file_id("main.typ"), template.to_string()),
        data: Bytes::from_string(data.to_string()),
        files,
    };
    let document = typst::compile::<PagedDocument>(&workspace)
        .output
        .map_err(|errors| format!("{errors:?}"))?;
    typst_pdf::pdf(&document, &PdfOptions::default()).map_err(|errors| format!("{errors:?}"))
}

impl World for Workspace<'_> {
    fn library(&self) -> &LazyHash<Library> {
        &LIBRARY
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &FONTS.0
    }

    fn main(&self) -> FileId {
        self.main.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() {
            return Ok(self.main.clone());
        }
        Err(FileError::AccessDenied)
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        if id == file_id("data.json") {
            return Ok(self.data.clone());
        }
        self.files.get(&id).cloned().ok_or(FileError::AccessDenied)
    }

    fn font(&self, index: usize) -> Option<Font> {
        FONTS.1.get(index).cloned()
    }

    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::content::domain::{AnswerOption, Difficulty, Statement};

    fn question(kind: QuestionKind, body: &str) -> Question {
        let option = |label: &str, body: &str, is_correct| AnswerOption {
            label: label.into(),
            body: body.into(),
            is_correct,
        };
        let statement = |body: &str, correct| Statement {
            body: body.into(),
            correct: Some(correct),
        };
        let choices = matches!(kind, QuestionKind::Pg | QuestionKind::Majemuk);
        Question {
            id: None,
            kind,
            domain: None,
            topic: String::new(),
            difficulty: Difficulty::Sedang,
            stimulus:
                "Perhatikan tabel berikut.\n| Bulan | Penjualan |\n|---|---|\n| Januari | 120 |\n| Februari | $2^7$ |"
                    .into(),
            body: body.into(),
            explanation:
                "Gunakan $\\sqrt{x^2+1}$ lalu sederhanakan.\nHasilnya $\\begin{cases}x+y=1\\\\x-y=2\\end{cases}$."
                    .into(),
            quick_trick: Some("Coba substitusi jawaban, harganya \\$5.".into()),
            image_path: None,
            options: if choices {
                vec![
                    option("A", "$\\frac{1}{2}$", false),
                    option(
                        "B",
                        "Jawaban yang cukup panjang supaya teksnya turun ke baris berikutnya dan tetap rapi sejajar dengan baris pertamanya",
                        true,
                    ),
                    option("C", "$90^\\circ$", kind == QuestionKind::Majemuk),
                ]
            } else {
                vec![]
            },
            statements: if kind == QuestionKind::BenarSalah {
                vec![statement("Penjualan naik", true), statement("Nilai $x \\le 3$", false)]
            } else {
                vec![]
            },
            numeric_answer: Some(2.5),
            numeric_tolerance: 0.0,
        }
    }

    fn item(kind: QuestionKind, body: &str, image: Option<Vec<u8>>) -> MaterialQuestion {
        MaterialQuestion {
            question: question(kind, body),
            excluded: false,
            image,
        }
    }

    #[test]
    fn semua_tipe_soal_menjadi_pdf() {
        let grafik = include_bytes!("../../../../resources/samples/contoh-grafik.png").to_vec();
        let questions = vec![
            item(QuestionKind::Pg, "Nilai $\\frac{a+b}{c}$ adalah ....", Some(grafik)),
            item(QuestionKind::Majemuk, "Pilih semua yang benar.", None),
            item(QuestionKind::BenarSalah, "Tentukan kebenarannya.", None),
            item(QuestionKind::IsianAngka, "Berapa hasilnya?", None),
        ];
        let sections = vec![MaterialSection {
            subtest: SubtestType::Pk,
            questions,
        }];
        let pdf = material_pdf("Tryout #1 [uji]", sections).unwrap();
        assert!(pdf.starts_with(b"%PDF"));
        if let Ok(path) = std::env::var("MATERIAL_PDF") {
            std::fs::write(path, pdf).unwrap();
        }
    }

    #[test]
    fn rumus_dan_gambar_rusak_tidak_menggagalkan_berkas() {
        let broken = json!({ "text": "ok", "math": "#panic()", "source": "\\rusak" });
        let mut data =
            json!({ "parts": [broken, { "math": "x^2", "source": "x^2" }], "image": { "image": "image-1" } });
        let files = HashMap::from([(file_id("image-1"), Bytes::new(b"\x89PNG\r\n\x1a\nxx".to_vec()))]);
        replace_broken(&mut data, &files);
        assert_eq!(data["parts"][0], json!({ "text": "\\rusak" }));
        assert_eq!(data["parts"][1]["math"], "x^2");
        assert!(data["image"].is_null());

        let sections = vec![MaterialSection {
            subtest: SubtestType::Pu,
            questions: vec![item(
                QuestionKind::Pg,
                "Rumus $\\frac{1}{$ dan $#panic()$",
                Some(b"\x89PNG\r\n\x1a\nxx".to_vec()),
            )],
        }];
        assert!(material_pdf("Rusak", sections).is_ok());
    }

    #[test]
    fn teks_rumus_dan_tabel_dipisah() {
        let blocks = rich_text("Harga \\$5 dan $x$\n| A | B |\n|---|---|\n| 1 | $y$ |\nakhir $ ini");
        assert_eq!(blocks.len(), 3);
        assert_eq!(blocks[0]["parts"][0]["text"], "Harga $5 dan ");
        assert_eq!(blocks[0]["parts"][1]["source"], "x");
        assert_eq!(blocks[1]["rows"].as_array().unwrap().len(), 2);
        assert_eq!(blocks[2]["parts"][0]["text"], "akhir $ ini");
    }
}
