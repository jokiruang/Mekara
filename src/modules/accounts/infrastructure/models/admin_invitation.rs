use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "admin_invitations")]
pub struct AdminInvitation {
    pub id: u64,
    pub email: String,
    pub phone: Option<String>,
    pub invited_by: Option<u64>,
    pub accepted_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
