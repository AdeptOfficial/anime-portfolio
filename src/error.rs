use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("AniList API error: {0}")]
    AniListError(String),
    #[error("User not found: {0}")]
    UserNotFound(String),
    #[error("Network error: {0}")]
    NetworkError(String),
    #[error("Parse error: {0}")]
    ParseError(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        // TODO: Match on error variants and return appropriate status codes
        //   - UserNotFound -> 404
        //   - AniListError -> 502
        //   - NetworkError -> 503

        (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()).into_response()
    }
}
