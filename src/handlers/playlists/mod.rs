use axum::{
    Extension, Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    middleware::from_fn_with_state,
    response::{IntoResponse, Response},
    routing::{delete, get, patch, post},
};
use axum_cookie::{CookieLayer, CookieManager};
use validator::Validate;

use crate::{
    clients::{
        auth::AuthClient,
        catalog::catalog_grpc,
        identity::{IdentityClient, identity_grpc},
        playlists::PlaylistsClient,
    },
    handlers::{
        error::HandlerError,
        playlists::dto::{
            BasicPlaylistData, CreatePlaylistReq, PaginationCursor, PlaylistMembershipData,
            PlaylistTrackPage, TogglePlaylistTrackReq, UpdatePlaylistReq,
        },
        tracks::dto::BasicTrackData,
        user::{dto::BasicUserData, get_basic_users},
    },
    middleware::{
        auth::{auth_middleware, get_user_id_from_cookies},
        owner::playlist_owner_middleware,
    },
};

mod dto;

#[derive(Clone)]
struct PlaylistsState {
    pub playlists_client: PlaylistsClient,
    pub identity_client: IdentityClient,
    pub auth_client: AuthClient,
}

#[axum::debug_handler]
async fn create_playlist(
    State(state): State<PlaylistsState>,
    Extension(uploader_id): Extension<i64>,
    Json(body): Json<CreatePlaylistReq>,
) -> Result<Response, HandlerError> {
    body.validate()
        .map_err(|_| HandlerError::BadRequest("name length is invalid".to_string()))?;

    let mut playlists_client = state.playlists_client;

    let req = catalog_grpc::CreatePlaylistReq {
        name: body.name,
        uploader_id,
    };

    let playlist_id = playlists_client
        .create_playlist(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner()
        .playlist_id;

    Ok(Json(playlist_id).into_response())
}

#[axum::debug_handler]
async fn delete_playlist(
    State(state): State<PlaylistsState>,
    Path(playlist_id): Path<i64>,
) -> Result<Response, HandlerError> {
    let mut playlists_client = state.playlists_client;
    let req = catalog_grpc::PlaylistId { playlist_id };

    playlists_client
        .delete_playlist(req)
        .await
        .map_err(|_| HandlerError::InternalError)?;

    Ok(StatusCode::OK.into_response())
}

#[axum::debug_handler]
async fn update_playlist(
    State(state): State<PlaylistsState>,
    Path(playlist_id): Path<i64>,
    Json(body): Json<UpdatePlaylistReq>,
) -> Result<Response, HandlerError> {
    body.validate()
        .map_err(|_| HandlerError::BadRequest("invalid name length".to_string()))?;

    let mut playlists_client = state.playlists_client;
    let req = catalog_grpc::UpdatePlaylistReq {
        playlist_id,
        new_name: body.new_name,
    };

    playlists_client
        .update_playlist(req)
        .await
        .map_err(|_| HandlerError::InternalError)?;

    Ok(StatusCode::OK.into_response())
}

#[axum::debug_handler]
async fn toggle_playlist_track(
    State(state): State<PlaylistsState>,
    Path(playlist_id): Path<i64>,
    Json(body): Json<TogglePlaylistTrackReq>,
) -> Result<Response, HandlerError> {
    let mut playlists_client = state.playlists_client;
    let req = catalog_grpc::TogglePlaylistTrackReq {
        playlist_id,
        track_id: body.track_id,
    };

    let membership = playlists_client
        .toggle_playlist_track(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();

    Ok(Json(PlaylistMembershipData::from(membership)).into_response())
}

#[axum::debug_handler]
async fn get_user_playlists(
    State(state): State<PlaylistsState>,
    Path(user_id): Path<i64>,
    Query(query): Query<PaginationCursor>,
    cookies: CookieManager,
) -> Result<Response, HandlerError> {
    let mut playlists_client = state.playlists_client;
    let requester_id = get_user_id_from_cookies(state.auth_client, cookies).await;

    let req = catalog_grpc::GetUserPlaylistsReq {
        user_id,
        last_id: query.last_id,
        requester_id,
    };

    let playlists = playlists_client
        .get_user_playlists(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner()
        .playlists;

    let user_ids = playlists.iter().map(|v| v.uploader_id).collect();
    let users = get_basic_users(state.identity_client, user_ids).await.ok();

    Ok(Json(
        playlists
            .into_iter()
            .map(|playlist| {
                let uploader = users
                    .as_ref()
                    .and_then(|users| users.get(&playlist.uploader_id).cloned());
                BasicPlaylistData::new(playlist, uploader)
            })
            .collect::<Vec<BasicPlaylistData>>(),
    )
    .into_response())
}

#[axum::debug_handler]
async fn get_playlist_tracks(
    State(state): State<PlaylistsState>,
    Path(playlist_id): Path<i64>,
    Query(query): Query<PaginationCursor>,
    cookies: CookieManager,
) -> Result<Response, HandlerError> {
    let auth_client = state.auth_client;
    let mut playlists_client = state.playlists_client;
    let requester_id = get_user_id_from_cookies(auth_client, cookies).await;

    let req = catalog_grpc::GetPlaylistTracksReq {
        playlist_id,
        last_id: query.last_id,
        requester_id,
    };

    let track_page = playlists_client
        .get_playlist_tracks(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();

    let user_ids = track_page.tracks.iter().map(|v| v.uploader_id).collect();
    let users = get_basic_users(state.identity_client, user_ids).await.ok();

    let tracks: Vec<BasicTrackData> = track_page
        .tracks
        .into_iter()
        .map(|v| {
            let uploader = users
                .as_ref()
                .and_then(|users| users.get(&v.uploader_id).cloned());
            BasicTrackData::new(v, uploader)
        })
        .collect();

    let last_id = (!tracks.is_empty()).then_some(track_page.last_id);

    Ok(Json(PlaylistTrackPage { tracks, last_id })
    .into_response())
}

#[axum::debug_handler]
async fn get_playlist(
    State(state): State<PlaylistsState>,
    Path(playlist_id): Path<i64>,
    cookies: CookieManager,
) -> Result<Response, HandlerError> {
    let mut playlists_client = state.playlists_client;
    let mut identity_client = state.identity_client;
    let requester_id = get_user_id_from_cookies(state.auth_client, cookies).await;

    let playlist = playlists_client
        .get_basic_playlist(catalog_grpc::GetPlaylistReq {
            playlist_id,
            requester_id,
        })
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();

    let uploader = identity_client
        .get_basic_user(identity_grpc::UserId {
            user_id: playlist.uploader_id,
        })
        .await
        .ok()
        .map(|v| BasicUserData::from(v.into_inner()));

    Ok(Json(BasicPlaylistData::new(playlist, uploader)).into_response())
}

pub fn create_playlists_router(
    playlists_client: PlaylistsClient,
    identity_client: IdentityClient,
    auth_client: AuthClient,
) -> Router {
    Router::new()
        .route("/user/{user_id}", get(get_user_playlists))
        .route("/{playlist_id}/tracks", get(get_playlist_tracks))
        .route("/{playlist_id}", get(get_playlist))
        .merge(
            Router::new()
                .merge(Router::new().route("/", post(create_playlist)))
                .merge(
                    Router::new()
                        .route("/{playlist_id}", delete(delete_playlist))
                        .route("/{playlist_id}", patch(update_playlist))
                        .route("/{playlist_id}/tracks", patch(toggle_playlist_track))
                        .layer(from_fn_with_state(
                            playlists_client.clone(),
                            playlist_owner_middleware,
                        )),
                )
                .layer(from_fn_with_state(auth_client.clone(), auth_middleware)),
        )
        .with_state(PlaylistsState {
            playlists_client,
            identity_client,
            auth_client,
        })
        .layer(CookieLayer::strict())
}
