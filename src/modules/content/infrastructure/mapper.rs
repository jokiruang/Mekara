use super::models::{ContentRow, ContentSectionRow, QuestionOptionRow, QuestionRow, QuestionStatementRow};
use crate::modules::content::application::{ContentAppError, ContentSummary};
use crate::modules::content::domain::{
    AnswerOption, Content, ContentKind, ContentMode, ContentStatus, Question, QuestionKind, Section, Statement,
    SubtestType,
};

pub(super) fn to_content(row: ContentRow, sections: Vec<Section>) -> Result<Content, ContentAppError> {
    Ok(Content {
        id: Some(row.id),
        kind: ContentKind::parse(&row.kind)?,
        mode: row.mode.as_deref().map(ContentMode::parse).transpose()?,
        status: ContentStatus::parse(&row.status)?,
        is_trial_only: row.is_trial_only,
        title: row.title,
        sections,
    })
}

pub(super) fn to_summary(row: &ContentRow) -> Result<ContentSummary, ContentAppError> {
    Ok(ContentSummary {
        id: row.id,
        title: row.title.clone(),
        kind: ContentKind::parse(&row.kind)?,
        status: ContentStatus::parse(&row.status)?,
    })
}

pub(super) fn to_section(
    row: ContentSectionRow,
    questions: &[QuestionRow],
    options: &[QuestionOptionRow],
    statements: &[QuestionStatementRow],
) -> Result<Section, ContentAppError> {
    let questions = questions
        .iter()
        .filter(|q| q.section_id == row.id)
        .map(|q| to_question(q, options, statements))
        .collect::<Result<Vec<_>, _>>()?;

    Ok(Section {
        subtest: SubtestType::parse(&row.subtest_type)?,
        duration_minutes: row.duration_minutes.max(0) as u32,
        questions,
    })
}

fn to_question(
    q: &QuestionRow,
    options: &[QuestionOptionRow],
    statements: &[QuestionStatementRow],
) -> Result<Question, ContentAppError> {
    Ok(Question {
        kind: QuestionKind::parse(&q.kind)?,
        body: q.body.clone(),
        explanation: q.explanation.clone(),
        quick_trick: q.quick_trick.clone(),
        image_path: q.image_path.clone(),
        options: options
            .iter()
            .filter(|o| o.question_id == q.id)
            .map(|o| AnswerOption {
                label: o.label.clone(),
                body: o.body.clone(),
                is_correct: o.is_correct,
            })
            .collect(),
        statements: statements
            .iter()
            .filter(|s| s.question_id == q.id)
            .map(|s| Statement {
                body: s.body.clone(),
                correct: s.correct_value,
            })
            .collect(),
        numeric_answer: q.numeric_answer,
        numeric_tolerance: q.numeric_tolerance,
    })
}
