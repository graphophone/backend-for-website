use serde::Serialize;

use crate::{
    clients::notifications::notifications_grpc,
    handlers::{
        playlists::dto::BasicPlaylistData, tracks::dto::BasicTrackData, user::dto::BasicUserData,
    },
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationData {
    pub notification_id: i64,
    pub notification_type: String,
    pub is_read: bool,
    pub created_at: i64,
    pub actor: Option<BasicUserData>,
    pub track: Option<BasicTrackData>,
    pub playlist: Option<BasicPlaylistData>,
}

impl NotificationData {
    pub fn new(
        notification: notifications_grpc::NotificationData,
        actor: Option<BasicUserData>,
        track: Option<BasicTrackData>,
        playlist: Option<BasicPlaylistData>,
    ) -> Self {
        NotificationData {
            notification_id: notification.notification_id,
            notification_type: notification.notification_type,
            is_read: notification.is_read,
            created_at: notification.created_at,
            actor,
            track,
            playlist,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationsPage {
    pub notifications: Vec<NotificationData>,
    pub last_id: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnreadCountData {
    pub unread_count: i64,
}

impl From<notifications_grpc::UnreadCountData> for UnreadCountData {
    fn from(data: notifications_grpc::UnreadCountData) -> Self {
        UnreadCountData {
            unread_count: data.unread_count,
        }
    }
}
