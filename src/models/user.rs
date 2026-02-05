use serde::{Deserialize, Serialize};
use super::Anime;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    pub username: String,
    pub avatar: Option<String>,
    pub anime_list: Vec<Anime>,
}
