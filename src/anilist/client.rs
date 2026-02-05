use reqwest::Client;
use super::types::AniListResponse;
use crate::error::AppError;

const ANILIST_URL: &str = "https://graphql.anilist.co";

pub struct AniListClient {
    // TODO: Add field:
    //   - client: Client (reqwest)
}

impl AniListClient {
    pub fn new() -> Self {
        // TODO: Create a new reqwest Client

        todo!("Implement new()")
    }

    pub async fn fetch_user_anime_list(&self, username: &str) -> Result<AniListResponse, AppError> {
        // TODO: Build the GraphQL query (see GRAPHQL_QUERY below)
        // TODO: Send POST request to ANILIST_URL
        // TODO: Parse response as AniListResponse
        // TODO: Handle errors appropriately

        todo!("Implement fetch_user_anime_list")
    }
}

// GraphQL query to fetch a user's anime list
const GRAPHQL_QUERY: &str = r#"
query ($username: String) {
    MediaListCollection(userName: $username, type: ANIME) {
        lists {
            status
            entries {
                score(format: POINT_10_DECIMAL)
                progress
                media {
                    id
                    title {
                        romaji
                        english
                    }
                    coverImage {
                        large
                    }
                    episodes
                }
            }
        }
    }
}
"#;
