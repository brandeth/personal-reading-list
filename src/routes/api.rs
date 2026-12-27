use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::catalog;

pub fn routes(route: &mut Router) {
    route.get("/catalog", catalog::index);
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
}
