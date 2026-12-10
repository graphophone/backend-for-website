use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::{
    clients::catalog::catalog_grpc,
    handlers::{tracks::dto::BasicTrackData, user::dto::BasicUserData},
};

#[derive(Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct CreatePlaylistReq {
    #[validate(length(min = 1, max = 24))]
    pub name: String,
    pub is_visible: bool,
}

#[derive(Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePlaylistReq {
    #[validate(length(min = 1, max = 24))]
    pub new_name: String,
    pub is_visible: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TogglePlaylistTrackReq {
    pub track_id: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaginationCursor {
    pub last_id: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BasicPlaylistData {
    pub id: i64,
    pub name: String,
    pub uploader: Option<BasicUserData>,
    pub thumbnail_url: Option<String>,
    pub tracks_count: i64,
    pub total_duration_seconds: i64,
    pub like_count: i64,
    pub is_liked: bool,
    pub is_visible: bool,
    pub created_at: i64,
}

impl BasicPlaylistData {
    pub fn new(playlist: catalog_grpc::BasicPlaylistData, uploader: Option<BasicUserData>) -> Self {
        BasicPlaylistData {
            id: playlist.id,
            name: playlist.name,
            uploader,
            thumbnail_url: playlist.thumbnail_url,
            tracks_count: playlist.tracks_count,
            total_duration_seconds: playlist.total_duration_seconds,
            like_count: playlist.like_count,
            is_liked: playlist.is_liked,
            is_visible: playlist.is_visible,
            created_at: playlist.created_at,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BasicPlaylistPage {
    pub playlists: Vec<BasicPlaylistData>,
    pub last_id: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistTrackPage {
    pub tracks: Vec<BasicTrackData>,
    pub last_id: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistMembershipData {
    pub is_added: bool,
}

impl From<catalog_grpc::PlaylistMembershipData> for PlaylistMembershipData {
    fn from(data: catalog_grpc::PlaylistMembershipData) -> Self {
        PlaylistMembershipData {
            is_added: data.is_added,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistForTrackData {
    pub id: i64,
    pub name: String,
    pub thumbnail_url: Option<String>,
    pub is_visible: bool,
    pub is_added: bool,
}

impl From<catalog_grpc::PlaylistForTrackData> for PlaylistForTrackData {
    fn from(playlist: catalog_grpc::PlaylistForTrackData) -> Self {
        PlaylistForTrackData {
            id: playlist.id,
            name: playlist.name,
            thumbnail_url: playlist.thumbnail_url,
            is_visible: playlist.is_visible,
            is_added: playlist.is_added,
        }
    }
}
