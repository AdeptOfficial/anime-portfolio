use serde::{Deserialize, Serialize};
use super::Anime;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    // TODO: Add fields:
    //   - username: String
    //   - avatar: Option<String>
    //   - anime_list: Vec<Anime>
}
