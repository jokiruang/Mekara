use laravel::db;
use laravel::model::{create, update};

use super::mapper;
use super::models::{
    ContentRow, ContentSectionRow, ContentVersionRow, QuestionOptionRow, QuestionRow, QuestionStatementRow,
};
use crate::modules::content::application::{ContentAppError, ContentRepository, ContentSummary};
use crate::modules::content::domain::{Content, Section};

pub struct PgContentRepository;

fn repo_err(e: laravel::Error) -> ContentAppError {
    ContentAppError::Repository(e.to_string())
}

async fn write_sections(vid: u64, sections: &[Section]) -> laravel::Result<()> {
    for (i, section) in sections.iter().enumerate() {
        let srow = create!(ContentSectionRow {
            version_id: vid,
            subtest_type: section.subtest.as_str(),
            position: i as i32,
            duration_minutes: section.duration_minutes as i32,
        })
        .await?;

        for (j, q) in section.questions.iter().enumerate() {
            let qrow = create!(QuestionRow {
                section_id: srow.id,
                position: j as i32,
                kind: q.kind.as_str(),
                body: q.body.as_str(),
                explanation: q.explanation.as_str(),
                quick_trick: q.quick_trick.clone(),
                image_path: q.image_path.clone(),
                numeric_answer: q.numeric_answer,
                numeric_tolerance: q.numeric_tolerance,
            })
            .await?;

            for o in &q.options {
                create!(QuestionOptionRow {
                    question_id: qrow.id,
                    label: o.label.as_str(),
                    body: o.body.as_str(),
                    is_correct: o.is_correct,
                })
                .await?;
            }
            for (k, s) in q.statements.iter().enumerate() {
                create!(QuestionStatementRow {
                    question_id: qrow.id,
                    position: k as i32,
                    body: s.body.as_str(),
                    correct_value: s.correct,
                })
                .await?;
            }
        }
    }
    Ok(())
}

async fn load_sections(vid: u64) -> Result<Vec<Section>, ContentAppError> {
    let sections = ContentSectionRow::query()
        .filter(ContentSectionRow::version_id.eq(vid))
        .order_by(ContentSectionRow::position)
        .get()
        .await
        .map_err(repo_err)?;
    if sections.is_empty() {
        return Ok(vec![]);
    }

    let section_ids: Vec<u64> = sections.iter().map(|s| s.id).collect();
    let questions = QuestionRow::query()
        .filter(QuestionRow::section_id.is_in(section_ids))
        .order_by(QuestionRow::position)
        .get()
        .await
        .map_err(repo_err)?;

    let (options, statements) = if questions.is_empty() {
        (vec![], vec![])
    } else {
        let ids: Vec<u64> = questions.iter().map(|q| q.id).collect();
        let options = QuestionOptionRow::query()
            .filter(QuestionOptionRow::question_id.is_in(ids.clone()))
            .order_by(QuestionOptionRow::id)
            .get()
            .await
            .map_err(repo_err)?;
        let statements = QuestionStatementRow::query()
            .filter(QuestionStatementRow::question_id.is_in(ids))
            .order_by(QuestionStatementRow::position)
            .get()
            .await
            .map_err(repo_err)?;
        (options, statements)
    };

    sections
        .into_iter()
        .map(|s| mapper::to_section(s, &questions, &options, &statements))
        .collect()
}

impl ContentRepository for PgContentRepository {
    async fn insert(&self, content: &Content, by: u64) -> Result<u64, ContentAppError> {
        db::transaction(async |_tx| {
            let mut row = create!(ContentRow {
                title: content.title.as_str(),
                kind: content.kind.as_str(),
                mode: content.mode.map(|m| m.as_str().to_string()),
                status: content.status.as_str(),
                is_trial_only: content.is_trial_only,
                created_by: by,
            })
            .await?;
            let id = row.id;
            let version = create!(ContentVersionRow {
                content_id: id,
                version_no: 1
            })
            .await?;
            update!(row {
                current_version_id: Some(version.id)
            })
            .await?;
            write_sections(version.id, &content.sections).await?;
            Ok::<_, laravel::Error>(id)
        })
        .await
        .map_err(repo_err)
    }

    async fn find(&self, id: u64) -> Result<Option<Content>, ContentAppError> {
        let Some(row) = ContentRow::find(id).await.map_err(repo_err)? else {
            return Ok(None);
        };
        let sections = match row.current_version_id {
            Some(vid) => load_sections(vid).await?,
            None => vec![],
        };
        mapper::to_content(row, sections).map(Some)
    }

    async fn update(&self, content: &Content) -> Result<(), ContentAppError> {
        let id = content.id.ok_or(ContentAppError::NotFound)?;
        let found = db::transaction(async |_tx| {
            let Some(mut row) = ContentRow::find(id).await? else {
                return Ok::<_, laravel::Error>(false);
            };
            let version_id = row.current_version_id;
            update!(row {
                title: content.title.as_str(),
                mode: content.mode.map(|m| m.as_str().to_string()),
                status: content.status.as_str(),
                is_trial_only: content.is_trial_only,
            })
            .await?;
            if let Some(vid) = version_id {
                ContentSectionRow::query()
                    .filter(ContentSectionRow::version_id.eq(vid))
                    .delete()
                    .await?;
                write_sections(vid, &content.sections).await?;
            }
            Ok(true)
        })
        .await
        .map_err(repo_err)?;

        if found { Ok(()) } else { Err(ContentAppError::NotFound) }
    }

    async fn list(&self) -> Result<Vec<ContentSummary>, ContentAppError> {
        ContentRow::query()
            .order_by(ContentRow::id.desc())
            .get()
            .await
            .map_err(repo_err)?
            .iter()
            .map(mapper::to_summary)
            .collect()
    }
}
