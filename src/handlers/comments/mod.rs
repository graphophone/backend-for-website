use std::collections::HashMap;

use axum::{
    Extension, Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    middleware::from_fn_with_state,
    response::{IntoResponse, Response},
    routing::{delete, get, patch, post},
};
use axum_cookie::{CookieLayer, CookieManager};

use crate::{
    clients::{
        auth::AuthClient, catalog::catalog_grpc, comments::CommentsClient,
        identity::IdentityClient, music::MusicClient, social::social_grpc,
    },
    handlers::{
        comments::dto::{
            CommentData, CommentLikeData, CommentsPage, CommentsPageQuery, CreateCommentReq,
            UpdateCommentReq,
        },
        error::HandlerError,
        music::dto::BasicMusicData,
        user::get_basic_users,
    },
    middleware::{
        auth::{auth_middleware, get_user_id_from_cookies},
        owner::comment_owner_middleware,
    },
};

pub mod dto;

#[derive(Clone)]
struct CommentsState {
    pub comments_client: CommentsClient,
    pub auth_client: AuthClient,
    pub identity_client: IdentityClient,
    pub music_client: MusicClient,
}

#[axum::debug_handler]
async fn create_comment(
    State(state): State<CommentsState>,
    Extension(user_id): Extension<i64>,
    Json(body): Json<CreateCommentReq>,
) -> Result<Response, HandlerError> {
    let req = social_grpc::CreateCommentReq {
        music_id: body.music_id,
        user_id,
        content: body.content,
    };
    let mut comments_client = state.comments_client;

    comments_client
        .create_comment(req)
        .await
        .map_err(|_| HandlerError::InternalError)?;

    Ok(StatusCode::OK.into_response())
}

#[axum::debug_handler]
async fn delete_comment(
    State(state): State<CommentsState>,
    Path(comment_id): Path<i64>,
) -> Result<Response, HandlerError> {
    let req = social_grpc::CommentId { comment_id };
    let mut comments_client = state.comments_client;

    comments_client
        .delete_comment(req)
        .await
        .map_err(|_| HandlerError::InternalError)?;

    Ok(StatusCode::OK.into_response())
}

#[axum::debug_handler]
async fn update_comment(
    State(state): State<CommentsState>,
    Path(comment_id): Path<i64>,
    Json(body): Json<UpdateCommentReq>,
) -> Result<Response, HandlerError> {
    let req = social_grpc::UpdateCommentReq {
        comment_id,
        new_content: body.new_content,
    };
    let mut comments_client = state.comments_client;

    comments_client
        .update_comment(req)
        .await
        .map_err(|_| HandlerError::InternalError)?;

    Ok(StatusCode::OK.into_response())
}

#[axum::debug_handler]
async fn toggle_comment_like(
    State(state): State<CommentsState>,
    Extension(user_id): Extension<i64>,
    Path(comment_id): Path<i64>,
) -> Result<Response, HandlerError> {
    let req = social_grpc::ToggleCommentLikeReq {
        comment_id,
        user_id,
    };
    let mut comments_client = state.comments_client;

    let comment_like = comments_client
        .toggle_comment_like(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();

    Ok(Json(CommentLikeData::from(comment_like)).into_response())
}

#[axum::debug_handler]
async fn get_music_comments(
    State(state): State<CommentsState>,
    Path(music_id): Path<i64>,
    Query(query): Query<CommentsPageQuery>,
    cookies: CookieManager,
) -> Result<Response, HandlerError> {
    let requester_id = get_user_id_from_cookies(state.auth_client, cookies).await;
    let mut comments_client = state.comments_client;

    let req = social_grpc::GetMusicCommentsReq {
        music_id,
        page_number: query.page_number,
        requester_id,
    };

    let comments_page = comments_client
        .get_music_comments(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();

    let user_ids = comments_page
        .comments
        .iter()
        .map(|v| v.commenter_id)
        .collect();
    let users = get_basic_users(state.identity_client, user_ids).await.ok();

    let comments = comments_page
        .comments
        .into_iter()
        .map(|v| {
            let commenter = users
                .as_ref()
                .and_then(|users| users.get(&v.commenter_id).cloned());
            CommentData::new(v, commenter, None)
        })
        .collect();

    Ok(Json(CommentsPage {
        total_pages: comments_page.total_pages,
        comments,
    })
    .into_response())
}

#[axum::debug_handler]
async fn get_user_comments(
    State(state): State<CommentsState>,
    Path(user_id): Path<i64>,
    Query(query): Query<CommentsPageQuery>,
    cookies: CookieManager,
) -> Result<Response, HandlerError> {
    let requester_id = get_user_id_from_cookies(state.auth_client, cookies).await;
    let mut comments_client = state.comments_client;
    let mut music_client = state.music_client;

    let req = social_grpc::GetUserCommentsReq {
        user_id,
        page_number: query.page_number,
        requester_id,
    };

    let comments_page = comments_client
        .get_user_comments(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();

    let music_ids = comments_page.comments.iter().map(|v| v.music_id).collect();
    let req = catalog_grpc::GetBasicMusicReq {
        music_ids,
        requester_id,
    };

    let music = match music_client.get_basic_music(req).await {
        Ok(v) => Some(
            v.into_inner()
                .music
                .into_iter()
                .map(|v| (v.id, BasicMusicData::new(v, None)))
                .collect::<HashMap<_, _>>(),
        ),
        Err(_) => None,
    };

    let comments = comments_page
        .comments
        .into_iter()
        .map(|v| {
            let music = music
                .as_ref()
                .and_then(|music| music.get(&v.music_id).cloned());
            CommentData::new(v, None, music)
        })
        .collect();

    Ok(Json(CommentsPage {
        total_pages: comments_page.total_pages,
        comments,
    })
    .into_response())
}

pub fn create_comments_router(
    comments_client: CommentsClient,
    auth_client: AuthClient,
    identity_client: IdentityClient,
    music_client: MusicClient,
) -> Router {
    Router::new()
        .route("/music/{music_id}", get(get_music_comments))
        .route("/user/{user_id}", get(get_user_comments))
        .merge(
            Router::new()
                .route("/", post(create_comment))
                .route("/{comment_id}/like", patch(toggle_comment_like))
                .merge(
                    Router::new()
                        .route("/{comment_id}", delete(delete_comment))
                        .route("/{comment_id}", patch(update_comment))
                        .layer(from_fn_with_state(
                            comments_client.clone(),
                            comment_owner_middleware,
                        )),
                )
                .layer(from_fn_with_state(auth_client.clone(), auth_middleware)),
        )
        .with_state(CommentsState {
            comments_client,
            auth_client,
            identity_client,
            music_client,
        })
        .layer(CookieLayer::strict())
}
