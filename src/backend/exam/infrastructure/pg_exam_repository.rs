use laravel::db;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::backend::exam::application::{
    AnswerInput, Attempt, AttemptRow, ExamRepository, Graded, Notice, OwnedContent, SavedAnswer, SectionScore,
    TrackerPoint,
};
use crate::backend::exam::domain::{GRACE_SECS, Mode, SectionStatus, TimedSection, Timeline};
use crate::shared::AppError;
use crate::shared::db::decode;

pub struct PgExamRepository;

#[derive(Deserialize)]
struct SectionRow {
    section_id: u64,
    duration_secs: i64,
    status: String,
    starts_at: Option<i64>,
    deadline_at: Option<i64>,
    finished_at: Option<i64>,
}

#[derive(Deserialize)]
struct Raw {
    id: u64,
    user_id: u64,
    content_id: u64,
    version_id: u64,
    title: String,
    mode: String,
    attempt_no: i32,
    status: String,
    device_token: String,
    transition_seconds: i64,
    sections: Vec<SectionRow>,
}

async fn load(id: u64) -> Result<Attempt, AppError> {
    let row = db::query!(
        "SELECT json_build_object('id', a.id, 'user_id', a.user_id, 'content_id', a.content_id,
            'version_id', a.version_id, 'title', c.title, 'mode', a.mode, 'attempt_no', a.attempt_no,
            'status', a.status, 'device_token', a.device_token, 'transition_seconds', a.transition_seconds,
            'sections', (SELECT json_agg(json_build_object('section_id', t.section_id,
                'duration_secs', s.duration_minutes * 60, 'status', t.status,
                'starts_at', extract(epoch FROM t.starts_at)::bigint,
                'deadline_at', extract(epoch FROM t.deadline_at)::bigint,
                'finished_at', extract(epoch FROM t.finished_at)::bigint) ORDER BY t.position)
                FROM attempt_sections t JOIN content_sections s ON s.id = t.section_id WHERE t.attempt_id = a.id))
         FROM attempts a JOIN contents c ON c.id = a.content_id WHERE a.id = {id}"
    )
    .scalar::<Value>()
    .await?
    .ok_or(AppError::NotFound)?;
    let raw: Raw = decode(Some(row))?;
    let corrupt = || AppError::system("jadwal ujian berisi nilai yang tidak dikenal");
    let sections = raw
        .sections
        .into_iter()
        .map(|s| {
            Ok(TimedSection {
                section_id: s.section_id,
                duration_secs: s.duration_secs,
                status: SectionStatus::parse(&s.status).ok_or_else(corrupt)?,
                starts_at: s.starts_at,
                deadline_at: s.deadline_at,
                finished_at: s.finished_at,
            })
        })
        .collect::<Result<_, AppError>>()?;
    Ok(Attempt {
        id: raw.id,
        user_id: raw.user_id,
        content_id: raw.content_id,
        version_id: raw.version_id,
        title: raw.title,
        timeline: Timeline {
            mode: Mode::parse(&raw.mode).ok_or_else(corrupt)?,
            transition_secs: raw.transition_seconds,
            sections,
        },
        mode: raw.mode,
        attempt_no: raw.attempt_no,
        finished: raw.status == "finished",
        device_token: raw.device_token,
    })
}

impl ExamRepository for PgExamRepository {
    async fn lock_student(&self, user_id: u64) -> Result<(), AppError> {
        db::query!("SELECT id FROM users WHERE id = {user_id} FOR NO KEY UPDATE")
            .scalar::<u64>()
            .await?
            .ok_or(AppError::NotFound)?;
        Ok(())
    }

    async fn locked_id(&self, user_id: u64) -> Result<Option<u64>, AppError> {
        Ok(db::query!(
            "SELECT a.id FROM attempts a JOIN attempt_sections s ON s.attempt_id = a.id AND s.status = 'active'
             WHERE a.user_id = {user_id} AND a.status = 'active' LIMIT 1"
        )
        .scalar::<u64>()
        .await?)
    }

    async fn open_id(&self, user_id: u64, content_id: u64) -> Result<Option<u64>, AppError> {
        Ok(db::query!(
            "SELECT id FROM attempts WHERE user_id = {user_id} AND content_id = {content_id} AND status = 'active'"
        )
        .scalar::<u64>()
        .await?)
    }

