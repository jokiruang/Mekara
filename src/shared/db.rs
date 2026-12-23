use std::future::Future;

use laravel::db;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::{AppError, PER_PAGE, Page};

impl From<laravel::Error> for AppError {
    fn from(error: laravel::Error) -> Self {
        Self::System(format!("{error:?}"))
    }
}

/// Jalankan `work` dalam satu transaksi. Semua query di dalamnya ikut, termasuk milik modul lain.
pub async fn atomic<T, E: From<laravel::Error>>(work: impl Future<Output = Result<T, E>>) -> Result<T, E> {
    let mut transaction = db::begin().await?;
    match transaction.scope(async |_tx| Ok(work.await)).await? {
        Ok(value) => {
            transaction.commit().await?;
            Ok(value)
        }
        Err(error) => {
            transaction.rollback().await?;
            Err(error)
        }
    }
}

/// Baca kolom JSON hasil query menjadi struct milik lapisan application.
pub fn decode<T: DeserializeOwned>(value: Option<Value>) -> Result<T, AppError> {
    serde_json::from_value(value.unwrap_or(Value::Null)).map_err(AppError::system)
}

/// Query daftar mengembalikan `{ items, total }`; nomor halaman ditambahkan di sini.
pub fn decode_page<T: DeserializeOwned>(value: Option<Value>, page: u32) -> Result<Page<T>, AppError> {
    #[derive(serde::Deserialize)]
    struct Raw<T> {
        items: Vec<T>,
        total: i64,
    }
    let raw: Raw<T> = decode(value)?;
    Ok(Page {
        items: raw.items,
        page: i64::from(page.max(1)),
        per_page: PER_PAGE,
        total: raw.total,
    })
}

/// Pola ILIKE dengan karakter khusus dari pengguna dinetralkan.
pub fn like(term: &str) -> String {
    let escaped = term
        .trim()
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

/// Kode urut seperti `STO-27-001`. Baris penghitung terkunci sampai transaksi selesai.
pub async fn next_code(prefix: &str) -> Result<String, AppError> {
    let number = db::query!(
        "INSERT INTO code_counters (prefix, last_number) VALUES ({prefix}, 1)
         ON CONFLICT (prefix) DO UPDATE SET last_number = code_counters.last_number + 1
         RETURNING last_number"
    )
    .scalar::<i32>()
    .await?
    .ok_or_else(|| AppError::system("penghitung kode kosong"))?;
    Ok(format!("{prefix}-{number:03}"))
}

#[cfg(test)]
mod tests {
    use super::like;

    #[test]
    fn karakter_khusus_ilike_dinetralkan() {
        assert_eq!(like(" 50%_a "), "%50\\%\\_a%");
    }
}
