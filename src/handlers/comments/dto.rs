use serde::{Deserialize, Serialize};

use crate::{
    clients::social::social_grpc,
    handlers::{music::dto::BasicMusicData, user::dto::BasicUserData},
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCommentReq {
    pub music_id: i64,
    pub content: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCommentReq {
    pub new_content: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentsPageQuery {
    pub page_number: i64,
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
    pub music: Option<BasicMusicData>,
}

impl CommentData {
    pub fn new(
        comment: social_grpc::CommentData,
        commenter: Option<BasicUserData>,
        music: Option<BasicMusicData>,
    ) -> Self {
        CommentData {
            comment_id: comment.comment_id,
            content: comment.content,
            like_count: comment.like_count,
            is_liked: comment.is_liked,
            created_at: comment.created_at,
            commenter,
            music,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentsPage {
    pub total_pages: i64,
    pub comments: Vec<CommentData>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentLikeData {
    pub is_liked: bool,
}

impl From<social_grpc::CommentLikeData> for CommentLikeData {
    fn from(data: social_grpc::CommentLikeData) -> Self {
        CommentLikeData {
            is_liked: data.is_liked,
        }
    }
}
