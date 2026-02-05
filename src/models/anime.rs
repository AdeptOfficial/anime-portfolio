use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WatchStatus {
    // TODO: Add variants:
    //   - Watching
    //   - Completed
    //   - Planned
    //   - Dropped
    //   - Paused
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Anime {
    // TODO: Add fields:
    //   - id: u32
    //   - title: String
    //   - cover_image: String
    //   - status: WatchStatus
    //   - score: Option<f32>
    //   - progress: u32
    //   - total_episodes: Option<u32>
}
