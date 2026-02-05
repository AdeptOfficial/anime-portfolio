use axum::{Router, routing::get};
use crate::handlers;

pub fn create_routes() -> Router {
    // TODO: Create a router with the following routes:
    //   GET /api/user/:username        -> handlers::get_user_profile
    //   GET /api/user/:username/stats  -> handlers::get_user_stats
    //   GET /api/user/:username/list   -> handlers::get_anime_list

    Router::new()
}
