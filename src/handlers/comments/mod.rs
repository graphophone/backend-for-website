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
        identity::IdentityClient, social::social_grpc, tracks::TracksClient,
    },
    handlers::{
        comments::dto::{
            CommentData, CommentLikeData, CommentsPage, CommentsPageQuery, CreateCommentReq,
            UpdateCommentReq,
        },
        error::HandlerError,
        tracks::dto::BasicTrackData,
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
    pub tracks_client: TracksClient,
}

#[axum::debug_handler]
async fn create_comment(
    State(state): State<CommentsState>,
    Extension(user_id): Extension<i64>,
    Json(body): Json<CreateCommentReq>,
) -> Result<Response, HandlerError> {
    let req = social_grpc::CreateCommentReq {
        track_id: body.track_id,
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
async fn get_track_comments(
    State(state): State<CommentsState>,
    Path(track_id): Path<i64>,
    Query(query): Query<CommentsPageQuery>,
    cookies: CookieManager,
) -> Result<Response, HandlerError> {
    let requester_id = get_user_id_from_cookies(state.auth_client, cookies).await;
    let mut comments_client = state.comments_client;

    let req = social_grpc::GetTrackCommentsReq {
        track_id,
        page_number: query.page_number,
        requester_id,
    };

    let comments_page = comments_client
        .get_track_comments(req)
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
    let mut tracks_client = state.tracks_client;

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

    let track_ids = comments_page.comments.iter().map(|v| v.track_id).collect();
    let req = catalog_grpc::GetBasicTracksReq {
        track_ids,
        requester_id,
    };

    let tracks = match tracks_client.get_basic_tracks(req).await {
        Ok(v) => Some(
            v.into_inner()
                .tracks
                .into_iter()
                .map(|v| (v.id, BasicTrackData::new(v, None)))
                .collect::<HashMap<_, _>>(),
        ),
        Err(_) => None,
    };

    let comments = comments_page
        .comments
        .into_iter()
        .map(|v| {
            let track = tracks
                .as_ref()
                .and_then(|tracks| tracks.get(&v.track_id).cloned());
            CommentData::new(v, None, track)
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
    tracks_client: TracksClient,
) -> Router {
    Router::new()
        .route("/track/{track_id}", get(get_track_comments))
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
            tracks_client,
        })
        .layer(CookieLayer::strict())
}
