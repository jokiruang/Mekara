mod admin;
mod middleware;
mod pages;

use laravel::prelude::*;

pub use middleware::block_while_closed;

pub fn public_routes(route: &mut Router) {
    route.get("/support", pages::support);
    route.get("/info/{topic}", pages::info);
    route.get("/coming-soon", pages::coming_soon);
}

pub fn superadmin_routes(route: &mut Router) {
    route.get("/settings", admin::settings);
    route.post("/api/maintenance", admin::update_maintenance);
    route.post("/api/coming-soon", admin::update_coming_soon);
}
