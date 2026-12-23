use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    crate::modules::accounts::http::routes(route);

    route.fallback(async || laravel::abort(404));
}
