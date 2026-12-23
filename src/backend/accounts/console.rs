use laravel::console::{Console, command};

use crate::backend::accounts::application::PromoteToSuperadmin;
use crate::backend::accounts::infrastructure::PgUserRepository;

#[command("accounts:make-superadmin")]
pub async fn make_superadmin(email: String, console: &mut Console) -> laravel::Result<u8> {
    let users = PgUserRepository;

    match PromoteToSuperadmin::new(&users).execute(&email).await {
        Ok(user) => {
            console.success(format!("{} sekarang Superadmin.", user.email));
            Ok(0)
        }
        Err(e) => {
            console.error(e.to_string());
            Ok(1)
        }
    }
}
