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
        music::MusicClient,
    },
    handlers::{
        error::HandlerError,
        music::dto::{
            BasicMusicData, BasicMusicPage, CreateMusicReq, FullMusicData, MusicLikeData,
            UpdateMusicReq, UserMusicPageQuery,
        },
        user::dto::BasicUserData,
    },
    middleware::{
        auth::{auth_middleware, get_user_id_from_cookies},
        owner::music_owner_middleware,
    },
};

pub mod dto;

#[derive(Clone)]
struct MusicState {
    pub music_client: MusicClient,
    pub identity_client: IdentityClient,
    pub auth_client: AuthClient,
}

async fn create_music(
    State(mut music_client): State<MusicClient>,
    Extension(user_id): Extension<i64>,
    Json(body): Json<CreateMusicReq>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::CreateMusicReq {
        title: body.title,
        description: body.description,
        uploader_id: user_id,
        categories_ids: body.categories_ids,
    };
    let music_id = match music_client.create_music(req).await {
        Ok(v) => v.into_inner().music_id,
        Err(_) => return Err(HandlerError::InternalError),
    };
    Ok(Json(music_id).into_response())
}

#[axum::debug_handler]
async fn request_upload_thumbnail(
    State(mut music_client): State<MusicClient>,
    Path(music_id): Path<i64>,
    Json(body): Json<dto::UploadAssetReq>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::UploadAssetReq {
        music_id,
        mime_type: body.mime_type,
    };
    match music_client.upload_thumbnail(req).await {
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
    State(mut music_client): State<MusicClient>,
    Path(music_id): Path<i64>,
    Json(body): Json<dto::NotifyUploadAssetReq>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::NotifyUploadAssetReq {
        music_id,
        asset_id: body.asset_id,
    };
    match music_client.notify_upload_thumbnail(req).await {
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
    State(mut music_client): State<MusicClient>,
    Path(music_id): Path<i64>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::RemoveThumbnailReq { music_id };
    match music_client.remove_thumbnail(req).await {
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

async fn get_full_music(
    State(state): State<MusicState>,
    cookies: CookieManager,
    Path(music_id): Path<i64>,
) -> Result<Response, HandlerError> {
    let auth_client = state.auth_client;
    let mut music_client = state.music_client;
    let mut identity_client = state.identity_client;

    let requester_id = get_user_id_from_cookies(auth_client, cookies).await;

    let req = catalog_grpc::GetFullMusicReq {
        music_id,
        requester_id,
    };
    let music = match music_client.get_full_music(req).await {
        Ok(v) => v.into_inner(),
        Err(_) => return Err(HandlerError::InternalError),
    };

    if music.upload_status != "uploaded" {
        if let Some(user_id) = requester_id {
            if music.uploader_id != user_id {
                return Err(HandlerError::Unauthorized);
            }
        } else {
            return Err(HandlerError::Unauthorized);
        }
    }

    let req = identity_grpc::UserId {
        user_id: music.uploader_id,
    };
    let uploader = identity_client
        .get_basic_user(req)
        .await
        .ok()
        .map(|v| BasicUserData::from(v.into_inner()));

    Ok(Json(FullMusicData::new(music, uploader)).into_response())
}

#[axum::debug_handler]
async fn request_upload_audio(
    State(mut music_client): State<MusicClient>,
    Path(music_id): Path<i64>,
    Json(body): Json<dto::UploadAssetReq>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::UploadAssetReq {
        music_id,
        mime_type: body.mime_type,
    };
    match music_client.upload_music_audio(req).await {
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
    State(mut music_client): State<MusicClient>,
    Path(music_id): Path<i64>,
    Json(body): Json<dto::NotifyUploadAssetReq>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::NotifyUploadAssetReq {
        music_id,
        asset_id: body.asset_id,
    };
    match music_client.notify_upload_music_audio(req).await {
        Ok(_) => Ok(StatusCode::OK.into_response()),
        Err(_) => Err(HandlerError::InternalError),
    }
}

#[axum::debug_handler]
async fn delete_music(
    State(mut music_client): State<MusicClient>,
    Path(music_id): Path<i64>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::MusicId { music_id };
    match music_client.delete_music(req).await {
        Ok(_) => Ok(StatusCode::OK.into_response()),
        Err(_) => Err(HandlerError::InternalError),
    }
}

#[axum::debug_handler]
async fn get_user_music(
    State(state): State<MusicState>,
    cookies: CookieManager,
    Path(user_id): Path<i64>,
    Query(query): Query<UserMusicPageQuery>,
) -> Result<Response, HandlerError> {
    let auth_client = state.auth_client;
    let mut music_client = state.music_client;

    let requester_id = get_user_id_from_cookies(auth_client, cookies).await;

    let req = catalog_grpc::GetUserMusicReq {
        user_id,
        page_number: query.page_number,
        requester_id,
    };

    let music_page = match music_client.get_user_music(req).await {
        Ok(v) => v.into_inner(),
        Err(_) => return Err(HandlerError::InternalError),
    };

    let is_owner = match requester_id {
        Some(v) => v == user_id,
        None => false,
    };
    let music = music_page
        .music
        .into_iter()
        .filter(|v| is_owner || v.upload_status == "uploaded")
        // TODO: fetch the uploader from identity instead of sending None
        .map(|v| BasicMusicData::new(v, None))
        .collect();

    Ok(Json(BasicMusicPage {
        music,
        total_pages: music_page.total_pages,
    })
    .into_response())
}

#[axum::debug_handler]
async fn toggle_music_like(
    State(mut likes_client): State<LikesClient>,
    Extension(user_id): Extension<i64>,
    Path(music_id): Path<i64>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::ToggleMusicLikeReq { music_id, user_id };

    match likes_client.toggle_music_like(req).await {
        Ok(v) => Ok(Json(MusicLikeData::from(v.into_inner())).into_response()),
        Err(_) => Err(HandlerError::InternalError),
    }
}

#[axum::debug_handler]
async fn request_play(
    State(mut music_client): State<MusicClient>,
    Path(music_id): Path<i64>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::MusicId { music_id };

    match music_client.request_music_play(req).await {
        Ok(res) => {
            let hls_master_url = res.into_inner().hls_master_url;
            Ok(Json(hls_master_url).into_response())
        }
        Err(_) => Err(HandlerError::InternalError),
    }
}

#[axum::debug_handler]
async fn update_music(
    State(mut music_client): State<MusicClient>,
    Path(music_id): Path<i64>,
    Json(body): Json<UpdateMusicReq>,
) -> Result<Response, HandlerError> {
    let req = catalog_grpc::UpdateMusicReq {
        music_id,
        title: body.title,
        description: body.description,
        categories_ids: body.categories_ids,
    };

    if let Err(_) = music_client.update_music(req).await {
        return Err(HandlerError::InternalError);
    }

    Ok(StatusCode::OK.into_response())
}

pub fn create_music_router(
    music_client: MusicClient,
    likes_client: LikesClient,
    identity_client: IdentityClient,
    auth_client: AuthClient,
) -> Router {
    Router::new()
        .route("/{music_id}", get(get_full_music))
        .route("/user/{user_id}", get(get_user_music))
        .with_state(MusicState {
            music_client: music_client.clone(),
            identity_client: identity_client.clone(),
            auth_client: auth_client.clone(),
        })
        .merge(
            Router::new()
                .route("/{music_id}/play", post(request_play))
                .with_state(music_client.clone()),
        )
        .merge(
            Router::new()
                .route("/{music_id}/like", patch(toggle_music_like))
                .with_state(likes_client)
                .layer(from_fn_with_state(auth_client.clone(), auth_middleware)),
        )
        .merge(
            Router::new()
                .route("/", post(create_music))
                .merge(
                    Router::new()
                        .route(
                            "/request-upload-image/{music_id}",
                            patch(request_upload_thumbnail),
                        )
                        .route(
                            "/notify-upload-image/{music_id}",
                            patch(notify_upload_thumbnail),
                        )
                        .route(
                            "/request-upload-audio/{music_id}",
                            patch(request_upload_audio),
                        )
                        .route(
                            "/notify-upload-audio/{music_id}",
                            patch(notify_upload_audio),
                        )
                        .route("/{music_id}", delete(delete_music))
                        .route("/{music_id}", put(update_music))
                        .route("/remove-image/{music_id}", delete(remove_thumbnail))
                        .layer(from_fn_with_state(
                            music_client.clone(),
                            music_owner_middleware,
                        )),
                )
                .with_state(music_client.clone())
                .layer(from_fn_with_state(auth_client, auth_middleware)),
        )
        .layer(CookieLayer::strict())
}
