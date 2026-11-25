use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::handlers::user::dto::BasicProfileRes;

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
