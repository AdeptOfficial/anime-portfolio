use serde::Deserialize;

// These structs match the AniList GraphQL response structure
// Reference: https://anilist.gitbook.io/anilist-apiv2-docs

#[derive(Debug, Deserialize)]
pub struct AniListResponse {
    pub data: AniListData,
}

#[derive(Debug, Deserialize)]
pub struct AniListData {
    #[serde(rename = "MediaListCollection")]
    pub media_list_collection: MediaListCollection,
}

#[derive(Debug, Deserialize)]
pub struct MediaListCollection {
    pub lists: Vec<MediaList>,
}

#[derive(Debug, Deserialize)]
pub struct MediaList {
    pub status: String,
    pub entries: Vec<MediaEntry>,
}

#[derive(Debug, Deserialize)]
pub struct MediaEntry {
    pub score: Option<f32>,
    pub progress: u32,
    pub media: Media,
}

#[derive(Debug, Deserialize)]
pub struct Media {
    pub id: u32,
    pub title: MediaTitle,
    #[serde(rename = "coverImage")]
    pub cover_image: CoverImage,
    pub episodes: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct MediaTitle {
    pub romaji: Option<String>,
    pub english: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CoverImage {
    pub large: Option<String>,
}
