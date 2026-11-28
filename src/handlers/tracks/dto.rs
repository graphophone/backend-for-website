use serde::{Deserialize, Serialize};

use crate::{
    clients::catalog::catalog_grpc,
    handlers::{categories::dto::CategoryData, user::dto::BasicUserData},
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserTrackPageQuery {
    pub page_number: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTrackReq {
    pub title: String,
    pub description: Option<String>,
    pub categories_ids: Vec<i64>,
}

pub type UpdateTrackReq = CreateTrackReq;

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
    pub uploader: Option<BasicUserData>,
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
            uploader,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BasicTrackPage {
    pub tracks: Vec<BasicTrackData>,
    pub total_pages: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackLikeData {
    pub is_liked: bool,
}

impl From<catalog_grpc::TrackLikeData> for TrackLikeData {
    fn from(data: catalog_grpc::TrackLikeData) -> Self {
        TrackLikeData {
            is_liked: data.is_liked,
        }
    }
}
