use laravel::prelude::*;
use laravel::storage;

pub async fn upload() -> laravel::Result<String> {
    let path = "uji-coba/halo.txt";
    let disk = storage::disk("s3")?;

    disk.put(path, "Halo dari Mekara!\n").await?;

    let url = disk.temporary_url(path, 5.minutes()).await?;

    Ok(format!("Upload berhasil: {path}\n\nLink sementara (5 menit):\n{url}"))
}
