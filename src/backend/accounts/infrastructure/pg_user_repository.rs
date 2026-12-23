use laravel::auth::social::Provider;
use laravel::model::{create, update};

use super::error::repo_err;
use super::models::User;
use crate::backend::accounts::application::{AccountsError, NewUser, UserRepository};
use crate::backend::accounts::domain::{self, Role};

pub struct PgUserRepository;

fn to_domain(model: Option<User>) -> Result<Option<domain::User>, AccountsError> {
    Ok(model.as_ref().map(domain::User::try_from).transpose()?)
}

impl UserRepository for PgUserRepository {
    async fn find_by_google_id(&self, google_id: &str) -> Result<Option<domain::User>, AccountsError> {
        let model = User::first_where(User::provider.eq(&Provider::GOOGLE) & User::provider_id.eq(google_id))
            .await
            .map_err(repo_err)?;
        to_domain(model)
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<domain::User>, AccountsError> {
        let model = User::first_where(User::email.eq(email)).await.map_err(repo_err)?;
        to_domain(model)
    }

    async fn create(&self, new_user: NewUser) -> Result<domain::User, AccountsError> {
        let model = create!(User {
            name: &new_user.name,
            email: &new_user.email,
            email_verified_at: laravel::now(),
            provider: &Provider::GOOGLE,
            provider_id: &new_user.google_id,
            role: new_user.role.as_str(),
        })
        .await
        .map_err(repo_err)?;
        Ok(domain::User::try_from(&model)?)
    }

    async fn link_google(&self, user_id: u64, google_id: &str) -> Result<(), AccountsError> {
        let Some(mut model) = User::find(user_id).await.map_err(repo_err)? else {
            return Ok(());
        };
        update!(model {
            provider: &Provider::GOOGLE,
            provider_id: google_id
        })
        .await
        .map_err(repo_err)?;
        Ok(())
    }

    async fn touch_last_login(&self, user_id: u64) -> Result<(), AccountsError> {
        User::query()
            .filter(User::id.eq(user_id))
            .update()
            .last_login_at(laravel::now())
            .await
            .map_err(repo_err)?;
        Ok(())
    }

    async fn set_role(&self, user_id: u64, role: Role) -> Result<(), AccountsError> {
        let mut user = User::find(user_id)
            .await
            .map_err(repo_err)?
            .ok_or(AccountsError::UserNotFound)?;
        update!(user { role: role.as_str() }).await.map_err(repo_err)?;
        Ok(())
    }
}
