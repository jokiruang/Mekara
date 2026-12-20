use laravel::prelude::*;

use crate::http::handlers::r2_test;
use crate::http::handlers::welcome;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    crate::modules::accounts::http::routes(route);

    route.fallback(async || laravel::abort(404));
    route.get("/uji/r2", r2_test::upload);
}
