use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::handlers::{self, user::dto::BasicProfileRes};

#[derive(Deserialize, Validate)]
pub struct CreatePlaylistReq {
    #[validate(length(min = 1, max = 24))]
    pub name: String,
}

#[derive(Deserialize, Validate)]
pub struct EditPlaylistReq {
    #[validate(length(min = 1, max = 24))]
    #[serde(rename(deserialize = "newName"))]
    pub new_name: String,
}

#[derive(Deserialize)]
pub struct TogglePlaylistMusicReq {
    #[serde(rename(deserialize = "musicId"))]
    pub music_id: i64,
}

#[derive(Deserialize)]
pub struct PaginationCursor {
    #[serde(rename(deserialize = "lastId"))]
    pub last_id: Option<i64>,
}

#[derive(Serialize)]
pub struct PlaylistEntry {
    pub id: i64,
    pub name: String,
    pub uploader: Option<BasicProfileRes>,
    #[serde(rename(serialize = "thumbnailId"))]
    pub thumbnail_id: Option<String>,
}

#[derive(Serialize)]
pub struct PlaylistMusicEntry {
    #[serde(rename(serialize = "playlistMusicId"))]
    pub playlist_music_id: i64,
    #[serde(rename(serialize = "musicId"))]
    pub music_id: i64,
    pub title: String,
    #[serde(rename(serialize = "thumbnailUrl"))]
    pub thumbnail_url: Option<String>,
    #[serde(rename(serialize = "durationSeconds"))]
    pub duration_seconds: Option<i64>,
    #[serde(rename(serialize = "playCount"))]
    pub play_count: i64,
    #[serde(rename(serialize = "likeCount"))]
    pub like_count: i64,
    #[serde(rename(serialize = "uploadStatus"))]
    pub upload_status: String,
    #[serde(rename(serialize = "isLiked"))]
    pub is_liked: bool,
    pub uploader: Option<handlers::user::dto::BasicProfileRes>,
}
