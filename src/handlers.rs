use axum::{extract::Path, Json};
use crate::anilist::AniListClient;
use crate::models::{UserProfile, AnimeStats, Anime, WatchStatus};
use crate::error::AppError;

pub async fn get_user_profile(
    Path(username): Path<String>,
) -> Result<Json<UserProfile>, AppError> {
    // Step 1: Create the API client
    let client = AniListClient::new();

    // Step 2: Fetch data from AniList
    let response = client.fetch_user_anime_list(&username).await?;

    // Step 3: Convert AniList response into our Anime structs
    //
    // The response structure is deeply nested:
    //   response.data.media_list_collection.lists[] -> each list has a status
    //   each list has entries[] -> each entry has media info
    //
    // flat_map flattens this: instead of Vec<Vec<Anime>>, we get Vec<Anime>
    let anime_list: Vec<Anime> = response.data
        .media_list_collection
        .lists
        .into_iter()                    // iterate over each list (Watching, Completed, etc.)
        .flat_map(|list| {
            let status = list.status;   // "WATCHING", "COMPLETED", etc.

            list.entries
                .into_iter()            // iterate over each anime in this list
                .map(move |entry| {
                    // Convert each entry into our Anime struct
                    Anime {
                        id: entry.media.id,
                        // Use English title, fall back to Romaji, fall back to empty
                        title: entry.media.title.english
                            .or(entry.media.title.romaji)
                            .unwrap_or_default(),
                        cover_image: entry.media.cover_image.large.unwrap_or_default(),
                        // Parse "WATCHING" string into WatchStatus::Watching
                        status: status.parse().unwrap_or(WatchStatus::Watching),
                        score: entry.score,
                        progress: entry.progress,
                        total_episodes: entry.media.episodes,
                    }
                })
        })
        .collect();                     // collect all into Vec<Anime>

    // Step 4: Build the UserProfile
    let profile = UserProfile {
        username,
        avatar: None,
        anime_list,
    };

    // Step 5: Return as JSON
    Ok(Json(profile))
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
