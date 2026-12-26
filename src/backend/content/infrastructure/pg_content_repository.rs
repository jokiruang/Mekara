use laravel::db;
use serde::Deserialize;
use serde_json::Value;

use super::rows::{QuestionRow, SectionRow};
use crate::backend::content::application::{
    ContentFilter, ContentListItem, ContentRepository, ContentUsage, ImportPreview, ParsedQuestion, Published,
    PublishedContent, SectionSlots, Slot,
};
use crate::backend::content::domain::{Category, Content, ContentKind, ContentMode, ContentStatus, Question, Section};
use crate::shared::db::{decode, decode_page, like, next_code};
use crate::shared::{AppError, PER_PAGE, Page};

pub struct PgContentRepository;

#[derive(Deserialize)]
struct Head {
    id: u64,
    title: String,
    kind: String,
    mode: Option<String>,
    status: String,
    internal_note: String,
    has_draft: bool,
    working_version: Option<u64>,
    transition_seconds: u32,
}

async fn head(id: u64) -> Result<Head, AppError> {
    let row = db::query!(
        "SELECT json_build_object(
            'id', c.id, 'title', c.title, 'kind', c.kind, 'mode', c.mode, 'status', c.status,
            'internal_note', c.internal_note, 'has_draft', c.draft_version_id IS NOT NULL,
            'working_version', v.id, 'transition_seconds', COALESCE(v.transition_seconds, 0))
         FROM contents c
         LEFT JOIN content_versions v ON v.id = COALESCE(c.draft_version_id, c.current_version_id)
         WHERE c.id = {id}"
    )
    .scalar::<Value>()
    .await?
    .ok_or(AppError::NotFound)?;
    decode(Some(row))
}

async fn load(id: u64) -> Result<Content, AppError> {
    let head = head(id).await?;
    let kind = ContentKind::parse(&head.kind)?;
    let mode = head.mode.as_deref().map(ContentMode::parse).transpose()?;
    let sections = match head.working_version {
        Some(version) => load_sections(version).await?,
        None => vec![],
    };
    Ok(Content {
        id: Some(head.id),
        title: head.title,
        category: Category::from_columns(kind, mode),
        status: ContentStatus::parse(&head.status)?,
        internal_note: head.internal_note,
        transition_seconds: head.transition_seconds,
        has_draft: head.has_draft,
        sections,
    })
}

async fn load_sections(version_id: u64) -> Result<Vec<Section>, AppError> {
    let rows = db::query!(
        "SELECT COALESCE(json_agg(json_build_object(
            'id', s.id, 'subtest', s.subtest_type, 'question_target', s.question_target,
            'duration_minutes', s.duration_minutes, 'saintek_target', s.saintek_target,
            'questions', COALESCE((
                SELECT json_agg(json_build_object(
                    'id', q.id, 'kind', q.kind, 'domain', q.domain, 'topic', q.topic, 'difficulty', q.difficulty,
                    'stimulus', q.stimulus, 'image_path', q.image_path, 'body', q.body,
                    'explanation', q.explanation, 'quick_trick', q.quick_trick,
                    'numeric_answer', q.numeric_answer, 'numeric_tolerance', q.numeric_tolerance,
                    'options', COALESCE((
                        SELECT json_agg(json_build_object('label', o.label, 'body', o.body, 'is_correct', o.is_correct)
                            ORDER BY o.id)
                        FROM question_options o WHERE o.question_id = q.id), '[]'),
                    'statements', COALESCE((
                        SELECT json_agg(json_build_object('body', t.body, 'correct', t.correct_value) ORDER BY t.position)
                        FROM question_statements t WHERE t.question_id = q.id), '[]')
                ) ORDER BY q.position)
                FROM questions q WHERE q.section_id = s.id), '[]')
         ) ORDER BY s.position), '[]')
         FROM content_sections s WHERE s.version_id = {version_id}"
    )
    .scalar::<Value>()
    .await?;
    let rows: Vec<SectionRow> = decode(rows)?;
    Ok(rows.into_iter().map(Section::try_from).collect::<Result<_, _>>()?)
}

