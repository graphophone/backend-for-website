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
        auth::AuthClient,
        catalog::catalog_grpc,
        identity::{IdentityClient, identity_grpc},
        likes::LikesClient,
        tracks::TracksClient,
    },
    handlers::{
        error::HandlerError,
        tracks::dto::{
            BasicTrackData, BasicTrackPage, CreateTrackReq, FullTrackData, TrackLikeData,
            UpdateTrackReq, UserTrackPageQuery,
        },
        user::dto::BasicUserData,
    },
    middleware::{
        auth::{auth_middleware, get_user_id_from_cookies},
        owner::track_owner_middleware,
    },
};

pub mod dto;

#[derive(Clone)]
struct TracksState {
    pub tracks_client: TracksClient,
    pub identity_client: IdentityClient,
    pub auth_client: AuthClient,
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
    let auth_client = state.auth_client;
    let mut tracks_client = state.tracks_client;
    let mut identity_client = state.identity_client;

    let requester_id = get_user_id_from_cookies(auth_client, cookies).await;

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
    Query(query): Query<UserTrackPageQuery>,
) -> Result<Response, HandlerError> {
    let auth_client = state.auth_client;
    let mut tracks_client = state.tracks_client;

    let requester_id = get_user_id_from_cookies(auth_client, cookies).await;

    let req = catalog_grpc::GetUserTracksReq {
        user_id,
        page_number: query.page_number,
        requester_id,
    };

    let track_page = match tracks_client.get_user_tracks(req).await {
        Ok(v) => v.into_inner(),
        Err(_) => return Err(HandlerError::InternalError),
    };

    let is_owner = match requester_id {
        Some(v) => v == user_id,
        None => false,
    };
    let tracks = track_page
        .tracks
        .into_iter()
        .filter(|v| is_owner || v.upload_status == "uploaded")
        // TODO: fetch the uploader from identity instead of sending None
        .map(|v| BasicTrackData::new(v, None))
        .collect();

    Ok(Json(BasicTrackPage {
        tracks,
        total_pages: track_page.total_pages,
    })
    .into_response())
}

#[axum::debug_handler]
async fn toggle_track_like(
    State(mut likes_client): State<LikesClient>,
    Extension(user_id): Extension<i64>,
    Path(track_id): Path<i64>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::ToggleTrackLikeReq { track_id, user_id };

    match likes_client.toggle_track_like(req).await {
        Ok(v) => Ok(Json(TrackLikeData::from(v.into_inner())).into_response()),
        Err(_) => Err(HandlerError::InternalError),
    }
}

#[axum::debug_handler]
async fn request_play(
    State(mut tracks_client): State<TracksClient>,
    Path(track_id): Path<i64>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::TrackId { track_id };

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
    };

    if let Err(_) = tracks_client.update_track(req).await {
        return Err(HandlerError::InternalError);
    }

    Ok(StatusCode::OK.into_response())
}

pub fn create_tracks_router(
    tracks_client: TracksClient,
    likes_client: LikesClient,
    identity_client: IdentityClient,
    auth_client: AuthClient,
) -> Router {
    Router::new()
        .route("/{track_id}", get(get_full_track))
        .route("/user/{user_id}", get(get_user_tracks))
        .with_state(TracksState {
            tracks_client: tracks_client.clone(),
            identity_client: identity_client.clone(),
            auth_client: auth_client.clone(),
        })
        .merge(
            Router::new()
                .route("/{track_id}/play", post(request_play))
                .with_state(tracks_client.clone()),
        )
        .merge(
            Router::new()
                .route("/{track_id}/like", patch(toggle_track_like))
                .with_state(likes_client)
                .layer(from_fn_with_state(auth_client.clone(), auth_middleware)),
        )
        .merge(
            Router::new()
                .route("/", post(create_track))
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
                .layer(from_fn_with_state(auth_client, auth_middleware)),
        )
        .layer(CookieLayer::strict())
}
