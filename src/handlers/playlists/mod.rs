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
use validator::Validate;

use crate::{
    clients::{
        auth::AuthClient,
        identity::{IdentityClient, identity_grpc},
        playlists::{
            PlaylistsClient,
            playlists_grpc::{self},
        },
    },
    handlers::{
        error::HandlerError,
        playlists::dto::{
            CreatePlaylistReq, EditPlaylistReq, PaginationCursor, PlaylistEntry,
            PlaylistMusicEntry, TogglePlaylistMusicReq,
        },
        user::dto::BasicProfileRes,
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

    let req = playlists_grpc::CreatePlaylistReq {
        name: body.name,
        uploader_id,
    };

    let id = playlists_client
        .create_playlist(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner()
        .playlist_id;

    Ok(Json(id).into_response())
}

#[axum::debug_handler]
async fn delete_playlist(
    State(state): State<PlaylistsState>,
    Path(playlist_id): Path<i64>,
) -> Result<Response, HandlerError> {
    let mut playlists_client = state.playlists_client;
    let req = playlists_grpc::PlaylistId { playlist_id };

    playlists_client
        .remove_playlist(req)
        .await
        .map_err(|_| HandlerError::InternalError)?;

    Ok(StatusCode::OK.into_response())
}

#[axum::debug_handler]
async fn edit_playlist(
    State(state): State<PlaylistsState>,
    Path(playlist_id): Path<i64>,
    Json(body): Json<EditPlaylistReq>,
) -> Result<Response, HandlerError> {
    body.validate()
        .map_err(|_| HandlerError::BadRequest("invalid name length".to_string()))?;

    let mut playlists_client = state.playlists_client;
    let req = playlists_grpc::UpdatePlaylistReq {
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
async fn toggle_playlist_music(
    State(state): State<PlaylistsState>,
    Path(playlist_id): Path<i64>,
    Json(body): Json<TogglePlaylistMusicReq>,
) -> Result<Response, HandlerError> {
    let mut playlists_client = state.playlists_client;
    let req = playlists_grpc::TogglePlaylistMusicReq {
        playlist_id,
        music_id: body.music_id,
    };

    playlists_client
        .toggle_playlist_music(req)
        .await
        .map_err(|_| HandlerError::InternalError)?;

    Ok(StatusCode::OK.into_response())
}

#[axum::debug_handler]
async fn get_playlists_for_user(
    State(state): State<PlaylistsState>,
    Path(uploader_id): Path<i64>,
    Query(query): Query<PaginationCursor>,
) -> Result<Response, HandlerError> {
    let mut playlists_client = state.playlists_client;
    let mut identity_client = state.identity_client;

    let req = playlists_grpc::UserPlaylistsReq {
        uploader_id,
        last_id: query.last_id,
    };

    let playlists = playlists_client
        .get_playlists_for_user(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner()
        .playlist_entries;

    let req = identity_grpc::UserIds {
        user_ids: playlists.iter().map(|v| v.uploader_id).collect(),
    };

    let profiles: Option<HashMap<i64, _>> = match identity_client.get_profiles(req).await {
        Ok(res) => Some(
            res.into_inner()
                .profiles
                .into_iter()
                .map(|v| (v.user_id, v))
                .collect(),
        ),
        Err(_) => None,
    };

    Ok(Json(
        playlists
            .into_iter()
            .map(|playlist| {
                let uploader = profiles
                    .as_ref()
                    .map(|profiles| {
                        profiles
                            .get(&playlist.uploader_id)
                            .map(|p| BasicProfileRes {
                                user_id: p.user_id,
                                username: p.username.clone(),
                                avatar_url: p.avatar_id.clone(),
                                follows_count: None,
                            })
                    })
                    .unwrap_or(None);
                PlaylistEntry {
                    id: playlist.id,
                    name: playlist.name,
                    uploader,
                    thumbnail_id: playlist.thumbnail_id,
                }
            })
            .collect::<Vec<PlaylistEntry>>(),
    )
    .into_response())
}

#[axum::debug_handler]
async fn get_playlist_music(
    State(state): State<PlaylistsState>,
    Path(playlist_id): Path<i64>,
    Query(query): Query<PaginationCursor>,
    cookies: CookieManager,
) -> Result<Response, HandlerError> {
    let auth_client = state.auth_client;
    let mut playlists_client = state.playlists_client;
    let mut identity_client = state.identity_client;
    let requester_id = get_user_id_from_cookies(auth_client, cookies).await;

    let req = playlists_grpc::PlaylistMusicReq {
        playlist_id,
        last_id: query.last_id,
        requester_id,
    };

    let playlists = playlists_client
        .get_playlist_music(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner()
        .music_entries;

    let req = identity_grpc::UserIds {
        user_ids: playlists.iter().map(|v| v.uploader_id).collect(),
    };

    let profiles: Option<HashMap<i64, _>> = match identity_client.get_profiles(req).await {
        Ok(res) => Some(
            res.into_inner()
                .profiles
                .into_iter()
                .map(|v| (v.user_id, v))
                .collect(),
        ),
        Err(_) => None,
    };

    Ok(Json(
        playlists
            .into_iter()
            .map(|music| {
                let uploader = profiles
                    .as_ref()
                    .map(|profiles| {
                        profiles.get(&music.uploader_id).map(|p| BasicProfileRes {
                            user_id: p.user_id,
                            username: p.username.clone(),
                            avatar_url: p.avatar_id.clone(),
                            follows_count: None,
                        })
                    })
                    .unwrap_or(None);
                PlaylistMusicEntry {
                    playlist_music_id: music.playlist_music_id,
                    music_id: music.music_id,
                    title: music.title,
                    thumbnail_url: music.thumbnail_id,
                    duration_seconds: music.duration_seconds,
                    play_count: music.play_count,
                    like_count: music.like_count,
                    upload_status: music.upload_status,
                    is_liked: music.is_liked,
                    uploader,
                }
            })
            .collect::<Vec<PlaylistMusicEntry>>(),
    )
    .into_response())
}

#[axum::debug_handler]
async fn get_playlist(
    State(state): State<PlaylistsState>,
    Path(playlist_id): Path<i64>,
) -> Result<Response, HandlerError> {
    let mut playlists_client = state.playlists_client;
    let mut identity_client = state.identity_client;

    let playlist = playlists_client
        .get_playlist(playlists_grpc::PlaylistId { playlist_id })
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();

    let uploader = identity_client
        .get_basic_profile(identity_grpc::UserId {
            user_id: playlist.uploader_id,
        })
        .await
        .map(|v| {
            let profile = v.into_inner();

            Some(BasicProfileRes {
                user_id: profile.user_id,
                username: profile.username,
                avatar_url: profile.avatar_id,
                follows_count: None,
            })
        })
        .unwrap_or(None);

    Ok(Json(PlaylistEntry {
        id: playlist.id,
        name: playlist.name,
        uploader: uploader,
        thumbnail_id: playlist.thumbnail_id,
    })
    .into_response())
}

pub fn create_playlists_router(
    playlists_client: PlaylistsClient,
    identity_client: IdentityClient,
    auth_client: AuthClient,
) -> Router {
    Router::new()
        .route("/user-playlists/{user_id}", get(get_playlists_for_user))
        .route("/{playlist_id}/music", get(get_playlist_music))
        .route("/{playlist_id}", get(get_playlist))
        .merge(
            Router::new()
                .merge(Router::new().route("/create", post(create_playlist)))
                .merge(
                    Router::new()
                        .route("/{playlist_id}", delete(delete_playlist))
                        .route("/{playlist_id}", patch(edit_playlist))
                        .route("/{playlist_id}/toggle-music", patch(toggle_playlist_music))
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
