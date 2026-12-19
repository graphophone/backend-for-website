use std::{collections::HashMap, sync::Arc};

use axum::{
    Extension, Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    middleware::from_fn_with_state,
    response::{IntoResponse, Response},
    routing::{delete, get, patch, post},
};
use axum_cookie::{CookieLayer, CookieManager};
use tonic::Code;

use crate::{
    clients::{
        catalog::catalog_grpc,
        identity::{IdentityClient, identity_grpc},
        likes::LikesClient,
        playlists::PlaylistsClient,
    },
    handlers::{
        error::HandlerError,
        pagination::{LimitQuery, PageQuery},
        playlists::dto::{
            BasicPlaylistData, BasicPlaylistPage, CreatePlaylistReq, PlaylistForTrackData,
            PlaylistMembershipData, PlaylistTrackPage, TogglePlaylistTrackReq, UpdatePlaylistReq,
        },
        search::{SearchPageQuery, SearchQuery},
        tracks::dto::{BasicTrackData, LikeData},
        user::{dto::BasicUserData, get_basic_users},
        utils::validation::validate_body,
    },
    middleware::{
        auth::{auth_middleware, get_user_id_from_cookies},
        owner::playlist_owner_middleware,
    },
    util::access_token::AccessTokenDecoder,
};

pub mod dto;

pub async fn get_basic_playlists(
    mut playlists_client: PlaylistsClient,
    playlist_ids: Vec<i64>,
    requester_id: Option<i64>,
) -> Result<HashMap<i64, BasicPlaylistData>, tonic::Status> {
    let req = catalog_grpc::GetBasicPlaylistsReq {
        playlist_ids,
        requester_id,
    };

    let playlists = playlists_client
        .get_basic_playlists(req)
        .await?
        .into_inner()
        .playlists
        .into_iter()
        .map(|v| (v.id, BasicPlaylistData::new(v, None)))
        .collect();

    Ok(playlists)
}

#[derive(Clone)]
struct PlaylistsState {
    pub playlists_client: PlaylistsClient,
    pub likes_client: LikesClient,
    pub identity_client: IdentityClient,
    pub access_token_decoder: Arc<AccessTokenDecoder>,
}

async fn to_playlists_data(
    playlists: Vec<catalog_grpc::BasicPlaylistData>,
    identity_client: IdentityClient,
) -> Vec<BasicPlaylistData> {
    let user_ids = playlists.iter().map(|v| v.uploader_id).collect();
    let users = get_basic_users(identity_client, user_ids).await.ok();

    playlists
        .into_iter()
        .map(|playlist| {
            let uploader = users
                .as_ref()
                .and_then(|users| users.get(&playlist.uploader_id).cloned());
            BasicPlaylistData::new(playlist, uploader)
        })
        .collect()
}

