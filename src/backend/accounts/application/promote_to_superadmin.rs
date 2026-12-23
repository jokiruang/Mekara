use super::{error::AccountsError, ports::UserRepository};
use crate::backend::accounts::domain::{Role, User};

pub struct PromoteToSuperadmin<'a, U> {
    users: &'a U,
}

impl<'a, U: UserRepository> PromoteToSuperadmin<'a, U> {
    pub fn new(users: &'a U) -> Self {
        Self { users }
    }

    pub async fn execute(&self, email: &str) -> Result<User, AccountsError> {
        let email = email.trim().to_lowercase();
        let mut user = self
            .users
            .find_by_email(&email)
            .await?
            .ok_or(AccountsError::UserNotFound)?;

        if !user.can_login() {
            return Err(AccountsError::AccountNotActive);
        }
        if user.role == Role::SuperAdmin {
            return Err(AccountsError::AlreadySuperadmin);
        }

        self.users.set_role(user.id, Role::SuperAdmin).await?;
        user.role = Role::SuperAdmin;
        Ok(user)
    }
}
