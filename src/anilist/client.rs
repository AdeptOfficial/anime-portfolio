use reqwest::Client;
use super::types::AniListResponse;
use crate::error::AppError;

const ANILIST_URL: &str = "https://graphql.anilist.co";

pub struct AniListClient {
    client: Client,
}

impl AniListClient {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    pub async fn fetch_user_anime_list(&self, username: &str) -> Result<AniListResponse, AppError> {
        // TODO: Build the GraphQL query (see GRAPHQL_QUERY below)
        // TODO: Send POST request to ANILIST_URL
        // TODO: Parse response as AniListResponse
        // TODO: Handle errors appropriately

        // Create the request body
        let body = serde_json::json!({
            "query": GRAPHQL_QUERY,
            "variables": {
                "username": username,
            }
        });

        // Send the POST request
        let resp = self.client.post(ANILIST_URL)
            .json(&body)
            .send()
            .await
            .map_err(|e| AppError::NetworkError(e.to_string()))?;

        // parse the response
        let ani_list_response: AniListResponse = resp.json()
            .await
            .map_err(|e| AppError::ParseError(e.to_string()))?;

        Ok(ani_list_response)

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