    async fn count(&self, user_id: u64, content_id: u64) -> Result<i64, AppError> {
        Ok(
            db::query!("SELECT count(*) FROM attempts WHERE user_id = {user_id} AND content_id = {content_id}")
                .scalar::<i64>()
                .await?
                .unwrap_or(0),
        )
    }

    async fn insert(
        &self,
        user_id: u64,
        content_id: u64,
        version_id: u64,
        attempt_no: i64,
        mode: &str,
        device_token: &str,
        timeline: &Timeline,
    ) -> Result<u64, AppError> {
        let transition = timeline.transition_secs;
        let id = db::query!(
            "INSERT INTO attempts (user_id, content_id, version_id, attempt_no, mode, device_token, transition_seconds)
             VALUES ({user_id}, {content_id}, {version_id}, {attempt_no}, {mode}, {device_token}, {transition})
             RETURNING id"
        )
        .scalar::<u64>()
        .await?
        .ok_or_else(|| AppError::system("percobaan tidak terbuat"))?;
        for (position, section) in timeline.sections.iter().enumerate() {
            let (position, section_id) = (position as i32, section.section_id);
            db::query!(
                "INSERT INTO attempt_sections (attempt_id, section_id, position) VALUES ({id}, {section_id}, {position})"
            )
            .insert()
            .await?;
        }
        self.save_timeline(id, timeline).await?;
        Ok(id)
    }

    async fn find(&self, id: u64) -> Result<Attempt, AppError> {
        load(id).await
    }

    async fn lock(&self, id: u64) -> Result<Attempt, AppError> {
        db::query!("SELECT id FROM attempts WHERE id = {id} FOR UPDATE")
            .scalar::<u64>()
            .await?
            .ok_or(AppError::NotFound)?;
        load(id).await
    }

    async fn save_timeline(&self, id: u64, timeline: &Timeline) -> Result<(), AppError> {
        // Yang selesai ditulis dulu, karena hanya satu subtes boleh aktif dalam satu waktu.
        let mut sections: Vec<_> = timeline.sections.iter().collect();
        sections.sort_by_key(|s| s.status != SectionStatus::Done);
        for section in sections {
            let (section_id, status) = (section.section_id, section.status.as_str());
            let (starts, deadline, finished) = (section.starts_at, section.deadline_at, section.finished_at);
            db::query!(
                "UPDATE attempt_sections SET status = {status}, starts_at = to_timestamp({starts}::bigint),
                    deadline_at = to_timestamp({deadline}::bigint), finished_at = to_timestamp({finished}::bigint)
                 WHERE attempt_id = {id} AND section_id = {section_id}"
            )
            .update()
            .await?;
        }
        Ok(())
    }

    async fn set_device(&self, id: u64, token: &str) -> Result<(), AppError> {
        db::query!("UPDATE attempts SET device_token = {token} WHERE id = {id} AND status = 'active'")
            .update()
            .await?;
        Ok(())
    }

