use laravel::http::UploadedFile;
use serde::{Deserialize, Serialize};

use crate::backend::content::domain::{
    AnswerOption, Content, ContentError, Difficulty, Domain, Question, QuestionKind, Section, Statement, SubtestType,
    parse_number,
};
use crate::backend::content::infrastructure::signed_url;

#[laravel::query]
pub struct ContentQuery {
    #[default]
    pub q: String,
    #[default]
    pub category: String,
    #[default]
    pub status: String,
    #[default]
    pub product: String,
    #[default]
    pub domain: String,
    #[default = 1]
    pub page: u32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct FileInput {
    #[validate(required)]
    pub file: UploadedFile,
}

#[derive(Serialize, Deserialize)]
pub struct SectionDto {
    pub id: Option<u64>,
    pub subtest: String,
    pub question_target: u32,
    pub duration_minutes: u32,
    #[serde(default)]
    pub saintek_target: Option<u32>,
}

#[derive(Deserialize)]
pub struct ContentInput {
    pub title: String,
    pub category: String,
    #[serde(default)]
    pub internal_note: String,
    pub transition_seconds: u32,
    pub sections: Vec<SectionDto>,
}

#[derive(Serialize)]
pub struct ContentInfo {
    pub id: Option<u64>,
    pub code: String,
    pub title: String,
    pub category: &'static str,
    pub internal_note: String,
    pub transition_seconds: u32,
    pub sections: Vec<SectionDto>,
}

#[derive(Deserialize)]
pub struct IdsInput {
    pub ids: Vec<u64>,
    #[serde(default)]
    pub reason: String,
}

#[derive(Deserialize)]
pub struct SaveQuestionInput {
    pub section_id: u64,
    pub id: Option<u64>,
    pub question: QuestionDto,
}

#[derive(Serialize, Deserialize)]
pub struct OptionDto {
    pub label: String,
    pub body: String,
    pub is_correct: bool,
}

#[derive(Serialize, Deserialize)]
pub struct StatementDto {
    pub body: String,
    pub correct: Option<bool>,
}

#[derive(Serialize, Deserialize)]
pub struct QuestionDto {
    pub kind: String,
    #[serde(default)]
    pub domain: Option<String>,
    pub topic: String,
    pub difficulty: String,
    pub stimulus: String,
    pub image_path: Option<String>,
    #[serde(default)]
    pub image_url: Option<String>,
    pub body: String,
    pub explanation: String,
    pub quick_trick: String,
    pub options: Vec<OptionDto>,
    pub statements: Vec<StatementDto>,
    pub numeric_answer: String,
    pub numeric_tolerance: String,
}

impl ContentInfo {
    pub fn new(content: &Content, code: String) -> Self {
        Self {
            id: content.id,
            code,
            title: content.title.clone(),
            category: content.category.as_str(),
            internal_note: content.internal_note.clone(),
            transition_seconds: content.transition_seconds,
            sections: content
                .sections
                .iter()
                .map(|s| SectionDto {
                    id: s.id,
                    subtest: s.subtest.as_str().into(),
                    question_target: s.question_target,
                    duration_minutes: s.duration_minutes,
                    saintek_target: s.saintek_target,
                })
                .collect(),
        }
    }
}

impl TryFrom<SectionDto> for Section {
    type Error = ContentError;

    fn try_from(dto: SectionDto) -> Result<Self, Self::Error> {
        Ok(Self {
            id: dto.id,
            subtest: SubtestType::parse(&dto.subtest)?,
            question_target: dto.question_target,
            duration_minutes: dto.duration_minutes,
            saintek_target: dto.saintek_target,
            questions: vec![],
        })
    }
}

impl QuestionDto {
    pub async fn new(question: Question) -> Self {
        let pad = |options: Vec<OptionDto>| {
            if options.is_empty() {
                ('A'..='E')
                    .map(|label| OptionDto {
                        label: label.to_string(),
                        body: String::new(),
                        is_correct: false,
                    })
                    .collect()
            } else {
                options
            }
        };
        let image_url = signed_url(question.image_path.as_deref(), 60).await;
        Self {
            kind: question.kind.as_str().into(),
            domain: question.domain.map(|domain| domain.as_str().into()),
            topic: question.topic,
            difficulty: question.difficulty.as_str().into(),
            stimulus: question.stimulus,
            image_url,
            image_path: question.image_path,
            body: question.body,
            explanation: question.explanation,
            quick_trick: question.quick_trick.unwrap_or_default(),
            options: pad(question
                .options
                .into_iter()
                .map(|o| OptionDto {
                    label: o.label,
                    body: o.body,
                    is_correct: o.is_correct,
                })
                .collect()),
            statements: if question.statements.is_empty() {
                vec![StatementDto {
                    body: String::new(),
                    correct: None,
                }]
            } else {
                question
                    .statements
                    .into_iter()
                    .map(|s| StatementDto {
                        body: s.body,
                        correct: s.correct,
                    })
                    .collect()
            },
            numeric_answer: question.numeric_answer.map(|n| n.to_string()).unwrap_or_default(),
            numeric_tolerance: question.numeric_tolerance.to_string(),
        }
    }
}

fn number(text: &str) -> Result<Option<f64>, ContentError> {
    match text.trim() {
        "" => Ok(None),
        text => parse_number(text)
            .map(Some)
            .ok_or_else(|| ContentError::InvalidValue("angka", text.to_string())),
    }
}

impl TryFrom<QuestionDto> for Question {
    type Error = ContentError;

    /// Hanya bagian yang sesuai tipe soal yang disimpan.
    fn try_from(dto: QuestionDto) -> Result<Self, Self::Error> {
        let kind = QuestionKind::parse(&dto.kind)?;
        let has_options = matches!(kind, QuestionKind::Pg | QuestionKind::Majemuk);
        let too_long = |text: &str| text.chars().count() > 20_000;
        if too_long(&dto.body) || too_long(&dto.stimulus) || too_long(&dto.explanation) {
            return Err(ContentError::InvalidValue("teks", "maksimal 20.000 karakter".into()));
        }
        if dto.options.len() > 8 || dto.statements.len() > 10 {
            return Err(ContentError::InvalidValue("jumlah pilihan", "terlalu banyak".into()));
        }
        Ok(Self {
            id: None,
            kind,
            domain: dto
                .domain
                .as_deref()
                .filter(|domain| !domain.is_empty())
                .map(Domain::parse)
                .transpose()?,
            topic: dto.topic.trim().chars().take(100).collect(),
            difficulty: Difficulty::parse(&dto.difficulty)?,
            stimulus: dto.stimulus,
            body: dto.body,
            explanation: dto.explanation,
            quick_trick: Some(dto.quick_trick).filter(|t| !t.trim().is_empty()),
            image_path: dto.image_path,
            options: dto
                .options
                .into_iter()
                .filter(|_| has_options)
                .zip('A'..)
                .map(|(o, label)| AnswerOption {
                    label: label.to_string(),
                    body: o.body,
                    is_correct: o.is_correct,
                })
                .collect(),
            statements: dto
                .statements
                .into_iter()
                .filter(|_| kind == QuestionKind::BenarSalah)
                .map(|s| Statement {
                    body: s.body,
                    correct: s.correct,
                })
                .collect(),
            numeric_answer: number(&dto.numeric_answer)?.filter(|_| kind == QuestionKind::IsianAngka),
            numeric_tolerance: number(&dto.numeric_tolerance)?.unwrap_or(0.0).max(0.0),
        })
    }
}
