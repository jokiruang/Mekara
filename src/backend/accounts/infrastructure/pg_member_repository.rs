use laravel::db;
use serde_json::Value;

use super::models::User;
use crate::backend::accounts::application::{
    AdminListItem, Member, MemberFilter, MemberRepository, Profile, StudentDetail, StudentListItem,
};
use crate::backend::accounts::domain::AccountStatus;
use crate::shared::db::{decode, decode_page, like};
use crate::shared::{AppError, Page};

pub struct PgMemberRepository;

impl MemberRepository for PgMemberRepository {
    async fn students(&self, filter: &MemberFilter) -> Result<Page<StudentListItem>, AppError> {
        let (q, pattern) = (filter.q.trim(), like(&filter.q));
        let (source, status, limit) = (&filter.source, &filter.status, filter.limit);
        let offset = Page::<()>::offset(filter.page);
        let rows = db::query!(
            "WITH matched AS (
                SELECT id, 'USR-' || lpad(id::text, 5, '0') AS code, name, email, school, domicile,
                    referral_source AS source, status, created_at AS registered_at
                FROM users
                WHERE role = 'user'
                    AND ({q}::text = '' OR name ILIKE {pattern} OR email ILIKE {pattern} OR school ILIKE {pattern})
                    AND ({source}::text = '' OR referral_source = {source})
                    AND ({status}::text = '' OR status = {status})
            )
            SELECT json_build_object('total', (SELECT count(*) FROM matched),
                'items', COALESCE((SELECT json_agg(t) FROM (
                    SELECT * FROM matched ORDER BY id DESC LIMIT {limit} OFFSET {offset}) t), '[]'))"
        )
        .scalar::<Value>()
        .await?;
        decode_page(rows, filter.page)
    }

    async fn student(&self, id: u64) -> Result<StudentDetail, AppError> {
        let row = db::query!(
            "SELECT json_build_object('registered_at', u.created_at, 'last_login_at', u.last_login_at,
                'paid_total_idr', (SELECT COALESCE(sum(amount_idr - succeeded_refund_idr), 0) FROM order_summaries o
                    WHERE o.user_id = u.id AND o.status = 'paid'),
                'accesses', COALESCE((SELECT json_agg(json_build_object('entitlement_id', e.id, 'source', e.source_type,
                    'content_title', c.title, 'attempts_left', 5 - (SELECT count(*) FROM attempts a
                        WHERE a.user_id = u.id AND a.content_id = c.id)) ORDER BY e.id DESC)
                    FROM entitlements e JOIN contents c ON c.id = e.content_id
                    WHERE e.user_id = u.id AND e.revoked_at IS NULL), '[]'))
             FROM users u WHERE u.id = {id} AND u.role = 'user'"
        )
        .scalar::<Value>()
        .await?
        .ok_or(AppError::NotFound)?;
        decode(Some(row))
    }

    async fn admins(&self, filter: &MemberFilter, viewer: u64) -> Result<Page<AdminListItem>, AppError> {
        let (q, pattern) = (filter.q.trim(), like(&filter.q));
        let (status, limit) = (&filter.status, filter.limit);
        let offset = Page::<()>::offset(filter.page);
        let rows = db::query!(
            "WITH matched AS (
                SELECT * FROM (
                    SELECT 0 AS rank, id, 'INV-' || lpad(id::text, 5, '0') AS code, '' AS name, email, phone,
                        'undangan' AS role, 'invited' AS status, false AS is_self
                    FROM admin_invitations WHERE accepted_at IS NULL AND revoked_at IS NULL
                    UNION ALL
                    SELECT 1, id, 'ADM-' || lpad(id::text, 5, '0'), name, email, phone, role, status, id = {viewer}
                    FROM users WHERE role IN ('admin', 'SuperAdmin')
                ) x
                WHERE ({q}::text = '' OR name ILIKE {pattern} OR email ILIKE {pattern})
                    AND ({status}::text = '' OR status = {status})
            )
            SELECT json_build_object('total', (SELECT count(*) FROM matched),
                'items', COALESCE((SELECT json_agg(t) FROM (
                    SELECT * FROM matched ORDER BY rank, id LIMIT {limit} OFFSET {offset}) t), '[]'))"
        )
        .scalar::<Value>()
        .await?;
        decode_page(rows, filter.page)
    }

    async fn lock(&self, id: u64) -> Result<Member, AppError> {
        db::query!("SELECT id FROM users WHERE id = {id} FOR UPDATE")
            .scalar::<u64>()
            .await?
            .ok_or(AppError::NotFound)?;
        let model = User::find(id).await?.ok_or(AppError::NotFound)?;
        Member::try_from(&model).map_err(AppError::system)
    }

    async fn active_superadmins(&self) -> Result<i64, AppError> {
        let ids =
            db::query!("SELECT id FROM users WHERE role = 'SuperAdmin' AND status = 'active' ORDER BY id FOR UPDATE")
                .select_as::<u64>()
                .await?;
        Ok(ids.len() as i64)
    }

    async fn set_status(&self, id: u64, status: AccountStatus) -> Result<(), AppError> {
        let status = status.as_str();
        db::query!("UPDATE users SET status = {status}, updated_at = now() WHERE id = {id}")
            .update()
            .await?;
        Ok(())
    }

    async fn demote(&self, member: &Member) -> Result<(), AppError> {
        let (id, email) = (member.id, &member.email);
        db::query!("UPDATE users SET role = 'user', updated_at = now() WHERE id = {id}")
            .update()
            .await?;
        db::query!(
            "UPDATE admin_invitations SET revoked_at = now()
             WHERE email = {email} AND accepted_at IS NULL AND revoked_at IS NULL"
        )
        .update()
        .await?;
        Ok(())
    }

    async fn has_history(&self, id: u64) -> Result<bool, AppError> {
        let found = db::query!(
            "SELECT EXISTS (SELECT 1 FROM orders WHERE user_id = {id})
                OR EXISTS (SELECT 1 FROM entitlements WHERE user_id = {id})
                OR EXISTS (SELECT 1 FROM free_trial_claims WHERE user_id = {id})
                OR EXISTS (SELECT 1 FROM attempts WHERE user_id = {id})
                OR EXISTS (SELECT 1 FROM favorites WHERE user_id = {id})
                OR EXISTS (SELECT 1 FROM question_reports WHERE user_id = {id})
                OR EXISTS (SELECT 1 FROM media WHERE uploaded_by = {id})"
        )
        .scalar::<bool>()
        .await?;
        Ok(found.unwrap_or(true))
    }

    async fn delete(&self, id: u64) -> Result<(), AppError> {
        db::query!("DELETE FROM users WHERE id = {id} AND role = 'user'")
            .delete()
            .await?;
        Ok(())
    }

    async fn end_sessions(&self, id: u64) -> Result<(), AppError> {
        db::query!("DELETE FROM sessions WHERE user_id::text = {id}::bigint::text")
            .delete()
            .await?;
        Ok(())
    }

    async fn save_profile(&self, id: u64, profile: &Profile<'_>) -> Result<(), AppError> {
        let (name, school, domicile) = (profile.name.trim(), profile.school.trim(), profile.domicile.trim());
        db::query!(
            "UPDATE users SET name = {name}, school = {school}, domicile = {domicile}, updated_at = now()
             WHERE id = {id}"
        )
        .update()
        .await?;
        Ok(())
    }

    async fn onboard(&self, id: u64, source: &str, note: &str) -> Result<(), AppError> {
        db::query!(
            "UPDATE users SET referral_source = {source}, referral_note = NULLIF({note}::text, ''), onboarded_at = now()
             WHERE id = {id} AND onboarded_at IS NULL"
        )
        .update()
        .await?;
        Ok(())
    }
}
