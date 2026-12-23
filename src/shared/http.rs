use laravel::prelude::*;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::AppError;

#[derive(Debug, Default, Serialize)]
pub struct ApiResult {
    pub ok: bool,
    pub id: Option<u64>,
    pub problems: Vec<String>,
    pub reauth: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl ApiResult {
    pub fn ok(id: u64) -> Self {
        Self {
            ok: true,
            id: Some(id),
            ..Self::default()
        }
    }

    pub fn data(value: impl Serialize) -> Result<Self, AppError> {
        Ok(Self {
            ok: true,
            data: Some(serde_json::to_value(value).map_err(AppError::system)?),
            ..Self::default()
        })
    }

    pub fn fail(problems: Vec<String>) -> Self {
        Self {
            problems,
            ..Self::default()
        }
    }

    pub fn reauth() -> Self {
        Self {
            reauth: true,
            problems: vec!["Aksi ini butuh konfirmasi login Google lagi.".into()],
            ..Self::default()
        }
    }
}

/// Baca body JSON apa adanya. `request.json()` mengubah teks kosong menjadi null, padahal di sini teks kosong sah.
pub fn body<T: DeserializeOwned>(request: &Request) -> laravel::Result<T> {
    let content = request.content().or_abort(400)?;
    serde_json::from_slice(content).or_else(|_| laravel::abort!(422, "Isi permintaan tidak sesuai."))
}

/// Error yang bisa diperbaiki pengguna jadi pesan; sisanya jadi status HTTP tanpa rincian.
pub fn respond(outcome: Result<ApiResult, AppError>) -> laravel::Result<Json<ApiResult>> {
    match outcome {
        Ok(result) => Ok(Json(result)),
        Err(AppError::Invalid(problems)) => Ok(Json(ApiResult::fail(problems))),
        Err(error) => abort_with(error),
    }
}

pub fn or_abort<T>(outcome: Result<T, AppError>) -> laravel::Result<T> {
    outcome.or_else(abort_with)
}

fn abort_with<T>(error: AppError) -> laravel::Result<T> {
    match error {
        AppError::NotFound => laravel::abort!(404),
        AppError::Forbidden => laravel::abort!(403),
        AppError::Invalid(problems) => laravel::abort!(422, problems.join("; ")),
        AppError::System(message) => {
            tracing::error!(%message, "permintaan gagal");
            laravel::abort!(500)
        }
    }
}
