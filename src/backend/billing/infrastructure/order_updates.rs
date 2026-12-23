use std::sync::LazyLock;

use laravel::db;
use tokio::sync::broadcast::{Receiver, Sender, channel};

use crate::shared::AppError;

static UPDATES: LazyLock<Sender<u64>> = LazyLock::new(|| channel(256).0);

/// Nomor order yang baru berubah, untuk halaman bayar yang sedang terbuka di proses ini.
pub fn subscribe() -> Receiver<u64> {
    UPDATES.subscribe()
}

/// Dikirim setelah transaksi tersimpan, supaya pendengarnya tidak membaca data lama.
pub(super) async fn announce(order_id: u64) -> Result<(), AppError> {
    db::after_commit(async move || {
        // Gagal hanya berarti tidak ada halaman bayar yang terbuka.
        let _ = UPDATES.send(order_id);
        Ok(())
    })
    .await?;
    Ok(())
}
