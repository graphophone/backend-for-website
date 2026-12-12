use std::{collections::HashMap, sync::Arc};

use axum::{
    Extension, Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    middleware::from_fn_with_state,
    response::{IntoResponse, Response},
    routing::{delete, get, patch, post, put},
};
use axum_cookie::{CookieLayer, CookieManager};
use tonic::Code;

use crate::{
    clients::{
        catalog::catalog_grpc::{self},
        identity::{IdentityClient, identity_grpc},
        likes::LikesClient,
        tracks::TracksClient,
    },
    handlers::{
        error::HandlerError,
        pagination::{LimitQuery, PageQuery},
        search::SearchPageQuery,
        tracks::dto::{
            BasicTrackData, BasicTrackPage, CreateTrackReq, FullTrackData, LikeData, UpdateTrackReq,
        },
        user::{dto::BasicUserData, get_basic_users},
    },
    middleware::{
        auth::{auth_middleware, get_user_id_from_cookies},
        owner::track_owner_middleware,
    },
    util::access_token::AccessTokenDecoder,
};

pub mod dto;

#[derive(Clone)]
struct TracksState {
    pub tracks_client: TracksClient,
    pub likes_client: LikesClient,
    pub identity_client: IdentityClient,
    pub access_token_decoder: Arc<AccessTokenDecoder>,
}

pub async fn get_basic_tracks(
    mut tracks_client: TracksClient,
    track_ids: Vec<i64>,
    requester_id: Option<i64>,
) -> Result<HashMap<i64, BasicTrackData>, tonic::Status> {
    let req = catalog_grpc::GetBasicTracksReq {
        track_ids,
        requester_id,
    };

    let tracks = tracks_client
        .get_basic_tracks(req)
        .await?
        .into_inner()
        .tracks
        .into_iter()
        .map(|v| (v.id, BasicTrackData::new(v, None)))
        .collect();

    Ok(tracks)
}

async fn to_tracks_data(
    tracks: Vec<catalog_grpc::BasicTrackData>,
    identity_client: IdentityClient,
) -> Vec<BasicTrackData> {
    let user_ids = tracks.iter().map(|v| v.uploader_id).collect();
    let users = get_basic_users(identity_client, user_ids).await.ok();

    tracks
        .into_iter()
        .map(|track| {
            let uploader = users
                .as_ref()
                .and_then(|users| users.get(&track.uploader_id).cloned());
            BasicTrackData::new(track, uploader)
        })
        .collect()
}

async fn create_track(
    State(mut tracks_client): State<TracksClient>,
    Extension(user_id): Extension<i64>,
    Json(body): Json<CreateTrackReq>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::CreateTrackReq {
        title: body.title,
        description: body.description,
        uploader_id: user_id,
        is_visible: body.is_visible,
        categories_ids: body.categories_ids,
    };
    let track_id = match tracks_client.create_track(req).await {
        Ok(v) => v.into_inner().track_id,
        Err(_) => return Err(HandlerError::InternalError),
    };
    Ok(Json(track_id).into_response())
}

#[axum::debug_handler]
async fn request_upload_thumbnail(
    State(mut tracks_client): State<TracksClient>,
    Path(track_id): Path<i64>,
    Json(body): Json<dto::UploadAssetReq>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::UploadAssetReq {
        track_id,
        mime_type: body.mime_type,
    };
    match tracks_client.upload_thumbnail(req).await {
        Ok(res) => {
            let res = res.into_inner();

            Ok(Json(dto::UploadAssetData {
                upload_url: res.upload_url,
                asset_id: res.asset_id,
            })
            .into_response())
        }
        Err(e) => {
            if e.code().eq(&Code::AlreadyExists) {
                Err(HandlerError::Conflict)
            } else {
                Err(HandlerError::InternalError)
            }
        }
    }
}

#[axum::debug_handler]
async fn notify_upload_thumbnail(
    State(mut tracks_client): State<TracksClient>,
    Path(track_id): Path<i64>,
    Json(body): Json<dto::NotifyUploadAssetReq>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::NotifyUploadAssetReq {
        track_id,
        asset_id: body.asset_id,
    };
    match tracks_client.notify_upload_thumbnail(req).await {
        Ok(_) => Ok(StatusCode::OK.into_response()),
        Err(e) => {
            if e.code().eq(&Code::AlreadyExists) {
                Err(HandlerError::Conflict)
            } else {
                Err(HandlerError::InternalError)
            }
        }
    }
}

