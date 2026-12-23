mod dto;
mod handlers;

use laravel::prelude::*;

use handlers as h;

/// Dipasang di dalam grup `/admin`.
pub fn routes(route: &mut Router) {
    route.get("/contents", h::index);
    route.get("/contents/create", h::create);
    route.get("/contents/{id}/edit", h::edit);
    route.get("/contents/{id}/questions", h::questions);
    route.get("/contents/{id}/preview", h::preview);

    route.post("/api/contents", h::store);
    route.post("/api/contents/bulk/summary", h::bulk_summary);
    route.post("/api/contents/bulk", h::bulk_remove);
    route.post("/api/contents/{id}", h::update);
    route.post("/api/contents/{id}/ready", h::ready);
    route.post("/api/contents/{id}/revise", h::revise);
    route.post("/api/contents/{id}/duplicate", h::duplicate);
    route.post("/api/contents/{id}/archive", h::archive);
    route.post("/api/contents/{id}/questions", h::save_question);
    route.post("/api/contents/{id}/questions/delete", h::delete_questions);
    route.get("/api/contents/{id}/questions/{question}", h::show_question);
    route.post("/api/contents/{id}/imports", h::import);
    route.post("/api/imports/{batch}/confirm", h::confirm_import);
    route.get("/api/imports/template", h::import_template);
    route.get("/api/imports/template-csv", h::import_template_csv);
    route.post("/api/media", h::upload);
}
