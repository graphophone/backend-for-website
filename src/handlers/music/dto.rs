use serde::{Deserialize, Serialize};

use crate::handlers::{self, user::dto::BasicProfileRes};

#[derive(Deserialize)]
pub struct GetUserMusicQuery {
    #[serde(rename(deserialize = "pageNumber"))]
    pub page_number: i32,
}

#[derive(Deserialize)]
pub struct UploadMusicReq {
    pub title: String,
    pub description: Option<String>,
    #[serde(rename(deserialize = "categoriesIds"))]
    pub categories_ids: Vec<i64>,
}

pub type UpdateMusicReq = UploadMusicReq;

#[derive(Deserialize)]
pub struct UplodaReq {
    #[serde(rename(deserialize = "mimeType"))]
    pub mime_type: String,
}

#[derive(Serialize)]
pub struct UploadAssetRes {
    #[serde(rename(serialize = "uploadUrl"))]
    pub upload_url: String,
    #[serde(rename(serialize = "assetId"))]
    pub asset_id: String,
}

#[derive(Deserialize)]
pub struct NotifyUploadAssetReq {
    #[serde(rename(deserialize = "assetId"))]
    pub asset_id: String,
}

#[derive(Serialize)]
pub struct CategoryRes {
    pub id: i64,
    pub name: String,
}

#[derive(Serialize)]
pub struct FullMusicRes {
    pub id: i64,
    pub title: String,
    pub description: Option<String>,
    #[serde(rename(serialize = "thumbnailUrl"))]
    pub thumbnail_url: Option<String>,
    #[serde(rename(serialize = "durationSeconds"))]
    pub duration_seconds: Option<i64>,
    #[serde(rename(serialize = "playCount"))]
    pub play_count: i64,
    #[serde(rename(serialize = "likeCount"))]
    pub like_count: i64,
    pub uploader: Option<BasicProfileRes>,
    pub categories: Vec<CategoryRes>,
    #[serde(rename(serialize = "uploadStatus"))]
    pub upload_status: String,
    #[serde(rename(serialize = "createdAt"))]
    pub created_at: i64,
    #[serde(rename(serialize = "isLiked"))]
    pub is_liked: bool,
}

#[derive(Serialize)]
pub struct UserMusicPage {
    #[serde(rename(serialize = "musicEntries"))]
    pub music_entries: Vec<MusicEntry>,
    #[serde(rename(serialize = "totalPages"))]
    pub total_pages: i64,
}

#[derive(Serialize)]
pub struct MusicEntry {
    pub id: i64,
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

#[derive(Serialize)]
pub struct ShortMusicRes {
    pub id: i64,
    pub title: String,
}