async fn load_question(id: u64) -> Result<Question, AppError> {
    let row = db::query!(
        "SELECT json_build_object(
            'id', q.id, 'kind', q.kind, 'domain', q.domain, 'topic', q.topic, 'difficulty', q.difficulty,
            'stimulus', q.stimulus, 'image_path', q.image_path, 'body', q.body,
            'explanation', q.explanation, 'quick_trick', q.quick_trick,
            'numeric_answer', q.numeric_answer, 'numeric_tolerance', q.numeric_tolerance,
            'options', COALESCE((
                SELECT json_agg(json_build_object('label', o.label, 'body', o.body, 'is_correct', o.is_correct) ORDER BY o.id)
                FROM question_options o WHERE o.question_id = q.id), '[]'),
            'statements', COALESCE((
                SELECT json_agg(json_build_object('body', t.body, 'correct', t.correct_value) ORDER BY t.position)
                FROM question_statements t WHERE t.question_id = q.id), '[]'))
         FROM questions q WHERE q.id = {id}"
    )
    .scalar::<Value>()
    .await?
    .ok_or(AppError::NotFound)?;
    let row: QuestionRow = decode(Some(row))?;
    Ok(row.try_into()?)
}

async fn new_version(content_id: u64, transition_seconds: u32) -> Result<u64, AppError> {
    let seconds = i64::from(transition_seconds);
    let id = db::query!(
        "INSERT INTO content_versions (content_id, version_no, transition_seconds)
         SELECT {content_id}, COALESCE(MAX(version_no), 0) + 1, {seconds}::bigint::int
         FROM content_versions WHERE content_id = {content_id}
         RETURNING id"
    )
    .scalar::<u64>()
    .await?
    .ok_or_else(|| AppError::system("versi tidak terbuat"))?;
    db::query!("UPDATE contents SET draft_version_id = {id}, updated_at = now() WHERE id = {content_id}")
        .update()
        .await?;
    Ok(id)
}

async fn replace_answers(question_id: u64, question: &Question) -> Result<(), AppError> {
    db::query!("DELETE FROM question_options WHERE question_id = {question_id}")
        .delete()
        .await?;
    db::query!("DELETE FROM question_statements WHERE question_id = {question_id}")
        .delete()
        .await?;
    for option in &question.options {
        let (label, body, is_correct) = (&option.label, &option.body, option.is_correct);
        db::query!(
            "INSERT INTO question_options (question_id, label, body, is_correct)
             VALUES ({question_id}, {label}, {body}, {is_correct})"
        )
        .insert()
        .await?;
    }
    for (position, statement) in question.statements.iter().enumerate() {
        let (position, body, correct) = (position as i32, &statement.body, statement.correct);
        db::query!(
            "INSERT INTO question_statements (question_id, position, body, correct_value)
             VALUES ({question_id}, {position}, {body}, {correct})"
        )
        .insert()
        .await?;
    }
    Ok(())
}

