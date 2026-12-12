use laravel::prelude::*;

use crate::http::handlers::welcome;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/users/{name}", welcome::show_with_name);
    route.get("/search", welcome::show_request_params);

    route.fallback(async || laravel::abort(404));
}
