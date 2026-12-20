use laravel::auth::Authenticated;

use crate::modules::accounts::infrastructure::models::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<String> {
    Ok(format!("Halo {} (role: {})", user.name, user.role))
}

pub async fn admin(Authenticated(user): Authenticated<User>) -> laravel::Result<String> {
    Ok(format!("Panel Admin. Masuk sebagai {} ({})", user.name, user.role))
}

pub async fn superadmin(Authenticated(user): Authenticated<User>) -> laravel::Result<String> {
    Ok(format!("Area Superadmin. Masuk sebagai {}", user.name))
}