impl ContentRepository for PgContentRepository {
    async fn list(&self, filter: &ContentFilter) -> Result<Page<ContentListItem>, AppError> {
        let (q, pattern) = (filter.q.trim(), like(&filter.q));
        let (category, status, product) = (&filter.category, &filter.status, &filter.product);
        let domain = &filter.domain;
        let offset = Page::<()>::offset(filter.page);
        let rows = db::query!(
            "WITH base AS (
                SELECT c.id, c.code, c.title, c.status, p.name AS product,
                    CASE WHEN c.kind = 'subtest' THEN 'subtes' ELSE c.mode END AS category,
                    COALESCE(c.draft_version_id, c.current_version_id) AS version_id,
                    c.status = 'ready' AND c.draft_version_id IS NOT NULL AS revising
                FROM contents c
                LEFT JOIN product_items i ON i.content_id = c.id
                LEFT JOIN products p ON p.id = i.product_id
                WHERE ({q}::text = '' OR c.title ILIKE {pattern} OR c.code ILIKE {pattern})
                    AND ({status}::text = '' OR c.status = {status})
                    AND ({product}::text = '' OR ({product} = 'ada') = (p.id IS NOT NULL))
            ), matched AS (SELECT * FROM base
                WHERE ({category}::text = '' OR category = {category})
                    AND ({domain}::text = '' OR EXISTS (SELECT 1 FROM questions x
                        JOIN content_sections s ON s.id = x.section_id
                        WHERE s.version_id = base.version_id AND x.domain = {domain})))
            SELECT json_build_object(
                'total', (SELECT count(*) FROM matched),
                'items', COALESCE((SELECT json_agg(t) FROM (
                    SELECT m.*,
                        (SELECT count(*) FROM questions x JOIN content_sections s ON s.id = x.section_id
                            WHERE s.version_id = m.version_id) AS question_count,
                        (SELECT COALESCE(sum(s.duration_minutes), 0) FROM content_sections s
                            WHERE s.version_id = m.version_id) AS duration_minutes
                    FROM matched m ORDER BY m.id DESC LIMIT {PER_PAGE} OFFSET {offset}) t), '[]'))"
        )
        .scalar::<Value>()
        .await?;
        decode_page(rows, filter.page)
    }

    async fn code(&self, id: u64) -> Result<String, AppError> {
        db::query!("SELECT code FROM contents WHERE id = {id}")
            .scalar::<String>()
            .await?
            .ok_or(AppError::NotFound)
    }

    async fn insert(&self, content: &Content, by: u64) -> Result<u64, AppError> {
        let year = laravel::now().year() % 100;
        let prefix = match content.category {
            Category::Latihan => format!("LTO-{year:02}"),
            Category::Simulasi => format!("STO-{year:02}"),
            Category::Subtes => format!("SUB-{year:02}"),
        };
        let code = next_code(&prefix).await?;
        let (kind, mode) = content.category.to_columns();
        let (kind, mode) = (kind.as_str(), mode.map(|m| m.as_str()));
        let (title, note) = (&content.title, &content.internal_note);
        let id = db::query!(
            "INSERT INTO contents (code, title, kind, mode, internal_note, created_by)
             VALUES ({code}, {title}, {kind}, {mode}, {note}, {by}) RETURNING id"
        )
        .scalar::<u64>()
        .await?
        .ok_or_else(|| AppError::system("konten tidak terbuat"))?;
        if content.sections.is_empty() {
            return Ok(id);
        }
        let version_id = new_version(id, content.transition_seconds).await?;
        for (position, section) in content.sections.iter().enumerate() {
            let (position, subtest) = (position as i32, section.subtest.as_str());
            let (target, minutes) = (section.question_target as i32, section.duration_minutes as i32);
            let saintek = section.saintek_target.map(|count| count as i32);
            db::query!(
                "INSERT INTO content_sections (version_id, subtest_type, position, question_target, duration_minutes,
                    saintek_target)
                 VALUES ({version_id}, {subtest}, {position}, {target}, {minutes}, {saintek})"
            )
            .insert()
            .await?;
        }
        Ok(id)
    }

    async fn lock(&self, id: u64) -> Result<Content, AppError> {
        db::query!("SELECT id FROM contents WHERE id = {id} FOR UPDATE")
            .scalar::<u64>()
            .await?
            .ok_or(AppError::NotFound)?;
        load(id).await
    }

    async fn find(&self, id: u64) -> Result<Content, AppError> {
        load(id).await
    }

    async fn slots(&self, id: u64) -> Result<Vec<SectionSlots>, AppError> {
        Ok(load(id)
            .await?
            .sections
            .into_iter()
            .map(|section| SectionSlots {
                id: section.id.unwrap_or_default(),
                subtest: section.subtest.as_str().into(),
                question_target: section.question_target,
                duration_minutes: section.duration_minutes,
                saintek_target: section.saintek_target,
                questions: section
                    .questions
                    .iter()
                    .map(|q| Slot {
                        id: q.id.unwrap_or_default(),
                        complete: section.question_problems(q).is_empty(),
                        domain: q.domain.map(|domain| domain.as_str().into()),
                    })
                    .collect(),
            })
            .collect())
    }

    async fn save_info(&self, content: &Content) -> Result<(), AppError> {
        let id = content.id.ok_or(AppError::NotFound)?;
        let (title, note) = (&content.title, &content.internal_note);
        let seconds = content.transition_seconds as i32;
        db::query!("UPDATE contents SET title = {title}, internal_note = {note}, updated_at = now() WHERE id = {id}")
            .update()
            .await?;
        db::query!(
            "UPDATE content_versions SET transition_seconds = {seconds}
             WHERE id = (SELECT draft_version_id FROM contents WHERE id = {id})"
        )
        .update()
        .await?;
        for (position, section) in content.sections.iter().enumerate() {
            let (section_id, position, subtest) = (section.id, position as i32, section.subtest.as_str());
            let (target, minutes) = (section.question_target as i32, section.duration_minutes as i32);
            let saintek = section.saintek_target.map(|count| count as i32);
            db::query!(
                "UPDATE content_sections
                 SET position = {position}, subtest_type = {subtest}, question_target = {target},
                    duration_minutes = {minutes}, saintek_target = {saintek}
                 WHERE id = {section_id}"
            )
            .update()
            .await?;
        }
        Ok(())
    }

    async fn question(&self, content_id: u64, id: u64) -> Result<Question, AppError> {
        db::query!(
            "SELECT q.id FROM questions q
             JOIN content_sections s ON s.id = q.section_id
             JOIN content_versions v ON v.id = s.version_id
             WHERE q.id = {id} AND v.content_id = {content_id}"
        )
        .scalar::<u64>()
        .await?
        .ok_or(AppError::NotFound)?;
        load_question(id).await
    }

    async fn save_question(&self, section_id: u64, id: Option<u64>, question: &Question) -> Result<u64, AppError> {
        let q = question;
        let (kind, topic, difficulty) = (q.kind.as_str(), &q.topic, q.difficulty.as_str());
        let (stimulus, body, explanation) = (&q.stimulus, &q.body, &q.explanation);
        let (trick, image) = (&q.quick_trick, &q.image_path);
        let (answer, tolerance) = (q.numeric_answer, q.numeric_tolerance);
        let domain = q.domain.map(|domain| domain.as_str());
        let saved = match id {
            Some(id) => {
                db::query!(
                    "UPDATE questions SET kind = {kind}, topic = {topic}, difficulty = {difficulty},
                        stimulus = {stimulus}, body = {body}, explanation = {explanation}, quick_trick = {trick},
                        image_path = {image}, numeric_answer = {answer}, numeric_tolerance = {tolerance},
                        domain = {domain}
                     WHERE id = {id} AND section_id = {section_id} RETURNING id"
                )
                .scalar::<u64>()
                .await?
            }
            None => {
                db::query!(
                    "INSERT INTO questions (section_id, position, kind, topic, difficulty, stimulus, body, explanation,
                        quick_trick, image_path, numeric_answer, numeric_tolerance, domain)
                     SELECT {section_id}, COALESCE(MAX(position) + 1, 0), {kind}, {topic}, {difficulty}, {stimulus},
                        {body}, {explanation}, {trick}, {image}, {answer}::double precision, {tolerance},
                        {domain}::varchar
                     FROM questions WHERE section_id = {section_id} RETURNING id"
                )
                .scalar::<u64>()
                .await?
            }
        };
        let id = saved.ok_or(AppError::NotFound)?;
        replace_answers(id, question).await?;
        Ok(id)
    }

    async fn delete_questions(&self, content_id: u64, ids: &[u64]) -> Result<(), AppError> {
        let ids = ids.to_vec();
        db::query!(
            "DELETE FROM questions WHERE id IN ({...ids}) AND section_id IN (
                SELECT s.id FROM content_sections s JOIN contents c ON c.draft_version_id = s.version_id
                WHERE c.id = {content_id})"
        )
        .delete()
        .await?;
        Ok(())
    }

    async fn publish(&self, id: u64) -> Result<(), AppError> {
        db::query!(
            "UPDATE content_versions SET frozen_at = now()
             WHERE id = (SELECT draft_version_id FROM contents WHERE id = {id})"
        )
        .update()
        .await?;
        db::query!(
            "UPDATE contents SET current_version_id = draft_version_id, draft_version_id = NULL, status = 'ready',
                updated_at = now() WHERE id = {id}"
        )
        .update()
        .await?;
        Ok(())
    }

    async fn copy_version(&self, from_content: u64, to_content: u64) -> Result<(), AppError> {
        let source = head(from_content).await?;
        let from = source.working_version.ok_or(AppError::NotFound)?;
        let to = new_version(to_content, source.transition_seconds).await?;
        db::query!(
            "INSERT INTO content_sections (version_id, subtest_type, position, question_target, duration_minutes,
                saintek_target)
             SELECT {to}, subtest_type, position, question_target, duration_minutes, saintek_target
             FROM content_sections WHERE version_id = {from}"
        )
        .insert()
        .await?;
        db::query!(
            "INSERT INTO questions (section_id, position, kind, topic, difficulty, stimulus, body, explanation,
                quick_trick, image_path, numeric_answer, numeric_tolerance, domain)
             SELECT n.id, q.position, q.kind, q.topic, q.difficulty, q.stimulus, q.body, q.explanation,
                q.quick_trick, q.image_path, q.numeric_answer, q.numeric_tolerance, q.domain
             FROM questions q
             JOIN content_sections o ON o.id = q.section_id AND o.version_id = {from}
             JOIN content_sections n ON n.version_id = {to} AND n.position = o.position"
        )
        .insert()
        .await?;
        db::query!(
            "INSERT INTO question_options (question_id, label, body, is_correct)
             SELECT nq.id, a.label, a.body, a.is_correct
             FROM question_options a
             JOIN questions q ON q.id = a.question_id
             JOIN content_sections o ON o.id = q.section_id AND o.version_id = {from}
             JOIN content_sections n ON n.version_id = {to} AND n.position = o.position
             JOIN questions nq ON nq.section_id = n.id AND nq.position = q.position
             ORDER BY a.id"
        )
        .insert()
        .await?;
        db::query!(
            "INSERT INTO question_statements (question_id, position, body, correct_value)
             SELECT nq.id, a.position, a.body, a.correct_value
             FROM question_statements a
             JOIN questions q ON q.id = a.question_id
             JOIN content_sections o ON o.id = q.section_id AND o.version_id = {from}
             JOIN content_sections n ON n.version_id = {to} AND n.position = o.position
             JOIN questions nq ON nq.section_id = n.id AND nq.position = q.position"
        )
        .insert()
        .await?;
        Ok(())
    }

    async fn archive(&self, id: u64) -> Result<(), AppError> {
        db::query!("UPDATE contents SET status = 'archived', updated_at = now() WHERE id = {id}")
            .update()
            .await?;
        Ok(())
    }

    async fn unarchive(&self, id: u64) -> Result<(), AppError> {
        db::query!(
            "UPDATE contents SET status = CASE WHEN current_version_id IS NULL THEN 'draft' ELSE 'ready' END,
                updated_at = now() WHERE id = {id}"
        )
        .update()
        .await?;
        Ok(())
    }

    async fn delete(&self, id: u64) -> Result<(), AppError> {
        db::query!("DELETE FROM product_items WHERE content_id = {id}")
            .delete()
            .await?;
        db::query!("DELETE FROM contents WHERE id = {id}").delete().await?;
        Ok(())
    }

    async fn usage(&self, ids: &[u64]) -> Result<Vec<ContentUsage>, AppError> {
        let ids = ids.to_vec();
        let rows = db::query!(
            "SELECT COALESCE(json_agg(json_build_object('id', c.id, 'title', c.title, 'archived', c.status = 'archived',
                'deletable', u.reason IS NULL, 'reason', COALESCE(u.reason, '')) ORDER BY c.id), '[]')
             FROM contents c CROSS JOIN LATERAL (SELECT CASE
                WHEN EXISTS (SELECT 1 FROM attempts x WHERE x.content_id = c.id) THEN 'sudah dikerjakan siswa'
                WHEN EXISTS (SELECT 1 FROM entitlements x WHERE x.content_id = c.id) THEN 'sudah dimiliki siswa'
                ELSE (SELECT CASE WHEN p.status = 'published' THEN 'masih dijual di produk ' || p.name
                        ELSE 'produk ' || p.name || ' sudah punya pesanan atau klaim' END
                    FROM product_items i JOIN products p ON p.id = i.product_id
                    WHERE i.content_id = c.id AND (p.status = 'published'
                        OR EXISTS (SELECT 1 FROM orders o WHERE o.product_id = p.id)
                        OR EXISTS (SELECT 1 FROM free_trial_claims f WHERE f.product_id = p.id)
                        OR EXISTS (SELECT 1 FROM entitlements e WHERE e.product_id = p.id)) LIMIT 1)
                END AS reason) u
             WHERE c.id IN ({...ids})"
        )
        .scalar::<Value>()
        .await?;
        decode(rows)
    }

    async fn save_import(
        &self,
        content_id: u64,
        file_name: &str,
        preview: &ImportPreview,
        questions: &[ParsedQuestion],
        by: u64,
    ) -> Result<u64, AppError> {
        let (valid, invalid) = (preview.valid as i32, preview.invalid as i32);
        let payload = serde_json::to_value(questions).map_err(AppError::system)?;
        db::query!(
            "INSERT INTO import_batches (content_id, file_name, valid_count, invalid_count, payload, created_by)
             VALUES ({content_id}, {file_name}, {valid}, {invalid}, {payload}, {by}) RETURNING id"
        )
        .scalar::<u64>()
        .await?
        .ok_or_else(|| AppError::system("batch import tidak terbuat"))
    }

    async fn take_import(&self, batch_id: u64) -> Result<(u64, Vec<ParsedQuestion>), AppError> {
        let row = db::query!(
            "UPDATE import_batches SET confirmed_at = now()
             WHERE id = {batch_id} AND confirmed_at IS NULL AND invalid_count = 0 AND valid_count > 0
             RETURNING json_build_array(content_id, payload)"
        )
        .scalar::<Value>()
        .await?
        .ok_or(AppError::NotFound)?;
        decode(Some(row))
    }
}

