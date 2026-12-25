mod dto;
mod handlers;

use laravel::head::Head;
use laravel::http::middleware::LimitUploads;
use laravel::prelude::*;

use handlers as h;

/// Dipasang di dalam grup `/admin`.
pub fn routes(route: &mut Router) {
    route
        .get("/contents", h::index)
        .with_head(Head::new().title("Tryout Management"));
    route
        .get("/contents/create", h::create)
        .with_head(Head::new().title("Tambah Tryout"));
    route
        .get("/contents/{id}/edit", h::edit)
        .with_head(Head::new().title("Edit Tryout"));
    route
        .get("/contents/{id}/questions", h::questions)
        .with_head(Head::new().title("Soal Tryout"));
    route
        .get("/contents/{id}/preview", h::preview)
        .with_head(Head::new().title("Preview Tryout"));

    route.post("/api/contents", h::store);
    route.post("/api/contents/bulk/summary", h::bulk_summary);
    route.post("/api/contents/bulk", h::bulk_remove);
    route.post("/api/contents/{id}", h::update);
    route.post("/api/contents/{id}/ready", h::ready);
    route.post("/api/contents/{id}/revise", h::revise);
    route.post("/api/contents/{id}/duplicate", h::duplicate);
    route.post("/api/contents/{id}/archive", h::archive);
    route.post("/api/contents/{id}/unarchive", h::unarchive);
    route.post("/api/contents/{id}/questions", h::save_question);
    route.post("/api/contents/{id}/questions/delete", h::delete_questions);
    route.get("/api/contents/{id}/questions/{question}", h::show_question);
    route
        .post("/api/contents/{id}/imports", h::import)
        // Sedikit di atas batas file, supaya pesan "maksimal 50 MB" yang muncul, bukan 413.
        .middleware(LimitUploads::megabytes(h::MAX_IMPORT_MB + 5));
    route.post("/api/imports/{batch}/confirm", h::confirm_import);
    route.get("/api/imports/template", h::import_template);
    route.get("/api/imports/template-csv", h::import_template_csv);
    route.get("/api/imports/template-zip", h::import_template_zip);
    route.post("/api/media", h::upload);
}
