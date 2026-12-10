use crate::{
    clients::{identity::identity_grpc, social::social_grpc},
    util::{password::validate_password, user_actions::RecentAction},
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

impl From<social_grpc::FollowsCountData> for FollowsCountData {
    fn from(follows_count: social_grpc::FollowsCountData) -> Self {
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

impl From<social_grpc::UserFollowData> for UserFollowData {
    fn from(data: social_grpc::UserFollowData) -> Self {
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

#[derive(Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserReq {
    #[validate(length(min = 1, max = 16))]
    pub username: String,
    #[validate(email)]
    pub email: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub bio: Option<String>,
    pub country: Option<String>,
    pub city: Option<String>,
}

#[derive(Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePasswordReq {
    pub old_password: String,
    #[validate(custom(function = "validate_password"))]
    pub new_password: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadImageReq {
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

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FollowsPageQuery {
    pub page_number: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FollowsPage {
    pub total_pages: i64,
    pub follows: Vec<FollowData>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchUsersPage {
    pub users: Vec<FollowData>,
    pub last_id: Option<i64>,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RecentActionQuery {
    pub last_tracks_id: Option<i64>,
    pub last_playlists_id: Option<i64>,
    pub last_comments_id: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentActionsPage {
    pub last_tracks_id: Option<i64>,
    pub last_playlists_id: Option<i64>,
    pub last_comments_id: Option<i64>,
    pub actions: Vec<RecentAction>,
}