impl PublishedContent for PgContentRepository {
    async fn published(&self, content_id: u64) -> Result<Published, AppError> {
        let row = db::query!(
            "SELECT json_build_object('version_id', v.id, 'title', c.title,
                'category', CASE WHEN c.kind = 'subtest' THEN 'subtes' ELSE c.mode END,
                'transition_seconds', v.transition_seconds)
             FROM contents c JOIN content_versions v ON v.id = c.current_version_id WHERE c.id = {content_id}"
        )
        .scalar::<Value>()
        .await?
        .ok_or(AppError::NotFound)?;
        decode(Some(row))
    }

    async fn version(&self, version_id: u64) -> Result<Vec<Section>, AppError> {
        load_sections(version_id).await
    }

    async fn question_by_id(&self, id: u64) -> Result<Question, AppError> {
        load_question(id).await
    }

    async fn replace_key(&self, id: u64, question: &Question) -> Result<(), AppError> {
        let answer = question.numeric_answer;
        db::query!("UPDATE questions SET numeric_answer = {answer} WHERE id = {id}")
            .update()
            .await?;
        replace_answers(id, question).await
    }
}

impl PgContentRepository {
    pub async fn is_ready(&self, id: u64) -> Result<bool, AppError> {
        Ok(
            db::query!("SELECT EXISTS (SELECT 1 FROM contents WHERE id = {id} AND status = 'ready')")
                .scalar::<bool>()
                .await?
                .unwrap_or(false),
        )
    }

    pub async fn ready_options(&self) -> Result<Value, AppError> {
        let rows = db::query!(
            "SELECT COALESCE(json_agg(json_build_object('value', id::text, 'label', code || ' ' || title)
                ORDER BY id DESC), '[]') FROM contents WHERE status = 'ready'"
        )
        .scalar::<Value>()
        .await?;
        Ok(rows.unwrap_or_default())
    }
}
