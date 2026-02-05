use axum::{Router, routing::get};
use crate::handlers;

pub fn create_routes() -> Router {
    Router::new()
        .route("/api/user/:username", get(handlers::get_user_profile))
        .route("/api/user/:username/stats", get(handlers::get_user_stats))
        .route("/api/user/:username/list", get(handlers::get_anime_list))
}
