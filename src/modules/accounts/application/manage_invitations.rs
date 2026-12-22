use super::error::AccountsError;
use super::ports::{Invitation, InvitationRepository, UserRepository};

pub struct ManageInvitations<'a, U, I> {
    users: &'a U,
    invitations: &'a I,
}

impl<'a, U: UserRepository, I: InvitationRepository> ManageInvitations<'a, U, I> {
    pub fn new(users: &'a U, invitations: &'a I) -> Self {
        Self { users, invitations }
    }

    pub async fn invite(&self, email: &str, by: u64) -> Result<Invitation, AccountsError> {
        let email = email.trim().to_lowercase();
        let valid = email
            .split_once('@')
            .is_some_and(|(local, domain)| !local.is_empty() && domain.contains('.'));
        if !valid {
            return Err(AccountsError::InvalidEmail);
        }
        if let Some(user) = self.users.find_by_email(&email).await? {
            return Err(if user.role.is_internal() {
                AccountsError::AlreadyInternal
            } else {
                AccountsError::AlreadyStudent
            });
        }
        if self.invitations.find_by_email(&email).await?.is_some() {
            return Err(AccountsError::AlreadyInvited);
        }
        self.invitations.create(&email, by).await
    }

    pub async fn list(&self) -> Result<Vec<Invitation>, AccountsError> {
        self.invitations.list_active().await
    }

    pub async fn revoke(&self, id: u64) -> Result<(), AccountsError> {
        if self.invitations.revoke(id).await? {
            Ok(())
        } else {
            Err(AccountsError::InvitationNotFound)
        }
    }
}
