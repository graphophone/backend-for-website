use serde::Serialize;

use crate::handlers::{comments, playlists, tracks};

#[derive(Serialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum RecentAction {
    TrackUpload(tracks::dto::BasicTrackData),
    PlaylistCreation(playlists::dto::BasicPlaylistData),
    CommentCreation(comments::dto::CommentData),
}

impl RecentAction {
    pub fn get_created_at(&self) -> i64 {
        match self {
            RecentAction::TrackUpload(track) => track.created_at,
            RecentAction::PlaylistCreation(playlist) => playlist.created_at,
            RecentAction::CommentCreation(comment) => comment.created_at,
        }
    }
}
