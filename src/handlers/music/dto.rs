use serde::{Deserialize, Serialize};

use crate::{
    clients::catalog::catalog_grpc,
    handlers::{categories::dto::CategoryData, user::dto::BasicUserData},
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserMusicPageQuery {
    pub page_number: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateMusicReq {
    pub title: String,
    pub description: Option<String>,
    pub categories_ids: Vec<i64>,
}

pub type UpdateMusicReq = CreateMusicReq;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadAssetReq {
    pub mime_type: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadAssetData {
    pub upload_url: String,
    pub asset_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NotifyUploadAssetReq {
    pub asset_id: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FullMusicData {
    pub id: i64,
    pub title: String,
    pub description: Option<String>,
    pub thumbnail_url: Option<String>,
    pub duration_seconds: Option<i64>,
    pub play_count: i64,
    pub like_count: i64,
    pub uploader: Option<BasicUserData>,
    pub categories: Vec<CategoryData>,
    pub upload_status: String,
    pub created_at: i64,
    pub is_liked: bool,
}

impl FullMusicData {
    pub fn new(music: catalog_grpc::FullMusicData, uploader: Option<BasicUserData>) -> Self {
        FullMusicData {
            id: music.id,
            title: music.title,
            description: music.description,
            thumbnail_url: music.thumbnail_url,
            duration_seconds: music.duration_seconds,
            play_count: music.play_count,
            like_count: music.like_count,
            uploader,
            categories: music
                .categories
                .into_iter()
                .map(CategoryData::from)
                .collect(),
            upload_status: music.upload_status,
            created_at: music.created_at,
            is_liked: music.is_liked,
        }
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BasicMusicData {
    pub id: i64,
    pub title: String,
    pub thumbnail_url: Option<String>,
    pub duration_seconds: Option<i64>,
    pub play_count: i64,
    pub like_count: i64,
    pub upload_status: String,
    pub is_liked: bool,
    pub uploader: Option<BasicUserData>,
}

impl BasicMusicData {
    pub fn new(music: catalog_grpc::BasicMusicData, uploader: Option<BasicUserData>) -> Self {
        BasicMusicData {
            id: music.id,
            title: music.title,
            thumbnail_url: music.thumbnail_url,
            duration_seconds: music.duration_seconds,
            play_count: music.play_count,
            like_count: music.like_count,
            upload_status: music.upload_status,
            is_liked: music.is_liked,
            uploader,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BasicMusicPage {
    pub music: Vec<BasicMusicData>,
    pub total_pages: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MusicLikeData {
    pub is_liked: bool,
}

impl From<catalog_grpc::MusicLikeData> for MusicLikeData {
    fn from(data: catalog_grpc::MusicLikeData) -> Self {
        MusicLikeData {
            is_liked: data.is_liked,
        }
    }
}
