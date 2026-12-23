use serde::Deserialize;

use crate::modules::content::domain::{
    AnswerOption, ContentError, Difficulty, Question, QuestionKind, Section, Statement, SubtestType,
};

#[derive(Deserialize)]
pub struct SectionRow {
    pub id: u64,
    pub subtest: String,
    pub question_target: u32,
    pub duration_minutes: u32,
    pub questions: Vec<QuestionRow>,
}

#[derive(Deserialize)]
pub struct QuestionRow {
    pub id: u64,
    pub kind: String,
    pub topic: String,
    pub difficulty: String,
    pub stimulus: String,
    pub image_path: Option<String>,
    pub body: String,
    pub explanation: String,
    pub quick_trick: Option<String>,
    pub numeric_answer: Option<f64>,
    pub numeric_tolerance: f64,
    pub options: Vec<OptionRow>,
    pub statements: Vec<StatementRow>,
}

#[derive(Deserialize)]
pub struct OptionRow {
    pub label: String,
    pub body: String,
    pub is_correct: bool,
}

#[derive(Deserialize)]
pub struct StatementRow {
    pub body: String,
    pub correct: Option<bool>,
}

impl TryFrom<SectionRow> for Section {
    type Error = ContentError;

    fn try_from(row: SectionRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Some(row.id),
            subtest: SubtestType::parse(&row.subtest)?,
            question_target: row.question_target,
            duration_minutes: row.duration_minutes,
            questions: row
                .questions
                .into_iter()
                .map(Question::try_from)
                .collect::<Result<_, _>>()?,
        })
    }
}

impl TryFrom<QuestionRow> for Question {
    type Error = ContentError;

    fn try_from(row: QuestionRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: Some(row.id),
            kind: QuestionKind::parse(&row.kind)?,
            topic: row.topic,
            difficulty: Difficulty::parse(&row.difficulty)?,
            stimulus: row.stimulus,
            image_path: row.image_path,
            body: row.body,
            explanation: row.explanation,
            quick_trick: row.quick_trick,
            numeric_answer: row.numeric_answer,
            numeric_tolerance: row.numeric_tolerance,
            options: row
                .options
                .into_iter()
                .map(|o| AnswerOption {
                    label: o.label,
                    body: o.body,
                    is_correct: o.is_correct,
                })
                .collect(),
            statements: row
                .statements
                .into_iter()
                .map(|s| Statement {
                    body: s.body,
                    correct: s.correct,
                })
                .collect(),
        })
    }
}
