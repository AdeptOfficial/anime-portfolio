use serde::Deserialize;

// These structs match the AniList GraphQL response structure
// Reference: https://anilist.gitbook.io/anilist-apiv2-docs

#[derive(Debug, Deserialize)]
pub struct AniListResponse {
    // TODO: Add field:
    //   - data: AniListData
}

#[derive(Debug, Deserialize)]
pub struct AniListData {
    // TODO: Add field (note: use #[serde(rename = "MediaListCollection")])
    //   - media_list_collection: MediaListCollection
}

#[derive(Debug, Deserialize)]
pub struct MediaListCollection {
    // TODO: Add field:
    //   - lists: Vec<MediaList>
}

#[derive(Debug, Deserialize)]
pub struct MediaList {
    // TODO: Add fields:
    //   - status: String
    //   - entries: Vec<MediaEntry>
}

#[derive(Debug, Deserialize)]
pub struct MediaEntry {
    // TODO: Add fields:
    //   - score: Option<f32>
    //   - progress: u32
    //   - media: Media
}

#[derive(Debug, Deserialize)]
pub struct Media {
    // TODO: Add fields:
    //   - id: u32
    //   - title: MediaTitle
    //   - cover_image: CoverImage (use #[serde(rename = "coverImage")])
    //   - episodes: Option<u32>
}

#[derive(Debug, Deserialize)]
pub struct MediaTitle {
    // TODO: Add fields:
    //   - romaji: Option<String>
    //   - english: Option<String>
}

#[derive(Debug, Deserialize)]
pub struct CoverImage {
    // TODO: Add field:
    //   - large: Option<String>
}
