use laravel::console::{Console, command};

use super::application::{AccountsError, ManageMembers, PromoteToSuperadmin, UserRepository};
use super::domain::User;
use super::infrastructure::{PgMemberRepository, PgUserRepository};
use crate::backend::audit::domain::{Action, ActivityEntry};
use crate::backend::audit::http::record;
use crate::shared::AppError;
use crate::shared::db::atomic;

#[command("accounts:make-superadmin")]
pub async fn make_superadmin(email: String, console: &mut Console) -> laravel::Result<u8> {
    let result = atomic(async {
        let user = PromoteToSuperadmin::new(&PgUserRepository)
            .execute(&email)
            .await
            .map_err(app_error)?;
        log("admin.promote", &user, "menjadi SuperAdmin").await?;
        Ok(user)
    })
    .await;
    Ok(report(result, "sekarang Superadmin", console))
}

#[command("accounts:make-user")]
pub async fn make_user(email: String, console: &mut Console) -> laravel::Result<u8> {
    let result = atomic(async {
        let user = PgUserRepository
            .find_by_email(&email.trim().to_lowercase())
            .await
            .and_then(|user| user.ok_or(AccountsError::UserNotFound))
            .map_err(app_error)?;
        ManageMembers::new(&PgMemberRepository).demote(user.id).await?;
        log("admin.demote", &user, &format!("{} menjadi user", user.role.as_str())).await?;
        Ok(user)
    })
    .await;
    Ok(report(result, "sekarang user biasa", console))
}

fn app_error(error: AccountsError) -> AppError {
    match error {
        AccountsError::Repository(detail) => AppError::System(detail),
        other => AppError::invalid(other.to_string()),
    }
}

async fn log(action: &str, user: &User, change: &str) -> Result<(), AppError> {
    let entry = ActivityEntry::new(Action::new(action).map_err(AppError::system)?)
        .on("user", user.id)
        .because("Dijalankan dari server")
        .with("email", &user.email)
        .with("perubahan", change);
    record(entry).await.map_err(AppError::system)
}

fn report(result: Result<User, AppError>, message: &str, console: &mut Console) -> u8 {
    match result {
        Ok(user) => {
            console.success(format!("{} {message}.", user.email));
            0
        }
        Err(error) => {
            console.error(error.to_string());
            1
        }
    }
}
