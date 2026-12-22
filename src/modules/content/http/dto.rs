use serde::Serialize;

use crate::modules::content::application::ContentSummary;
use crate::modules::content::domain::{
    AnswerOption, Content, ContentError, Question, QuestionKind, Section, Statement, SubtestType, parse_number,
};

#[laravel::input]
#[derive(Serialize)]
pub struct OptionDto {
    pub label: String,
    pub body: String,
    pub is_correct: bool,
}

#[laravel::input]
#[derive(Serialize)]
pub struct StatementDto {
    pub body: String,
    pub correct: Option<bool>,
}

#[laravel::input]
#[derive(Serialize)]
pub struct QuestionDto {
    pub kind: String,
    pub body: String,
    pub explanation: String,
    pub quick_trick: Option<String>,
    pub image_path: Option<String>,
    pub options: Vec<OptionDto>,
    pub statements: Vec<StatementDto>,
    pub numeric_answer: Option<String>,
    pub numeric_tolerance: Option<String>,
}

#[laravel::input]
#[derive(Serialize)]
pub struct SectionDto {
    pub subtest: String,
    pub duration_minutes: u32,
    pub questions: Vec<QuestionDto>,
}

#[laravel::input]
#[derive(Serialize)]
pub struct ContentDto {
    pub id: Option<u64>,
    pub title: String,
    pub kind: String,
    pub mode: Option<String>,
    pub status: String,
    pub sections: Vec<SectionDto>,
}

#[laravel::input]
pub struct NewContentDto {
    pub title: String,
    pub kind: String,
    pub mode: Option<String>,
}

#[derive(Serialize)]
pub struct SummaryDto {
    pub id: u64,
    pub title: String,
    pub kind: String,
    pub status: String,
}

#[derive(Serialize)]
pub struct ActionResult {
    pub ok: bool,
    pub id: Option<u64>,
    pub problems: Vec<String>,
}

impl From<&ContentSummary> for SummaryDto {
    fn from(s: &ContentSummary) -> Self {
        Self {
            id: s.id,
            title: s.title.clone(),
            kind: s.kind.as_str().into(),
            status: s.status.as_str().into(),
        }
    }
}

impl From<&Content> for ContentDto {
    fn from(c: &Content) -> Self {
        Self {
            id: c.id,
            title: c.title.clone(),
            kind: c.kind.as_str().into(),
            mode: c.mode.map(|m| m.as_str().into()),
            status: c.status.as_str().into(),
            sections: c.sections.iter().map(SectionDto::from).collect(),
        }
    }
}

impl From<&Section> for SectionDto {
    fn from(s: &Section) -> Self {
        Self {
            subtest: s.subtest.as_str().into(),
            duration_minutes: s.duration_minutes,
            questions: s.questions.iter().map(QuestionDto::from).collect(),
        }
    }
}

impl From<&Question> for QuestionDto {
    fn from(q: &Question) -> Self {
        Self {
            kind: q.kind.as_str().into(),
            body: q.body.clone(),
            explanation: q.explanation.clone(),
            quick_trick: q.quick_trick.clone(),
            image_path: q.image_path.clone(),
            options: q
                .options
                .iter()
                .map(|o| OptionDto {
                    label: o.label.clone(),
                    body: o.body.clone(),
                    is_correct: o.is_correct,
                })
                .collect(),
            statements: q
                .statements
                .iter()
                .map(|s| StatementDto {
                    body: s.body.clone(),
                    correct: s.correct,
                })
                .collect(),
            numeric_answer: q.numeric_answer.map(|n| n.to_string()),
            numeric_tolerance: Some(q.numeric_tolerance.to_string()),
        }
    }
}

fn number(input: Option<String>) -> Result<Option<f64>, ContentError> {
    match input.as_deref().map(str::trim) {
        None | Some("") => Ok(None),
        Some(text) => parse_number(text)
            .map(Some)
            .ok_or_else(|| ContentError::InvalidValue("angka", text.to_string())),
    }
}

impl TryFrom<QuestionDto> for Question {
    type Error = ContentError;

    fn try_from(d: QuestionDto) -> Result<Self, Self::Error> {
        Ok(Self {
            kind: QuestionKind::parse(&d.kind)?,
            body: d.body,
            explanation: d.explanation,
            quick_trick: d.quick_trick.filter(|t| !t.trim().is_empty()),
            image_path: d.image_path,
            options: d
                .options
                .into_iter()
                .map(|o| AnswerOption {
                    label: o.label,
                    body: o.body,
                    is_correct: o.is_correct,
                })
                .collect(),
            statements: d
                .statements
                .into_iter()
                .map(|s| Statement {
                    body: s.body,
                    correct: s.correct,
                })
                .collect(),
            numeric_answer: number(d.numeric_answer)?,
            numeric_tolerance: number(d.numeric_tolerance)?.unwrap_or(0.0),
        })
    }
}

impl TryFrom<SectionDto> for Section {
    type Error = ContentError;

    fn try_from(d: SectionDto) -> Result<Self, Self::Error> {
        Ok(Self {
            subtest: SubtestType::parse(&d.subtest)?,
            duration_minutes: d.duration_minutes,
            questions: d
                .questions
                .into_iter()
                .map(Question::try_from)
                .collect::<Result<Vec<_>, _>>()?,
        })
    }
}
