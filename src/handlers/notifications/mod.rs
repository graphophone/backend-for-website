use std::sync::Arc;

use axum::{
    Extension, Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    middleware::from_fn_with_state,
    response::{IntoResponse, Response},
    routing::{get, patch},
};
use axum_cookie::CookieLayer;

use crate::{
    clients::{
        identity::IdentityClient,
        notifications::{NotificationsClient, notifications_grpc},
        playlists::PlaylistsClient,
        tracks::TracksClient,
    },
    handlers::{
        error::HandlerError,
        notifications::dto::{NotificationData, NotificationsPage, UnreadCountData},
        pagination::PageQuery,
        playlists::get_basic_playlists,
        tracks::get_basic_tracks,
        user::get_basic_users,
    },
    middleware::auth::auth_middleware,
    util::access_token::AccessTokenDecoder,
};

pub mod dto;

#[derive(Clone)]
struct NotificationsState {
    pub notifications_client: NotificationsClient,
    pub identity_client: IdentityClient,
    pub tracks_client: TracksClient,
    pub playlists_client: PlaylistsClient,
}

#[axum::debug_handler]
async fn get_notifications(
    State(state): State<NotificationsState>,
    Extension(user_id): Extension<i64>,
    Query(query): Query<PageQuery>,
) -> Result<Response, HandlerError> {
    let mut notifications_client = state.notifications_client;

    let req = notifications_grpc::GetNotificationsReq {
        user_id,
        last_id: query.last_id,
        limit: query.limit,
    };
    let page = notifications_client
        .get_notifications(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();
    let last_id = page.last_id;

    let actor_ids = page.notifications.iter().map(|v| v.actor_id).collect();
    let track_ids = page
        .notifications
        .iter()
        .filter(|v| matches!(v.notification_type.as_str(), "track_like" | "comment"))
        .map(|v| v.entity_id)
        .collect();
    let playlist_ids = page
        .notifications
        .iter()
        .filter(|v| v.notification_type == "playlist_like")
        .map(|v| v.entity_id)
        .collect();

    let (actors, tracks, playlists) = tokio::join!(
        get_basic_users(state.identity_client, actor_ids),
        get_basic_tracks(state.tracks_client, track_ids, Some(user_id)),
        get_basic_playlists(state.playlists_client, playlist_ids, Some(user_id)),
    );
    let actors = actors.ok();
    let tracks = tracks.map_err(|_| HandlerError::InternalError)?;
    let playlists = playlists.map_err(|_| HandlerError::InternalError)?;

    let notifications = page
        .notifications
        .into_iter()
        .filter_map(|v| {
            let actor = actors
                .as_ref()
                .and_then(|actors| actors.get(&v.actor_id).cloned());
            let (track, playlist) = match v.notification_type.as_str() {
                "track_like" | "comment" => (Some(tracks.get(&v.entity_id)?.clone()), None),
                "playlist_like" => (None, Some(playlists.get(&v.entity_id)?.clone())),
                _ => (None, None),
            };
            Some(NotificationData::new(v, actor, track, playlist))
        })
        .collect();

    Ok(Json(NotificationsPage {
        notifications,
        last_id,
    })
    .into_response())
}

#[axum::debug_handler]
async fn get_unread_count(
    State(state): State<NotificationsState>,
    Extension(user_id): Extension<i64>,
) -> Result<Response, HandlerError> {
    let mut notifications_client = state.notifications_client;

    let req = notifications_grpc::GetUnreadCountReq { user_id };
    let unread_count = notifications_client
        .get_unread_count(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();

    Ok(Json(UnreadCountData::from(unread_count)).into_response())
}

#[axum::debug_handler]
async fn mark_notifications_read(
    State(state): State<NotificationsState>,
    Extension(user_id): Extension<i64>,
) -> Result<Response, HandlerError> {
    let mut notifications_client = state.notifications_client;

    let req = notifications_grpc::MarkNotificationsReadReq { user_id };
    notifications_client
        .mark_notifications_read(req)
        .await
        .map_err(|_| HandlerError::InternalError)?;

    Ok(StatusCode::OK.into_response())
}

#[axum::debug_handler]
async fn mark_notification_read(
    State(state): State<NotificationsState>,
    Extension(user_id): Extension<i64>,
    Path(notification_id): Path<i64>,
) -> Result<Response, HandlerError> {
    let mut notifications_client = state.notifications_client;

    let req = notifications_grpc::MarkNotificationReadReq {
        user_id,
        notification_id,
    };
    notifications_client
        .mark_notification_read(req)
        .await
        .map_err(|_| HandlerError::InternalError)?;

    Ok(StatusCode::OK.into_response())
}

pub fn create_notifications_router(
    access_token_decoder: Arc<AccessTokenDecoder>,
    notifications_client: NotificationsClient,
    identity_client: IdentityClient,
    tracks_client: TracksClient,
    playlists_client: PlaylistsClient,
) -> Router {
    Router::new()
        .route("/", get(get_notifications))
        .route("/unread-count", get(get_unread_count))
        .route("/read", patch(mark_notifications_read))
        .route("/{notification_id}/read", patch(mark_notification_read))
        .layer(from_fn_with_state(access_token_decoder, auth_middleware))
        .with_state(NotificationsState {
            notifications_client,
            identity_client,
            tracks_client,
            playlists_client,
        })
        .layer(CookieLayer::strict())
}
