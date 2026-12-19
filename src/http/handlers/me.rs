use laravel::auth::Authenticated;

use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<String> {
    Ok(format!("Login berhasil: {} ({})", user.name, user.email))
}
