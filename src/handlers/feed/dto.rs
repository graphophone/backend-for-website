use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedCursor {
    pub last_tracks_id: Option<i64>,
    pub last_playlists_id: Option<i64>,
    pub last_follows_id: Option<i64>,
}
