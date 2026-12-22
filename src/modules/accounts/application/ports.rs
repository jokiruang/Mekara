use std::future::Future;

use super::AccountsError;
use crate::modules::accounts::domain::{Role, User};

pub struct GoogleProfile {
    pub google_id: String,

    pub verified_email: Option<String>,
    pub name: Option<String>,
}

pub struct NewUser {
    pub name: String,
    pub email: String,
    pub google_id: String,
    pub role: Role,
}

pub struct Invitation {
    pub id: u64,
    pub email: String,
}

pub trait UserRepository: Send + Sync {
    fn find_by_google_id(&self, google_id: &str) -> impl Future<Output = Result<Option<User>, AccountsError>> + Send;

    fn find_by_email(&self, email: &str) -> impl Future<Output = Result<Option<User>, AccountsError>> + Send;

    fn create(&self, new_user: NewUser) -> impl Future<Output = Result<User, AccountsError>> + Send;

    fn link_google(&self, user_id: u64, google_id: &str) -> impl Future<Output = Result<(), AccountsError>> + Send;

    fn touch_last_login(&self, user_id: u64) -> impl Future<Output = Result<(), AccountsError>> + Send;

    fn set_role(&self, user_id: u64, role: Role) -> impl Future<Output = Result<(), AccountsError>> + Send;
}

pub trait InvitationRepository: Send + Sync {
    fn find_by_email(&self, email: &str) -> impl Future<Output = Result<Option<Invitation>, AccountsError>> + Send;

    fn accept(&self, invitation_id: u64, user_id: u64) -> impl Future<Output = Result<(), AccountsError>> + Send;

    fn create(&self, email: &str, invited_by: u64) -> impl Future<Output = Result<Invitation, AccountsError>> + Send;
    fn list_active(&self) -> impl Future<Output = Result<Vec<Invitation>, AccountsError>> + Send;
    fn revoke(&self, id: u64) -> impl Future<Output = Result<bool, AccountsError>> + Send;
}
