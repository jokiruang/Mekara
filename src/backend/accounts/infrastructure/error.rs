use crate::backend::accounts::application::AccountsError;

pub(super) fn repo_err(error: laravel::Error) -> AccountsError {
    AccountsError::Repository(error.to_string())
}