#[axum::debug_handler]
async fn remove_thumbnail(
    State(mut tracks_client): State<TracksClient>,
    Path(track_id): Path<i64>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::RemoveThumbnailReq { track_id };
    match tracks_client.remove_thumbnail(req).await {
        Ok(_) => Ok(StatusCode::OK.into_response()),
        Err(e) => {
            if e.code().eq(&Code::AlreadyExists) {
                Err(HandlerError::Conflict)
            } else {
                Err(HandlerError::InternalError)
            }
        }
    }
}

async fn get_full_track(
    State(state): State<TracksState>,
    cookies: CookieManager,
    Path(track_id): Path<i64>,
) -> Result<Response, HandlerError> {
    let mut tracks_client = state.tracks_client;
    let mut identity_client = state.identity_client;

    let requester_id = get_user_id_from_cookies(&state.access_token_decoder, &cookies);

    let req = catalog_grpc::GetFullTrackReq {
        track_id,
        requester_id,
    };
    let track = match tracks_client.get_full_track(req).await {
        Ok(v) => v.into_inner(),
        Err(_) => return Err(HandlerError::InternalError),
    };

    if track.upload_status != "uploaded" {
        if let Some(user_id) = requester_id {
            if track.uploader_id != user_id {
                return Err(HandlerError::Unauthorized);
            }
        } else {
            return Err(HandlerError::Unauthorized);
        }
    }

    let req = identity_grpc::UserId {
        user_id: track.uploader_id,
    };
    let uploader = identity_client
        .get_basic_user(req)
        .await
        .ok()
        .map(|v| BasicUserData::from(v.into_inner()));

    Ok(Json(FullTrackData::new(track, uploader)).into_response())
}

#[axum::debug_handler]
async fn request_upload_audio(
    State(mut tracks_client): State<TracksClient>,
    Path(track_id): Path<i64>,
    Json(body): Json<dto::UploadAssetReq>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::UploadAssetReq {
        track_id,
        mime_type: body.mime_type,
    };
    match tracks_client.upload_track_audio(req).await {
        Ok(res) => {
            let res = res.into_inner();

            Ok(Json(dto::UploadAssetData {
                upload_url: res.upload_url,
                asset_id: res.asset_id,
            })
            .into_response())
        }
        Err(e) => {
            if e.code().eq(&Code::AlreadyExists) {
                Err(HandlerError::Conflict)
            } else {
                Err(HandlerError::InternalError)
            }
        }
    }
}

#[axum::debug_handler]
async fn notify_upload_audio(
    State(mut tracks_client): State<TracksClient>,
    Path(track_id): Path<i64>,
    Json(body): Json<dto::NotifyUploadAssetReq>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::NotifyUploadAssetReq {
        track_id,
        asset_id: body.asset_id,
    };
    match tracks_client.notify_upload_track_audio(req).await {
        Ok(_) => Ok(StatusCode::OK.into_response()),
        Err(_) => Err(HandlerError::InternalError),
    }
}

#[axum::debug_handler]
async fn delete_track(
    State(mut tracks_client): State<TracksClient>,
    Path(track_id): Path<i64>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::TrackId { track_id };
    match tracks_client.delete_track(req).await {
        Ok(_) => Ok(StatusCode::OK.into_response()),
        Err(_) => Err(HandlerError::InternalError),
    }
}

#[axum::debug_handler]
async fn get_user_tracks(
    State(state): State<TracksState>,
    cookies: CookieManager,
    Path(user_id): Path<i64>,
    Query(query): Query<PageQuery>,
) -> Result<Response, HandlerError> {
    let mut tracks_client = state.tracks_client;
    let mut identity_client = state.identity_client;

    let requester_id = get_user_id_from_cookies(&state.access_token_decoder, &cookies);

    let req = catalog_grpc::GetUserTracksReq {
        user_id,
        last_id: query.last_id,
        limit: query.limit,
        requester_id,
    };

    let track_page = match tracks_client.get_user_tracks(req).await {
        Ok(v) => v.into_inner(),
        Err(_) => return Err(HandlerError::InternalError),
    };

    let last_id = track_page.last_id;
    let is_owner = match requester_id {
        Some(v) => v == user_id,
        None => false,
    };

    let tracks = track_page.tracks;
    let uploader = identity_client
        .get_basic_user(identity_grpc::UserId { user_id })
        .await
        .ok()
        .map(|v| BasicUserData::from(v.into_inner()));

    let tracks = tracks
        .into_iter()
        .filter_map(|track| {
            if !is_owner && track.upload_status != "uploaded" {
                return None;
            }
            Some(BasicTrackData::new(track, uploader.clone()))
        })
        .collect();

    Ok(Json(BasicTrackPage { tracks, last_id }).into_response())
}

