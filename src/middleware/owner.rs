use crate::{
    clients::{
        catalog::catalog_grpc,
        comments::{CommentsClient, comments_grpc},
        playlists::PlaylistsClient,
        tracks::TracksClient,
    },
    handlers::error::HandlerError,
};
use axum::{
    Extension,
    extract::{Path, Request, State},
    middleware::Next,
    response::Response,
};

pub async fn track_owner_middleware(
    Extension(user_id): Extension<i64>,
    Path(track_id): Path<i64>,
    State(mut tracks_client): State<TracksClient>,
    req: Request,
    next: Next,
) -> Result<Response, HandlerError> {
    match tracks_client
        .check_owner(catalog_grpc::CheckTrackOwnerReq { track_id, user_id })
        .await
    {
        Ok(_) => Ok(next.run(req).await),
        Err(_) => Err(HandlerError::Unauthorized),
    }
}

pub async fn comment_owner_middleware(
    Extension(user_id): Extension<i64>,
    State(mut comments_client): State<CommentsClient>,
    Path(comment_id): Path<i64>,
    req: Request,
    next: Next,
) -> Result<Response, HandlerError> {
    match comments_client
        .check_owner(comments_grpc::CheckCommentOwnerReq {
            user_id,
            comment_id,
        })
        .await
    {
        Ok(_) => Ok(next.run(req).await),
        Err(_) => Err(HandlerError::Unauthorized),
    }
}

pub async fn playlist_owner_middleware(
    Extension(user_id): Extension<i64>,
    State(mut playlists_client): State<PlaylistsClient>,
    Path(playlist_id): Path<i64>,
    req: Request,
    next: Next,
) -> Result<Response, HandlerError> {
    match playlists_client
        .check_owner(catalog_grpc::CheckPlaylistOwnerReq {
            playlist_id,
            user_id,
        })
        .await
    {
        Ok(_) => Ok(next.run(req).await),
        Err(_) => Err(HandlerError::Unauthorized),
    }
}
