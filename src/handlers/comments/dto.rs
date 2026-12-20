use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::{
    clients::comments::comments_grpc,
    handlers::{tracks::dto::BasicTrackData, user::dto::BasicUserData},
};

#[derive(Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct CreateCommentReq {
    pub track_id: i64,
    #[validate(length(min = 1, max = 360))]
    pub content: String,
}

#[derive(Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCommentReq {
    #[validate(length(min = 1, max = 360))]
    pub new_content: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentData {
    pub comment_id: i64,
    pub content: String,
    pub like_count: i64,
    pub is_liked: bool,
    pub created_at: i64,
    pub commenter: Option<BasicUserData>,
    pub track: Option<BasicTrackData>,
}

impl CommentData {
    pub fn new(
        comment: comments_grpc::CommentData,
        commenter: Option<BasicUserData>,
        track: Option<BasicTrackData>,
    ) -> Self {
        CommentData {
            comment_id: comment.comment_id,
            content: comment.content,
            like_count: comment.like_count,
            is_liked: comment.is_liked,
            created_at: comment.created_at,
            commenter,
            track,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentsPage {
    pub comments: Vec<CommentData>,
    pub last_id: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentLikeData {
    pub is_liked: bool,
}

impl From<comments_grpc::CommentLikeData> for CommentLikeData {
    fn from(data: comments_grpc::CommentLikeData) -> Self {
        CommentLikeData {
            is_liked: data.is_liked,
        }
    }
}