    async fn save_answers(
        &self,
        id: u64,
        user_id: u64,
        token: &str,
        answers: &[AnswerInput],
    ) -> Result<bool, AppError> {
        let payload = serde_json::to_value(answers).map_err(AppError::system)?;
        // FOR SHARE menahan penilaian sampai simpanan ini selesai, dan sebaliknya.
        let rooms = db::query!(
            "WITH room AS (
                SELECT a.id, s.section_id FROM attempts a
                JOIN attempt_sections s ON s.attempt_id = a.id AND s.status = 'active'
                    AND clock_timestamp() >= s.starts_at AND clock_timestamp() <= s.deadline_at + make_interval(secs => {GRACE_SECS}::bigint)
                WHERE a.id = {id} AND a.user_id = {user_id} AND a.device_token = {token} AND a.status = 'active'
                FOR SHARE OF a
            ), saved AS (
            INSERT INTO attempt_answers (attempt_id, question_id, answer, flagged, revision)
            SELECT room.id, q.id, x.answer, x.flagged, x.revision
            FROM room
            CROSS JOIN jsonb_to_recordset({payload}::jsonb)
                AS x(question_id bigint, answer jsonb, flagged boolean, revision bigint)
            JOIN questions q ON q.id = x.question_id AND q.section_id = room.section_id
            ON CONFLICT (attempt_id, question_id) DO UPDATE
                SET answer = EXCLUDED.answer, flagged = EXCLUDED.flagged, revision = EXCLUDED.revision, updated_at = now()
                WHERE attempt_answers.revision < EXCLUDED.revision
            ) SELECT count(*) FROM room"
        )
        .scalar::<i64>()
        .await?;
        Ok(rooms.unwrap_or(0) > 0)
    }

    async fn answers(&self, id: u64) -> Result<Vec<SavedAnswer>, AppError> {
        let rows = db::query!(
            "SELECT COALESCE(json_agg(json_build_object('question_id', question_id, 'answer', answer,
                'flagged', flagged, 'is_correct', is_correct, 'revision', revision)), '[]')
             FROM attempt_answers WHERE attempt_id = {id}"
        )
        .scalar::<Value>()
        .await?;
        decode(rows)
    }

    async fn save_result(
        &self,
        id: u64,
        graded: &[Graded],
        scores: &[SectionScore],
        automatic: bool,
    ) -> Result<(), AppError> {
        let (graded, rows) = (json!(graded), json!(scores));
        db::query!(
            "UPDATE attempt_answers t SET is_correct = x.is_correct
             FROM jsonb_to_recordset({graded}::jsonb) AS x(question_id bigint, is_correct boolean)
             WHERE t.attempt_id = {id} AND t.question_id = x.question_id"
        )
        .update()
        .await?;
        db::query!(
            "UPDATE attempt_sections t SET correct_count = x.correct, wrong_count = x.wrong, blank_count = x.blank
             FROM jsonb_to_recordset({rows}::jsonb) AS x(section_id bigint, correct int, wrong int, blank int)
             WHERE t.attempt_id = {id} AND t.section_id = x.section_id"
        )
        .update()
        .await?;
        let correct: i64 = scores.iter().map(|s| s.correct).sum();
        let valid: i64 = scores.iter().map(|s| s.correct + s.wrong + s.blank).sum();
        db::query!(
            "UPDATE attempts SET status = 'finished', correct_count = {correct}, valid_count = {valid},
                auto_submitted = auto_submitted OR {automatic}, needs_regrade = false,
                finished_at = COALESCE(finished_at,
                    (SELECT max(finished_at) FROM attempt_sections WHERE attempt_id = {id}), now())
             WHERE id = {id}"
        )
        .update()
        .await?;
        Ok(())
    }

    async fn scores(&self, id: u64) -> Result<Vec<SectionScore>, AppError> {
        let rows = db::query!(
            "SELECT COALESCE(json_agg(json_build_object('section_id', section_id, 'correct', COALESCE(correct_count, 0),
                'wrong', COALESCE(wrong_count, 0), 'blank', COALESCE(blank_count, 0)) ORDER BY position), '[]')
             FROM attempt_sections WHERE attempt_id = {id}"
        )
        .scalar::<Value>()
        .await?;
        decode(rows)
    }

    async fn excluded(&self, version_id: u64) -> Result<Vec<u64>, AppError> {
        Ok(db::query!(
            "SELECT q.id FROM questions q JOIN content_sections s ON s.id = q.section_id
             WHERE s.version_id = {version_id} AND q.excluded_at IS NOT NULL"
        )
        .select_as::<u64>()
        .await?)
    }

    async fn mark_regrade(&self, question_id: u64) -> Result<u64, AppError> {
        Ok(db::query!(
            "UPDATE attempts SET needs_regrade = true WHERE status = 'finished' AND version_id =
                (SELECT s.version_id FROM questions q JOIN content_sections s ON s.id = q.section_id
                 WHERE q.id = {question_id})"
        )
        .update()
        .await?)
    }

    async fn awaiting_regrade(&self) -> Result<Vec<(u64, u64)>, AppError> {
        let rows = db::query!(
            "SELECT COALESCE(json_agg(json_build_array(id, version_id)), '[]')
             FROM (SELECT id, version_id FROM attempts WHERE needs_regrade ORDER BY id LIMIT 2000) t"
        )
        .scalar::<Value>()
        .await?;
        decode(rows)
    }

    async fn overdue(&self) -> Result<Vec<u64>, AppError> {
        Ok(db::query!(
            "SELECT attempt_id FROM attempt_sections
             WHERE status = 'active' AND deadline_at < now() - make_interval(secs => {GRACE_SECS}::bigint)
             ORDER BY deadline_at LIMIT 500"
        )
        .select_as::<u64>()
        .await?)
    }

    async fn history(&self, user_id: u64, content_id: u64) -> Result<Vec<AttemptRow>, AppError> {
        let rows = db::query!(
            "SELECT COALESCE(json_agg(json_build_object('id', id, 'attempt_no', attempt_no, 'status', status,
                'correct_count', correct_count, 'valid_count', valid_count, 'started_at', started_at,
                'finished_at', finished_at) ORDER BY attempt_no DESC), '[]')
             FROM attempts WHERE user_id = {user_id} AND content_id = {content_id}"
        )
        .scalar::<Value>()
        .await?;
        decode(rows)
    }

    async fn owned(&self, user_id: u64) -> Result<Vec<OwnedContent>, AppError> {
        let rows = db::query!(
            "SELECT COALESCE(json_agg(t), '[]') FROM (
                SELECT c.id, c.code, c.title, CASE WHEN c.kind = 'subtest' THEN 'subtes' ELSE c.mode END AS category,
                    (SELECT p.name FROM products p JOIN product_items i ON i.product_id = p.id
                        WHERE i.content_id = c.id) AS product_name,
                    (SELECT count(*) FROM questions q JOIN content_sections s ON s.id = q.section_id
                        WHERE s.version_id = c.current_version_id) AS question_count,
                    (SELECT COALESCE(sum(s.duration_minutes), 0) FROM content_sections s
                        WHERE s.version_id = c.current_version_id) AS duration_minutes,
                    (SELECT count(*) FROM attempts a WHERE a.user_id = {user_id} AND a.content_id = c.id) AS attempts_used,
                    (SELECT a.id FROM attempts a WHERE a.user_id = {user_id} AND a.content_id = c.id
                        AND a.status = 'active') AS active_attempt_id,
                    (SELECT max(a.correct_count * 100.0 / NULLIF(a.valid_count, 0)) FROM attempts a
                        WHERE a.user_id = {user_id} AND a.content_id = c.id AND a.status = 'finished') AS best_accuracy,
                    e.granted_at
                FROM (SELECT content_id, max(created_at) AS granted_at FROM entitlements
                    WHERE user_id = {user_id} AND revoked_at IS NULL GROUP BY content_id) e
                JOIN contents c ON c.id = e.content_id AND c.current_version_id IS NOT NULL
                ORDER BY e.granted_at DESC, c.id) t"
        )
        .scalar::<Value>()
        .await?;
        decode(rows)
    }

    async fn tracker(&self, user_id: u64) -> Result<Vec<TrackerPoint>, AppError> {
        let rows = db::query!(
            "SELECT COALESCE(json_agg(json_build_object('attempt_id', a.id, 'title', c.title, 'category', a.mode,
                'finished_at', a.finished_at, 'correct', a.correct_count, 'valid', a.valid_count,
                'sections', (SELECT json_agg(json_build_object('subtest', s.subtest_type,
                    'correct', COALESCE(t.correct_count, 0),
                    'valid', COALESCE(t.correct_count + t.wrong_count + t.blank_count, 0)) ORDER BY t.position)
                    FROM attempt_sections t JOIN content_sections s ON s.id = t.section_id WHERE t.attempt_id = a.id)
             ) ORDER BY a.finished_at), '[]')
             FROM attempts a JOIN contents c ON c.id = a.content_id
             WHERE a.user_id = {user_id} AND a.attempt_no = 1 AND a.status = 'finished'"
        )
        .scalar::<Value>()
        .await?;
        decode(rows)
    }

    async fn reviewed_question(&self, user_id: u64, question_id: u64) -> Result<bool, AppError> {
        Ok(db::query!(
            "SELECT EXISTS (SELECT 1 FROM attempts a
                JOIN content_sections s ON s.version_id = a.version_id
                JOIN questions q ON q.section_id = s.id
                WHERE a.user_id = {user_id} AND a.status = 'finished' AND q.id = {question_id})"
        )
        .scalar::<bool>()
        .await?
        .unwrap_or(false))
    }

    async fn notices(&self, user_id: u64) -> Result<Vec<Notice>, AppError> {
        let rows = db::query!(
            "SELECT COALESCE(json_agg(t ORDER BY t.at DESC), '[]') FROM (
                SELECT * FROM (
                    SELECT 'claim_' || status AS kind,
                        CASE WHEN status = 'approved' THEN 'Klaim ' || product_name || ' disetujui.'
                            ELSE 'Klaim ' || product_name || ' ditolak: ' || reject_reason END AS text,
                        CASE WHEN status = 'approved' THEN '/my-tryouts' ELSE '/claim/' || product_id END AS href,
                        reviewed_at AS at
                    FROM free_trial_claims WHERE user_id = {user_id} AND reviewed_at IS NOT NULL
                    UNION ALL
                    SELECT 'paid', 'Pembayaran ' || product_name || ' sudah terverifikasi.', '/orders/' || id, paid_at
                    FROM orders WHERE user_id = {user_id} AND paid_at IS NOT NULL
                    UNION ALL
                    SELECT 'access_granted', 'Kamu mendapat akses ke ' || c.title || '.', '/my-tryouts/' || c.id, e.created_at
                    FROM entitlements e JOIN contents c ON c.id = e.content_id
                    WHERE e.user_id = {user_id} AND e.source_type = 'manual' AND e.revoked_at IS NULL
                    UNION ALL
                    SELECT 'access_revoked', 'Akses ke ' || c.title || ' dicabut.', '/my-tryouts?popup=bantuan', e.revoked_at
                    FROM entitlements e JOIN contents c ON c.id = e.content_id
                    WHERE e.user_id = {user_id} AND e.revoked_at IS NOT NULL
                ) n WHERE n.at > now() - interval '14 days' ORDER BY n.at DESC LIMIT 5) t"
        )
        .scalar::<Value>()
        .await?;
        decode(rows)
    }

    async fn may_download(&self, user_id: u64, content_id: u64) -> Result<Option<u64>, AppError> {
        Ok(db::query!(
            "SELECT a.version_id FROM attempts a
             WHERE a.user_id = {user_id} AND a.content_id = {content_id} AND a.status = 'finished'
                AND EXISTS (SELECT 1 FROM entitlements e WHERE e.user_id = a.user_id AND e.content_id = a.content_id
                    AND e.revoked_at IS NULL AND e.source_type IN ('purchase', 'manual'))
             ORDER BY a.attempt_no DESC LIMIT 1"
        )
        .scalar::<u64>()
        .await?)
    }

    async fn favorite_ids(&self, user_id: u64) -> Result<Vec<u64>, AppError> {
        Ok(
            db::query!("SELECT question_id FROM favorites WHERE user_id = {user_id}")
                .select_as::<u64>()
                .await?,
        )
    }

    async fn favorites(&self, user_id: u64) -> Result<Vec<(u64, String)>, AppError> {
        let rows = db::query!(
            "SELECT COALESCE(json_agg(json_build_array(t.question_id, t.title)), '[]') FROM (
                SELECT f.question_id, c.title FROM favorites f
                JOIN questions q ON q.id = f.question_id
                JOIN content_sections s ON s.id = q.section_id
                JOIN content_versions v ON v.id = s.version_id
                JOIN contents c ON c.id = v.content_id
                WHERE f.user_id = {user_id} AND EXISTS (SELECT 1 FROM entitlements e
                    WHERE e.user_id = f.user_id AND e.content_id = c.id AND e.revoked_at IS NULL)
                ORDER BY f.created_at DESC LIMIT 100) t"
        )
        .scalar::<Value>()
        .await?;
        decode(rows)
    }

    async fn toggle_favorite(&self, user_id: u64, question_id: u64) -> Result<bool, AppError> {
        let removed = db::query!("DELETE FROM favorites WHERE user_id = {user_id} AND question_id = {question_id}")
            .delete()
            .await?;
        if removed > 0 {
            return Ok(false);
        }
        db::query!(
            "INSERT INTO favorites (user_id, question_id) VALUES ({user_id}, {question_id}) ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
        Ok(true)
    }
}
