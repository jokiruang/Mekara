use laravel::db;
use laravel::model::{create, update};

use super::error::repo_err;
use super::models::{AdminInvitation, User};
use crate::backend::accounts::application::{AccountsError, Invitation, InvitationRepository};
use crate::backend::accounts::domain::Role;

pub struct PgInvitationRepository;

impl InvitationRepository for PgInvitationRepository {
    async fn find_by_email(&self, email: &str) -> Result<Option<Invitation>, AccountsError> {
        let model = AdminInvitation::query()
            .filter(
                AdminInvitation::email.eq(email)
                    & AdminInvitation::revoked_at.is_null()
                    & AdminInvitation::accepted_at.is_null(),
            )
            .first()
            .await
            .map_err(repo_err)?;

        Ok(model.map(|m| Invitation {
            id: m.id,
            email: m.email,
        }))
    }

    async fn accept(&self, invitation_id: u64, user_id: u64) -> Result<(), AccountsError> {
        db::transaction(async |_tx| {
            // Hanya role `user` yang dinaikkan, supaya Superadmin tidak pernah turun jadi Admin.
            User::query()
                .filter(User::id.eq(user_id) & User::role.eq(Role::User.as_str()))
                .update()
                .role(Role::Admin.as_str())
                .await?;

            AdminInvitation::query()
                .filter(AdminInvitation::id.eq(invitation_id))
                .update()
                .accepted_at(laravel::now())
                .await?;

            Ok(())
        })
        .await
        .map_err(repo_err)
    }

    async fn create(&self, email: &str, phone: Option<&str>, invited_by: u64) -> Result<Invitation, AccountsError> {
        let row = create!(AdminInvitation {
            email,
            phone: phone.map(str::to_string),
            invited_by,
        })
        .await
        .map_err(repo_err)?;
        Ok(Invitation {
            id: row.id,
            email: row.email,
        })
    }

    async fn revoke(&self, id: u64) -> Result<bool, AccountsError> {
        let Some(mut row) = AdminInvitation::find(id).await.map_err(repo_err)? else {
            return Ok(false);
        };
        if row.accepted_at.is_some() || row.revoked_at.is_some() {
            return Ok(false);
        }
        update!(row {
            revoked_at: Some(laravel::now())
        })
        .await
        .map_err(repo_err)?;
        Ok(true)
    }
}
