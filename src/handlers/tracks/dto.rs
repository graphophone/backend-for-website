use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::{
    clients::catalog::catalog_grpc,
    handlers::{
        categories::dto::CategoryData, user::dto::BasicUserData,
        utils::validation::validate_image_mime_type,
    },
};

#[derive(Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct CreateTrackReq {
    #[validate(length(min = 3, max = 64))]
    pub title: String,
    #[validate(length(max = 360))]
    pub description: Option<String>,
    #[validate(length(min = 1, max = 3))]
    pub categories_ids: Vec<i64>,
    pub is_visible: bool,
}

pub type UpdateTrackReq = CreateTrackReq;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadAssetReq {
    pub mime_type: String,
}

#[derive(Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UploadImageReq {
    #[validate(custom(function = "validate_image_mime_type"))]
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
pub struct FullTrackData {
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
    pub is_visible: bool,
}

impl FullTrackData {
    pub fn new(track: catalog_grpc::FullTrackData, uploader: Option<BasicUserData>) -> Self {
        FullTrackData {
            id: track.id,
            title: track.title,
            description: track.description,
            thumbnail_url: track.thumbnail_url,
            duration_seconds: track.duration_seconds,
            play_count: track.play_count,
            like_count: track.like_count,
            uploader,
            categories: track
                .categories
                .into_iter()
                .map(CategoryData::from)
                .collect(),
            upload_status: track.upload_status,
            created_at: track.created_at,
            is_liked: track.is_liked,
            is_visible: track.is_visible,
        }
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BasicTrackData {
    pub id: i64,
    pub title: String,
    pub thumbnail_url: Option<String>,
    pub duration_seconds: Option<i64>,
    pub play_count: i64,
    pub like_count: i64,
    pub upload_status: String,
    pub is_liked: bool,
    pub is_visible: bool,
    pub uploader: Option<BasicUserData>,
    pub created_at: i64,
}

impl BasicTrackData {
    pub fn new(track: catalog_grpc::BasicTrackData, uploader: Option<BasicUserData>) -> Self {
        BasicTrackData {
            id: track.id,
            title: track.title,
            thumbnail_url: track.thumbnail_url,
            duration_seconds: track.duration_seconds,
            play_count: track.play_count,
            like_count: track.like_count,
            upload_status: track.upload_status,
            is_liked: track.is_liked,
            is_visible: track.is_visible,
            uploader,
            created_at: track.created_at,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BasicTrackPage {
    pub tracks: Vec<BasicTrackData>,
    pub last_id: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LikeData {
    pub is_liked: bool,
}

impl From<catalog_grpc::LikeData> for LikeData {
    fn from(data: catalog_grpc::LikeData) -> Self {
        LikeData {
            is_liked: data.is_liked,
        }
    }
}
