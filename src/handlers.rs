use axum::{extract::Path, Json};
use crate::models::{UserProfile, AnimeStats, Anime};
use crate::error::AppError;

pub async fn get_user_profile(
    Path(username): Path<String>,
) -> Result<Json<UserProfile>, AppError> {
    // TODO: Use anilist::client to fetch the user's anime list
    // TODO: Transform the response into a UserProfile
    // TODO: Return the profile as JSON

    todo!("Implement get_user_profile")
}

pub async fn get_user_stats(
    Path(username): Path<String>,
) -> Result<Json<AnimeStats>, AppError> {
    // TODO: Fetch user's anime list
    // TODO: Calculate statistics (total anime, mean score, etc.)
    // TODO: Return stats as JSON

    todo!("Implement get_user_stats")
}

pub async fn get_anime_list(
    Path(username): Path<String>,
    // TODO: Add Query<> extractor for optional status filter
) -> Result<Json<Vec<Anime>>, AppError> {
    // TODO: Fetch user's anime list
    // TODO: Optionally filter by status
    // TODO: Return the list as JSON

    todo!("Implement get_anime_list")
}
