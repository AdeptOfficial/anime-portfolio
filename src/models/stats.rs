use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use super::WatchStatus;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimeStats {
    // TODO: Add fields:
    //   - total_anime: u32
    //   - total_episodes: u32
    //   - mean_score: f32
    //   - count_by_status: HashMap<WatchStatus, u32>
}

impl AnimeStats {
    pub fn calculate(/* TODO: take &[Anime] */) -> Self {
        // TODO: Implement calculation logic
        //   - Count total anime
        //   - Sum all episodes watched
        //   - Calculate mean score (ignore None scores)
        //   - Count anime per status

        todo!("Implement stats calculation")
    }
}
