use serde::Serialize;

use crate::handlers::{
    comments::dto::CommentData,
    playlists::dto::BasicPlaylistData,
    tracks::dto::BasicTrackData,
    user::dto::{BasicUserData, FollowData},
};

#[derive(Serialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum RecentActionData {
    TrackUpload(BasicTrackData),
    PlaylistCreation(BasicPlaylistData),
    CommentCreation(CommentData),
    TrackLike(BasicTrackData),
    PlaylistLike(BasicPlaylistData),
    Follow(FollowData),
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentAction {
    pub id: i64,
    pub created_at: i64,
    #[serde(skip)]
    pub user_id: i64,
    pub user: Option<BasicUserData>,
    #[serde(flatten)]
    pub data: RecentActionData,
}

#[derive(Serialize)]
pub struct RecentActionsPage<C> {
    pub actions: Vec<RecentAction>,
    pub cursor: Option<C>,
}
