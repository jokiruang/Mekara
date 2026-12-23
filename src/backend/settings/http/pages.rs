use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

pub async fn support() -> Page {
    inertia::render("Support/Index", props! {})
}

pub async fn coming_soon() -> Page {
    inertia::render("ComingSoon", props! {})
}

pub async fn info(Params(topic): Params<String>) -> laravel::Result<Page> {
    laravel::abort_unless(matches!(topic.as_str(), "tentang" | "syarat" | "privasi"), 404)?;
    Ok(inertia::render("Info/Show", props! { topic }))
}