#[axum::debug_handler]
async fn get_user_liked_tracks(
    State(state): State<TracksState>,
    cookies: CookieManager,
    Path(user_id): Path<i64>,
    Query(query): Query<PageQuery>,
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
        .get_user_liked_tracks(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();

    let last_id = liked_page.last_id;
    let tracks: Vec<_> = liked_page
        .tracks
        .into_iter()
        .filter_map(|v| v.track)
        .collect();
    let user_ids = tracks.iter().map(|v| v.uploader_id).collect();
    let users = get_basic_users(state.identity_client, user_ids).await.ok();

    let tracks = tracks
        .into_iter()
        .map(|v| {
            let uploader = users
                .as_ref()
                .and_then(|users| users.get(&v.uploader_id).cloned());
            BasicTrackData::new(v, uploader)
        })
        .collect();

    Ok(Json(BasicTrackPage { tracks, last_id }).into_response())
}

#[axum::debug_handler]
async fn search_tracks(
    State(state): State<TracksState>,
    cookies: CookieManager,
    Query(query): Query<SearchPageQuery>,
) -> Result<Response, HandlerError> {
    let Some(search_token) = query.search_token() else {
        return Ok(Json(BasicTrackPage {
            tracks: Vec::new(),
            last_id: None,
        })
        .into_response());
    };
    let mut tracks_client = state.tracks_client;
    let requester_id = get_user_id_from_cookies(&state.access_token_decoder, &cookies);

    let req = catalog_grpc::SearchReq {
        search_token: search_token.to_string(),
        limit: query.limit,
        last_id: query.last_id,
        requester_id,
    };

    let search_page = tracks_client
        .search_tracks(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();

    let last_id = search_page.last_id;
    let user_ids = search_page.tracks.iter().map(|v| v.uploader_id).collect();
    let users = get_basic_users(state.identity_client, user_ids).await.ok();

    let tracks = search_page
        .tracks
        .into_iter()
        .map(|v| {
            let uploader = users
                .as_ref()
                .and_then(|users| users.get(&v.uploader_id).cloned());
            BasicTrackData::new(v, uploader)
        })
        .collect();

    Ok(Json(BasicTrackPage { tracks, last_id }).into_response())
}

#[axum::debug_handler]
async fn get_trending_tracks(
    State(state): State<TracksState>,
    cookies: CookieManager,
    Query(LimitQuery { limit }): Query<LimitQuery>,
) -> Result<Response, HandlerError> {
    let mut tracks_client = state.tracks_client;
    let requester_id = get_user_id_from_cookies(&state.access_token_decoder, &cookies);

    let req = catalog_grpc::TrendingReq {
        limit,
        requester_id,
    };

    let tracks = tracks_client
        .get_trending_tracks(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner()
        .tracks;

    Ok(Json(to_tracks_data(tracks, state.identity_client).await).into_response())
}

#[axum::debug_handler]
async fn get_recommended_tracks(
    State(state): State<TracksState>,
    Extension(user_id): Extension<i64>,
    Query(LimitQuery { limit }): Query<LimitQuery>,
) -> Result<Response, HandlerError> {
    let mut tracks_client = state.tracks_client;
    let req = catalog_grpc::GetRecommendedTracksReq { user_id, limit };

    let tracks = tracks_client
        .get_recommended_tracks(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner()
        .tracks;

    Ok(Json(to_tracks_data(tracks, state.identity_client).await).into_response())
}

#[axum::debug_handler]
async fn toggle_track_like(
    State(mut likes_client): State<LikesClient>,
    Extension(user_id): Extension<i64>,
    Path(track_id): Path<i64>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::ToggleTrackLikeReq { track_id, user_id };

    match likes_client.toggle_track_like(req).await {
        Ok(v) => Ok(Json(LikeData::from(v.into_inner())).into_response()),
        Err(_) => Err(HandlerError::InternalError),
    }
}

#[axum::debug_handler]
async fn request_play(
    State(state): State<TracksState>,
    cookies: CookieManager,
    Path(track_id): Path<i64>,
) -> Result<Response, HandlerError> {
    let mut tracks_client = state.tracks_client;
    let requester_id = get_user_id_from_cookies(&state.access_token_decoder, &cookies);

    let req = catalog_grpc::TrackPlayReq {
        track_id,
        requester_id,
    };

    match tracks_client.request_track_play(req).await {
        Ok(res) => {
            let hls_master_url = res.into_inner().hls_master_url;
            Ok(Json(hls_master_url).into_response())
        }
        Err(_) => Err(HandlerError::InternalError),
    }
}

#[axum::debug_handler]
async fn update_track(
    State(mut tracks_client): State<TracksClient>,
    Path(track_id): Path<i64>,
    Json(body): Json<UpdateTrackReq>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::UpdateTrackReq {
        track_id,
        title: body.title,
        description: body.description,
        categories_ids: body.categories_ids,
        is_visible: body.is_visible,
    };

    if let Err(_) = tracks_client.update_track(req).await {
        return Err(HandlerError::InternalError);
    }

    Ok(StatusCode::OK.into_response())
}

#[axum::debug_handler]
async fn get_listening_history(
    State(state): State<TracksState>,
    Path(user_id): Path<i64>,
    cookies: CookieManager,
    Query(query): Query<PageQuery>,
) -> Result<Response, HandlerError> {
    let mut tracks_client = state.tracks_client;
    let identity_client = state.identity_client;
    let requester_id = get_user_id_from_cookies(&state.access_token_decoder, &cookies);

    let req = catalog_grpc::GetListeningHistoryReq {
        user_id,
        last_id: query.last_id,
        limit: query.limit,
        requester_id,
    };
    let tracks_page = tracks_client
        .get_listening_history(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();
    let tracks = tracks_page.tracks;
    let last_id = tracks_page.last_id;

    let users = get_basic_users(
        identity_client,
        tracks.iter().map(|v| v.uploader_id).collect(),
    )
    .await
    .ok();
    let tracks = tracks
        .into_iter()
        .map(|v| {
            let uploader = users
                .as_ref()
                .and_then(|users| users.get(&v.uploader_id).cloned());
            BasicTrackData::new(v, uploader)
        })
        .collect();

    Ok(Json(BasicTrackPage { tracks, last_id }).into_response())
}

#[axum::debug_handler]
async fn clear_listening_history(
    State(mut tracks_client): State<TracksClient>,
    Extension(user_id): Extension<i64>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::ClearListeningHistoryReq { user_id };

    match tracks_client.clear_listening_history(req).await {
        Ok(_) => Ok(StatusCode::OK.into_response()),
        Err(_) => Err(HandlerError::InternalError),
    }
}

pub fn create_tracks_router(
    tracks_client: TracksClient,
    likes_client: LikesClient,
    identity_client: IdentityClient,
    access_token_decoder: Arc<AccessTokenDecoder>,
) -> Router {
    Router::new()
        .route("/listening-history/{user_id}", get(get_listening_history))
        .route("/search", get(search_tracks))
        .route("/trending", get(get_trending_tracks))
        .route("/{track_id}", get(get_full_track))
        .route("/{track_id}/play", post(request_play))
        .route("/user/{user_id}", get(get_user_tracks))
        .route("/user/{user_id}/liked", get(get_user_liked_tracks))
        .merge(
            Router::new()
                .route("/recommended", get(get_recommended_tracks))
                .layer(from_fn_with_state(access_token_decoder.clone(), auth_middleware)),
        )
        .with_state(TracksState {
            tracks_client: tracks_client.clone(),
            likes_client: likes_client.clone(),
            identity_client: identity_client.clone(),
            access_token_decoder: access_token_decoder.clone(),
        })
        .merge(
            Router::new()
                .route("/{track_id}/like", patch(toggle_track_like))
                .with_state(likes_client)
                .layer(from_fn_with_state(access_token_decoder.clone(), auth_middleware)),
        )
        .merge(
            Router::new()
                .route("/", post(create_track))
                .route("/listening-history", delete(clear_listening_history))
                .merge(
                    Router::new()
                        .route(
                            "/request-upload-image/{track_id}",
                            patch(request_upload_thumbnail),
                        )
                        .route(
                            "/notify-upload-image/{track_id}",
                            patch(notify_upload_thumbnail),
                        )
                        .route(
                            "/request-upload-audio/{track_id}",
                            patch(request_upload_audio),
                        )
                        .route(
                            "/notify-upload-audio/{track_id}",
                            patch(notify_upload_audio),
                        )
                        .route("/{track_id}", delete(delete_track))
                        .route("/{track_id}", put(update_track))
                        .route("/remove-image/{track_id}", delete(remove_thumbnail))
                        .layer(from_fn_with_state(
                            tracks_client.clone(),
                            track_owner_middleware,
                        )),
                )
                .with_state(tracks_client.clone())
                .layer(from_fn_with_state(access_token_decoder, auth_middleware)),
        )
        .layer(CookieLayer::strict())
}
