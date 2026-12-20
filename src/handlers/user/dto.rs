use crate::{
    clients::{follows::follows_grpc, identity::identity_grpc},
    handlers::utils::validation::validate_image_mime_type,
    util::password::validate_password,
};
use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BasicUserData {
    pub user_id: i64,
    pub username: String,
    pub avatar_url: Option<String>,
}

impl From<identity_grpc::BasicUserData> for BasicUserData {
    fn from(user: identity_grpc::BasicUserData) -> Self {
        BasicUserData {
            user_id: user.user_id,
            username: user.username,
            avatar_url: user.avatar_url,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FullUserData {
    pub user_id: i64,
    pub username: String,
    pub avatar_url: Option<String>,
    pub banner_url: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub bio: Option<String>,
    pub country: Option<String>,
    pub city: Option<String>,
    pub email: Option<String>,
}

impl From<identity_grpc::FullUserData> for FullUserData {
    fn from(user: identity_grpc::FullUserData) -> Self {
        FullUserData {
            user_id: user.user_id,
            username: user.username,
            avatar_url: user.avatar_url,
            banner_url: user.banner_url,
            first_name: user.first_name,
            last_name: user.last_name,
            bio: user.bio,
            country: user.country,
            city: user.city,
            email: user.email,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FollowsCountData {
    pub follower_count: i64,
    pub following_count: i64,
    pub is_followed: bool,
}

impl From<follows_grpc::FollowsCountData> for FollowsCountData {
    fn from(follows_count: follows_grpc::FollowsCountData) -> Self {
        FollowsCountData {
            follower_count: follows_count.follower_count,
            following_count: follows_count.following_count,
            is_followed: follows_count.is_followed,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserFollowData {
    pub is_followed: bool,
}

impl From<follows_grpc::UserFollowData> for UserFollowData {
    fn from(data: follows_grpc::UserFollowData) -> Self {
        UserFollowData {
            is_followed: data.is_followed,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FollowData {
    pub user: BasicUserData,
    pub follows_count: Option<FollowsCountData>,
}

impl FollowData {
    pub fn new(follow: follows_grpc::FollowData, user: BasicUserData) -> Self {
        FollowData {
            user,
            follows_count: follow.follows_count.map(FollowsCountData::from),
        }
    }
}

#[derive(Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserReq {
    #[validate(length(min = 3, max = 16))]
    pub username: String,
    #[validate(email)]
    pub email: String,
    #[validate(length(max = 16))]
    pub first_name: Option<String>,
    #[validate(length(max = 16))]
    pub last_name: Option<String>,
    #[validate(length(max = 360))]
    pub bio: Option<String>,
    #[validate(length(max = 24))]
    pub country: Option<String>,
    #[validate(length(max = 24))]
    pub city: Option<String>,
}

#[derive(Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePasswordReq {
    pub old_password: String,
    #[validate(custom(function = "validate_password"))]
    pub new_password: String,
}

#[derive(Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UploadImageReq {
    #[validate(custom(function = "validate_image_mime_type"))]
    pub mime_type: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadImageData {
    pub upload_url: String,
    #[serde(rename = "assetId")]
    pub image_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NotifyUploadImageReq {
    #[serde(rename = "assetId")]
    pub image_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageTypeQuery {
    pub image_type: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FollowsPage {
    pub follows: Vec<FollowData>,
    pub last_id: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchUsersPage {
    pub users: Vec<FollowData>,
    pub last_id: Option<i64>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentUserActionsCursor {
    pub last_tracks_id: Option<i64>,
    pub last_playlists_id: Option<i64>,
    pub last_comments_id: Option<i64>,
    pub last_track_likes_id: Option<i64>,
    pub last_playlist_likes_id: Option<i64>,
    pub last_follows_id: Option<i64>,
}
