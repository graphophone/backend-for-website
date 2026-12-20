use std::sync::Arc;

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
        catalog::catalog_grpc,
        comments::{CommentsClient, comments_grpc},
        identity::IdentityClient,
        tracks::TracksClient,
    },
    handlers::{
        comments::dto::{
            CommentData, CommentLikeData, CommentsPage, CreateCommentReq, UpdateCommentReq,
        },
        error::HandlerError,
        pagination::PageQuery,
        tracks::get_basic_tracks,
        user::get_basic_users,
        utils::validation::validate_body,
    },
    middleware::{
        auth::{auth_middleware, get_user_id_from_cookies},
        owner::comment_owner_middleware,
    },
    util::access_token::AccessTokenDecoder,
};

pub mod dto;

#[derive(Clone)]
struct CommentsState {
    pub comments_client: CommentsClient,
    pub access_token_decoder: Arc<AccessTokenDecoder>,
    pub identity_client: IdentityClient,
    pub tracks_client: TracksClient,
}

async fn check_track_visible(
    mut tracks_client: TracksClient,
    track_id: i64,
    requester_id: Option<i64>,
) -> Result<i64, HandlerError> {
    let req = catalog_grpc::GetBasicTracksReq {
        track_ids: vec![track_id],
        requester_id,
    };
    let track = tracks_client
        .get_basic_tracks(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner()
        .tracks
        .into_iter()
        .next()
        .ok_or(HandlerError::NotFound)?;
    Ok(track.uploader_id)
}

#[axum::debug_handler]
async fn create_comment(
    State(state): State<CommentsState>,
    Extension(user_id): Extension<i64>,
    Json(body): Json<CreateCommentReq>,
) -> Result<Response, HandlerError> {
    validate_body(&body)?;
    let track_uploader_id =
        check_track_visible(state.tracks_client, body.track_id, Some(user_id)).await?;

    let req = comments_grpc::CreateCommentReq {
        track_id: body.track_id,
        user_id,
        content: body.content,
        track_uploader_id,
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
    let req = comments_grpc::CommentId { comment_id };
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
    validate_body(&body)?;

    let req = comments_grpc::UpdateCommentReq {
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
    let req = comments_grpc::ToggleCommentLikeReq {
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
    Query(query): Query<PageQuery>,
    cookies: CookieManager,
) -> Result<Response, HandlerError> {
    let requester_id = get_user_id_from_cookies(&state.access_token_decoder, &cookies);
    let mut comments_client = state.comments_client;

    let req = comments_grpc::GetTrackCommentsReq {
        track_id,
        last_id: query.last_id,
        limit: query.limit,
        requester_id,
    };

    let (track_check, comments_page) = tokio::join!(
        check_track_visible(state.tracks_client, track_id, requester_id),
        comments_client.get_track_comments(req),
    );
    track_check?;

    let comments_page = comments_page
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();

    let last_id = comments_page.last_id;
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

    Ok(Json(CommentsPage { comments, last_id }).into_response())
}

pub async fn get_user_comments_page(
    mut comments_client: CommentsClient,
    tracks_client: TracksClient,
    req: comments_grpc::GetUserCommentsReq,
) -> Result<CommentsPage, tonic::Status> {
    let requester_id = req.requester_id;
    let comments_page = comments_client.get_user_comments(req).await?.into_inner();
    let last_id = comments_page.last_id;
    if comments_page.comments.is_empty() {
        return Ok(CommentsPage {
            comments: Vec::new(),
            last_id,
        });
    }

    let track_ids = comments_page.comments.iter().map(|v| v.track_id).collect();
    let tracks = get_basic_tracks(tracks_client, track_ids, requester_id).await?;
    let comments = comments_page
        .comments
        .into_iter()
        .filter_map(|v| {
            let track = tracks.get(&v.track_id)?.clone();
            Some(CommentData::new(v, None, Some(track)))
        })
        .collect();

    Ok(CommentsPage { comments, last_id })
}

#[axum::debug_handler]
async fn get_user_comments(
    State(state): State<CommentsState>,
    Path(user_id): Path<i64>,
    Query(query): Query<PageQuery>,
    cookies: CookieManager,
) -> Result<Response, HandlerError> {
    let requester_id = get_user_id_from_cookies(&state.access_token_decoder, &cookies);

    let req = comments_grpc::GetUserCommentsReq {
        user_id,
        last_id: query.last_id,
        limit: query.limit,
        requester_id,
    };

    let page = get_user_comments_page(state.comments_client, state.tracks_client, req)
        .await
        .map_err(|_| HandlerError::InternalError)?;

    Ok(Json(page).into_response())
}

pub fn create_comments_router(
    comments_client: CommentsClient,
    access_token_decoder: Arc<AccessTokenDecoder>,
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
                .layer(from_fn_with_state(access_token_decoder.clone(), auth_middleware)),
        )
        .with_state(CommentsState {
            comments_client,
            access_token_decoder,
            identity_client,
            tracks_client,
        })
        .layer(CookieLayer::strict())
}
