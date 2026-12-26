use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::{db, storage};

use crate::backend::content::application::MediaLibrary;
use crate::shared::AppError;

pub(super) const MAX_IMAGE_BYTES: u64 = 2 * 1024 * 1024;

/// Berkas di disk privat. Dibuka lewat URL sementara.
pub struct MediaStore;

pub struct StoredMedia {
    pub path: String,
    pub mime: &'static str,
    pub size: i64,
}

/// Jenis gambar dibaca dari isi berkas, bukan dari nama atau header kiriman browser.
pub(super) fn sniff(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    match bytes {
        [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n', ..] => Some(("image/png", "png")),
        [0xff, 0xd8, 0xff, ..] => Some(("image/jpeg", "jpg")),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some(("image/webp", "webp")),
        _ => None,
    }
}

impl MediaStore {
    pub async fn put_image(&self, directory: &str, file: &UploadedFile) -> Result<StoredMedia, AppError> {
        if file.size() > MAX_IMAGE_BYTES {
            return Err(AppError::invalid("Ukuran gambar maksimal 2 MB."));
        }
        self.put(directory, file.bytes().await.map_err(AppError::system)?.to_vec())
            .await
    }

    async fn put(&self, directory: &str, bytes: Vec<u8>) -> Result<StoredMedia, AppError> {
        let Some((mime, extension)) = sniff(&bytes) else {
            return Err(AppError::invalid("Berkas harus gambar PNG, JPG, atau WebP."));
        };
        let size = bytes.len() as i64;
        let path = format!("{directory}/{}.{extension}", laravel::str::uuid());
        storage::put(&path, bytes).await?;
        Ok(StoredMedia { path, mime, size })
    }

    pub async fn register(&self, media: &StoredMedia, by: u64) -> Result<(), AppError> {
        let (path, mime, size) = (&media.path, media.mime, media.size);
        db::query!("INSERT INTO media (path, mime, size, uploaded_by) VALUES ({path}, {mime}, {size}, {by})")
            .insert()
            .await?;
        Ok(())
    }
}

impl MediaLibrary for MediaStore {
    async fn exists(&self, path: &str) -> Result<bool, AppError> {
        Ok(db::query!("SELECT EXISTS (SELECT 1 FROM media WHERE path = {path})")
            .scalar::<bool>()
            .await?
            .unwrap_or(false))
    }

    async fn store(&self, bytes: Vec<u8>, by: u64) -> Result<String, AppError> {
        let media = self.put("media", bytes).await?;
        self.register(&media, by).await?;
        Ok(media.path)
    }
}

pub async fn signed_url(path: Option<&str>, minutes: i64) -> Option<String> {
    let path = path?;
    storage::temporary_url(path, minutes.minutes())
        .await
        .inspect_err(|error| tracing::warn!(%error, "URL berkas tidak bisa dibuat"))
        .ok()
        .map(|url| url.to_string())
}

pub async fn image_bytes(path: Option<&str>) -> Option<Vec<u8>> {
    storage::get(path?)
        .await
        .inspect_err(|error| tracing::warn!(%error, "gambar soal tidak bisa dibaca"))
        .ok()
        .map(|bytes| bytes.to_vec())
}

#[cfg(test)]
mod tests {
    use super::sniff;

    #[test]
    fn jenis_gambar_dari_isi_berkas() {
        assert_eq!(sniff(b"\x89PNG\r\n\x1a\nxx").unwrap().1, "png");
        assert_eq!(sniff(&[0xff, 0xd8, 0xff, 0xe0]).unwrap().1, "jpg");
        assert!(sniff(b"<svg onload=alert(1)>").is_none());
    }
}
