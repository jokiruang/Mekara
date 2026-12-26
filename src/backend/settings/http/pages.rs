use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::backend::settings::application::CheckSiteMode;
use crate::backend::settings::infrastructure::PgSettingsRepository;
use crate::shared::AppError;
use crate::shared::http::or_abort;

/// Bantuan sekarang popup. Alamat lama diarahkan ke popup yang sama.
pub async fn support() -> Redirect {
    Redirect::to("/?popup=bantuan")
}

pub async fn coming_soon() -> Page {
    inertia::render("ComingSoon", props! {})
}

pub async fn info(Params(topic): Params<String>) -> laravel::Result<Page> {
    let (title, description) = match topic.as_str() {
        "tentang" => (
            "Tentang Mekara",
            "Mekara SNBT adalah tempat latihan dan simulasi UTBK-SNBT untuk siswa yang ingin masuk perguruan tinggi negeri.",
        ),
        "syarat" => (
            "Syarat & Ketentuan",
            "Aturan akun, pembelian, refund, dan pemakaian soal di Mekara SNBT.",
        ),
        "privasi" => (
            "Kebijakan Privasi",
            "Data yang disimpan Mekara SNBT, kegunaannya, dan cara meminta penghapusannya.",
        ),
        _ => laravel::abort!(404),
    };
    head::merge(Head::new().title(title).description(description));
    // Selama situs siswa ditutup, halaman ini tampil tanpa menu.
    let closed = CheckSiteMode::new(&PgSettingsRepository)
        .closure_for("/")
        .await
        .map_err(AppError::system);
    let closed = or_abort(closed)?.is_some();
    Ok(inertia::render("Info/Show", props! { topic, closed }))
}