#[axum::debug_handler]
async fn create_playlist(
    State(state): State<PlaylistsState>,
    Extension(uploader_id): Extension<i64>,
    Json(body): Json<CreatePlaylistReq>,
) -> Result<Response, HandlerError> {
    validate_body(&body)?;

    let mut playlists_client = state.playlists_client;

    let req = catalog_grpc::CreatePlaylistReq {
        name: body.name,
        uploader_id,
        is_visible: body.is_visible,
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
    validate_body(&body)?;

    let mut playlists_client = state.playlists_client;
    let req = catalog_grpc::UpdatePlaylistReq {
        playlist_id,
        new_name: body.new_name,
        is_visible: body.is_visible,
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
async fn get_playlists_for_track(
    State(state): State<PlaylistsState>,
    Extension(user_id): Extension<i64>,
    Path(track_id): Path<i64>,
    Query(query): Query<SearchQuery>,
) -> Result<Response, HandlerError> {
    let mut playlists_client = state.playlists_client;
    let req = catalog_grpc::PlaylistsForTrackReq {
        track_id,
        user_id,
        search_token: query.search_token,
    };

    let playlists: Vec<PlaylistForTrackData> = playlists_client
        .get_playlists_for_track(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner()
        .playlists
        .into_iter()
        .map(PlaylistForTrackData::from)
        .collect();

    Ok(Json(playlists).into_response())
}

#[axum::debug_handler]
async fn get_user_playlists(
    State(state): State<PlaylistsState>,
    Path(user_id): Path<i64>,
    Query(query): Query<PageQuery>,
    cookies: CookieManager,
) -> Result<Response, HandlerError> {
    let mut playlists_client = state.playlists_client;
    let requester_id = get_user_id_from_cookies(&state.access_token_decoder, &cookies);

    let req = catalog_grpc::GetUserPlaylistsReq {
        user_id,
        last_id: query.last_id,
        limit: query.limit,
        requester_id,
    };

    let playlist_page = playlists_client
        .get_user_playlists(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();

    let last_id = playlist_page.last_id;
    let playlists = to_playlists_data(playlist_page.playlists, state.identity_client).await;

    Ok(Json(BasicPlaylistPage { playlists, last_id }).into_response())
}

#[axum::debug_handler]
async fn search_playlists(
    State(state): State<PlaylistsState>,
    Query(query): Query<SearchPageQuery>,
    cookies: CookieManager,
) -> Result<Response, HandlerError> {
    let Some(search_token) = query.search_token() else {
        return Ok(Json(BasicPlaylistPage {
            playlists: Vec::new(),
            last_id: None,
        })
        .into_response());
    };
    let mut playlists_client = state.playlists_client;
    let requester_id = get_user_id_from_cookies(&state.access_token_decoder, &cookies);

    let req = catalog_grpc::SearchReq {
        search_token: search_token.to_string(),
        limit: query.limit,
        last_id: query.last_id,
        requester_id,
    };

    let search_page = playlists_client
        .search_playlists(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();

    let last_id = search_page.last_id;
    let playlists = to_playlists_data(search_page.playlists, state.identity_client).await;

    Ok(Json(BasicPlaylistPage { playlists, last_id }).into_response())
}

#[axum::debug_handler]
async fn get_trending_playlists(
    State(state): State<PlaylistsState>,
    Query(LimitQuery { limit }): Query<LimitQuery>,
    cookies: CookieManager,
) -> Result<Response, HandlerError> {
    let mut playlists_client = state.playlists_client;
    let requester_id = get_user_id_from_cookies(&state.access_token_decoder, &cookies);

    let req = catalog_grpc::TrendingReq {
        limit,
        requester_id,
    };

    let playlists = playlists_client
        .get_trending_playlists(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner()
        .playlists;

    Ok(Json(to_playlists_data(playlists, state.identity_client).await).into_response())
}

#[axum::debug_handler]
async fn get_user_liked_playlists(
    State(state): State<PlaylistsState>,
    Path(user_id): Path<i64>,
    Query(query): Query<PageQuery>,
    cookies: CookieManager,
) -> Result<Response, HandlerError> {
    let mut likes_client = state.likes_client;
    let requester_id = get_user_id_from_cookies(&state.access_token_decoder, &cookies);

    let req = catalog_grpc::GetUserLikedReq {
        user_id,
        last_id: query.last_id,
        limit: query.limit,
        requester_id,
    };

    let liked_page = likes_client
        .get_user_liked_playlists(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();

    let last_id = liked_page.last_id;
    let playlists = liked_page
        .playlists
        .into_iter()
        .filter_map(|v| v.playlist)
        .collect();
    let playlists = to_playlists_data(playlists, state.identity_client).await;

    Ok(Json(BasicPlaylistPage { playlists, last_id }).into_response())
}

#[axum::debug_handler]
async fn toggle_playlist_like(
    State(state): State<PlaylistsState>,
    Extension(user_id): Extension<i64>,
    Path(playlist_id): Path<i64>,
) -> Result<Response, HandlerError> {
    let mut likes_client = state.likes_client;
    let req = catalog_grpc::TogglePlaylistLikeReq {
        user_id,
        playlist_id,
    };

    let like = likes_client
        .toggle_playlist_like(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();

    Ok(Json(LikeData::from(like)).into_response())
}

#[axum::debug_handler]
async fn get_playlist_tracks(
    State(state): State<PlaylistsState>,
    Path(playlist_id): Path<i64>,
    Query(query): Query<PageQuery>,
    cookies: CookieManager,
) -> Result<Response, HandlerError> {
    let mut playlists_client = state.playlists_client;
    let requester_id = get_user_id_from_cookies(&state.access_token_decoder, &cookies);

    let req = catalog_grpc::GetPlaylistTracksReq {
        playlist_id,
        last_id: query.last_id,
        limit: query.limit,
        requester_id,
    };

    let track_page = playlists_client
        .get_playlist_tracks(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();

    let last_id = track_page.last_id;
    let user_ids = track_page.tracks.iter().map(|v| v.uploader_id).collect();
    let users = get_basic_users(state.identity_client, user_ids).await.ok();

    let tracks = track_page
        .tracks
        .into_iter()
        .map(|v| {
            let uploader = users
                .as_ref()
                .and_then(|users| users.get(&v.uploader_id).cloned());
            BasicTrackData::new(v, uploader)
        })
        .collect();

    Ok(Json(PlaylistTrackPage { tracks, last_id }).into_response())
}

#[axum::debug_handler]
async fn get_playlist(
    State(state): State<PlaylistsState>,
    Path(playlist_id): Path<i64>,
    cookies: CookieManager,
) -> Result<Response, HandlerError> {
    let mut playlists_client = state.playlists_client;
    let mut identity_client = state.identity_client;
    let requester_id = get_user_id_from_cookies(&state.access_token_decoder, &cookies);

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

#[axum::debug_handler]
async fn request_play(
    State(state): State<PlaylistsState>,
    Path(playlist_id): Path<i64>,
    cookies: CookieManager,
) -> Result<Response, HandlerError> {
    let mut playlists_client = state.playlists_client;
    let requester_id = get_user_id_from_cookies(&state.access_token_decoder, &cookies);

    let req = catalog_grpc::PlaylistPlayReq {
        playlist_id,
        requester_id,
    };

    match playlists_client.register_playlist_play(req).await {
        Ok(_) => Ok(StatusCode::OK.into_response()),
        Err(e) if e.code() == Code::NotFound => Err(HandlerError::NotFound),
        Err(_) => Err(HandlerError::InternalError),
    }
}

pub fn create_playlists_router(
    playlists_client: PlaylistsClient,
    likes_client: LikesClient,
    identity_client: IdentityClient,
    access_token_decoder: Arc<AccessTokenDecoder>,
) -> Router {
    Router::new()
        .route("/search", get(search_playlists))
        .route("/trending", get(get_trending_playlists))
        .route("/user/{user_id}", get(get_user_playlists))
        .route("/user/{user_id}/liked", get(get_user_liked_playlists))
        .route("/{playlist_id}/tracks", get(get_playlist_tracks))
        .route("/{playlist_id}", get(get_playlist))
        .route("/{playlist_id}/play", post(request_play))
        .merge(
            Router::new()
                .merge(
                    Router::new()
                        .route("/", post(create_playlist))
                        .route("/{playlist_id}/like", patch(toggle_playlist_like))
                        .route("/for-track/{track_id}", get(get_playlists_for_track)),
                )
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
                .layer(from_fn_with_state(access_token_decoder.clone(), auth_middleware)),
        )
        .with_state(PlaylistsState {
            playlists_client,
            likes_client,
            identity_client,
            access_token_decoder,
        })
        .layer(CookieLayer::strict())
}
