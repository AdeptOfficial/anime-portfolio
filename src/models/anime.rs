use serde::{Deserialize, Serialize};
use std::str::FromStr;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WatchStatus {
    #[serde(rename = "WATCHING")]
    Watching,
    #[serde(rename = "COMPLETED")]
    Completed,
    #[serde(rename = "PLANNING")]
    Planning,
    #[serde(rename = "DROPPED")]
    Dropped,
    #[serde(rename = "PAUSED")]
    Paused,
}

// Allows converting a string like "WATCHING" into WatchStatus::Watching
impl FromStr for WatchStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "WATCHING" => Ok(WatchStatus::Watching),
            "COMPLETED" => Ok(WatchStatus::Completed),
            "PLANNING" => Ok(WatchStatus::Planning),
            "DROPPED" => Ok(WatchStatus::Dropped),
            "PAUSED" => Ok(WatchStatus::Paused),
            _ => Err(format!("Unknown status: {}", s)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Anime {
    pub id: u32,
    pub title: String,
    pub cover_image: String,
    pub status: WatchStatus,
    pub score: Option<f32>,
    pub progress: u32,
    pub total_episodes: Option<u32>,
}
