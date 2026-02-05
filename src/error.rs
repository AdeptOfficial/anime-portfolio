use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    // TODO: Add error variants:
    //   - AniListError(String) for API errors
    //   - UserNotFound(String) for missing users
    //   - NetworkError for reqwest errors

    #[error("Not implemented")]
    NotImplemented,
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
