use laravel::db;
use serde_json::Value;

use crate::backend::reports::application::{ReportFilter, ReportListItem, ReportRepository};
use crate::backend::reports::domain::ReportStatus;
use crate::shared::db::{decode_page, like};
use crate::shared::{AppError, PER_PAGE, Page};

pub struct PgReportRepository;

impl ReportRepository for PgReportRepository {
    async fn list(&self, filter: &ReportFilter) -> Result<Page<ReportListItem>, AppError> {
        let (q, pattern) = (filter.q.trim(), like(&filter.q));
        let (kind, status) = (&filter.kind, &filter.status);
        let offset = Page::<()>::offset(filter.page);
        let rows = db::query!(
            "WITH matched AS (
                SELECT r.id, r.question_id, c.id AS content_id, c.title AS content_title,
                    upper(s.subtest_type) || ' nomor ' ||
                        (SELECT count(*) FROM questions x WHERE x.section_id = q.section_id AND x.position <= q.position)
                        || ', versi ' || v.version_no AS location,
                    q.body AS question_body, q.excluded_at IS NOT NULL AS excluded, r.kind, r.note,
                    u.name AS user_name, r.status, r.resolution_note, r.created_at
                FROM question_reports r
                JOIN questions q ON q.id = r.question_id
                JOIN content_sections s ON s.id = q.section_id
                JOIN content_versions v ON v.id = s.version_id
                JOIN contents c ON c.id = v.content_id
                JOIN users u ON u.id = r.user_id
                WHERE ({q}::text = '' OR c.title ILIKE {pattern} OR q.body ILIKE {pattern} OR u.name ILIKE {pattern})
                    AND ({kind}::text = '' OR r.kind = {kind})
                    AND ({status}::text = '' OR r.status = {status})
            )
            SELECT json_build_object('total', (SELECT count(*) FROM matched),
                'items', COALESCE((SELECT json_agg(t) FROM (
                    SELECT * FROM matched ORDER BY status IN ('pending', 'in_review') DESC, id DESC
                    LIMIT {PER_PAGE} OFFSET {offset}) t), '[]'))"
        )
        .scalar::<Value>()
        .await?;
        decode_page(rows, filter.page)
    }

    async fn insert(&self, question_id: u64, user_id: u64, kind: &str, note: &str) -> Result<u64, AppError> {
        db::query!(
            "INSERT INTO question_reports (question_id, user_id, kind, note)
             VALUES ({question_id}, {user_id}, {kind}, {note}) ON CONFLICT DO NOTHING RETURNING id"
        )
        .scalar::<u64>()
        .await?
        .ok_or_else(|| AppError::invalid("Laporanmu untuk soal ini masih diperiksa."))
    }

    async fn set_status(&self, id: u64, status: ReportStatus, note: &str, by: u64) -> Result<bool, AppError> {
        let status = status.as_str();
        let updated = db::query!(
            "UPDATE question_reports SET status = {status}, resolution_note = NULLIF({note}::text, ''),
                handled_by = {by}, updated_at = now() WHERE id = {id}"
        )
        .update()
        .await
        .map_err(|error| {
            if db::is_unique_violation(&error) {
                AppError::invalid("Siswa ini sudah punya laporan baru untuk soal yang sama.")
            } else {
                error.into()
            }
        })?;
        Ok(updated > 0)
    }

    async fn exclude(&self, question_id: u64) -> Result<bool, AppError> {
        let updated =
            db::query!("UPDATE questions SET excluded_at = now() WHERE id = {question_id} AND excluded_at IS NULL")
                .update()
                .await?;
        Ok(updated > 0)
    }
}
