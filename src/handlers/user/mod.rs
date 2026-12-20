use std::{collections::HashMap, sync::Arc};

use crate::{
    clients::{
        catalog::catalog_grpc,
        comments::{CommentsClient, comments_grpc},
        follows::{FollowsClient, follows_grpc},
        identity::{IdentityClient, identity_grpc},
        likes::LikesClient,
        playlists::PlaylistsClient,
        tracks::TracksClient,
    },
    handlers::{
        error::HandlerError,
        pagination::{LimitQuery, PageQuery},
        search::SearchPageQuery,
        user::dto::{
            BasicUserData, FollowData, FollowsCountData, FollowsPage, FullUserData, ImageTypeQuery,
            RecentUserActionsCursor, SearchUsersPage, UpdatePasswordReq, UpdateUserReq,
            UserFollowData,
        },
        utils::{
            recent_actions::{
                dto::RecentActionsPage,
                merge_recent_actions,
                sources::{
                    get_recent_playlists, get_recent_tracks, get_recent_user_comments,
                    get_recent_user_follows, get_recent_user_playlist_likes,
                    get_recent_user_track_likes,
                },
            },
            validation::validate_body,
        },
    },
    middleware::auth::{auth_middleware, get_user_id_from_cookies},
    util::access_token::AccessTokenDecoder,
};
use axum::{
    Extension, Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    middleware::from_fn_with_state,
    response::{IntoResponse, Response},
    routing::{delete, get, patch, put},
};
use axum_cookie::{CookieLayer, CookieManager};
use tonic::Code;

pub mod dto;

#[derive(Clone)]
struct UserState {
    pub access_token_decoder: Arc<AccessTokenDecoder>,
    pub identity_client: IdentityClient,
    pub follows_client: FollowsClient,
    pub tracks_client: TracksClient,
    pub playlists_client: PlaylistsClient,
    pub comments_client: CommentsClient,
    pub likes_client: LikesClient,
}

pub async fn get_basic_users(
    mut identity_client: IdentityClient,
    user_ids: Vec<i64>,
) -> Result<HashMap<i64, BasicUserData>, tonic::Status> {
    if user_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let req = identity_grpc::UserIds { user_ids };

    let users = identity_client
        .get_basic_users(req)
        .await?
        .into_inner()
        .users
        .into_iter()
        .map(|v| (v.user_id, BasicUserData::from(v)))
        .collect();

    Ok(users)
}

#[axum::debug_handler]
async fn get_user_follows_count(
    Path(user_id): Path<i64>,
    State(state): State<UserState>,
    cookies: CookieManager,
) -> Result<Response, HandlerError> {
    let requester_id = get_user_id_from_cookies(&state.access_token_decoder, &cookies);
    let mut follows_client = state.follows_client;

    let req = follows_grpc::GetFollowsCountReq {
        user_id,
        requester_id,
    };

    let follows_count = follows_client
        .get_follows_count(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();

    Ok(Json(FollowsCountData::from(follows_count)).into_response())
}

#[axum::debug_handler]
async fn get_user(
    Path(user_id): Path<i64>,
    State(state): State<UserState>,
) -> Result<Response, HandlerError> {
    let mut identity_client = state.identity_client;

    let req = identity_grpc::GetFullUserReq {
        user_id,
        with_email: false,
    };
    let user = identity_client
        .get_full_user(req)
        .await
        .map_err(|_| HandlerError::NotFound)?
        .into_inner();

    Ok(Json(FullUserData::from(user)).into_response())
}

#[axum::debug_handler]
async fn get_me(
    State(state): State<UserState>,
    Extension(user_id): Extension<i64>,
) -> Result<Response, HandlerError> {
    let mut identity_client = state.identity_client;

    let req = identity_grpc::UserId { user_id };
    let user = identity_client
        .get_basic_user(req)
        .await
        .map_err(|_| HandlerError::NotFound)?
        .into_inner();

    Ok(Json(BasicUserData::from(user)).into_response())
}

#[axum::debug_handler]
async fn get_my_full_user(
    State(state): State<UserState>,
    Extension(user_id): Extension<i64>,
) -> Result<Response, HandlerError> {
    let mut identity_client = state.identity_client;

    let req = identity_grpc::GetFullUserReq {
        user_id,
        with_email: true,
    };
    let user = identity_client
        .get_full_user(req)
        .await
        .map_err(|_| HandlerError::NotFound)?
        .into_inner();

    Ok(Json(FullUserData::from(user)).into_response())
}

#[axum::debug_handler]
async fn update_me(
    State(state): State<UserState>,
    Extension(user_id): Extension<i64>,
    Json(body): Json<UpdateUserReq>,
) -> Result<Response, HandlerError> {
    validate_body(&body)?;

    let mut identity_client = state.identity_client;

    let req = identity_grpc::UpdateUserReq {
        user_id,
        username: body.username,
        email: body.email,
        first_name: body.first_name,
        last_name: body.last_name,
        bio: body.bio,
        country: body.country,
        city: body.city,
    };
    match identity_client.update_user(req).await {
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
async fn request_upload_image(
    State(state): State<UserState>,
    Extension(user_id): Extension<i64>,
    Json(body): Json<dto::UploadImageReq>,
) -> Result<Response, HandlerError> {
    validate_body(&body)?;

    let mut identity_client = state.identity_client;

    let req = identity_grpc::UploadImageReq {
        user_id,
        mime_type: body.mime_type,
    };
    match identity_client.request_upload_image(req).await {
        Ok(res) => {
            let res = res.into_inner();

            Ok(Json(dto::UploadImageData {
                upload_url: res.upload_url,
                image_id: res.image_id,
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
async fn notify_upload_image(
    State(state): State<UserState>,
    Extension(user_id): Extension<i64>,
    Query(query): Query<ImageTypeQuery>,
    Json(body): Json<dto::NotifyUploadImageReq>,
) -> Result<Response, HandlerError> {
    let mut identity_client = state.identity_client;

    let req = identity_grpc::NotifyUploadImageReq {
        user_id,
        image_id: body.image_id,
    };
    let res = match query.image_type.as_ref() {
        "avatar" => identity_client.notify_upload_avatar(req).await,
        "banner" => identity_client.notify_upload_banner(req).await,
        _ => return Err(HandlerError::BadRequest("unknown image type".to_string())),
    };
    match res {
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
async fn remove_image(
    State(state): State<UserState>,
    Extension(user_id): Extension<i64>,
    Query(query): Query<ImageTypeQuery>,
) -> Result<Response, HandlerError> {
    let mut identity_client = state.identity_client;

    let req = identity_grpc::RemoveImageReq { user_id };

    let res = match query.image_type.as_ref() {
        "avatar" => identity_client.remove_avatar(req).await,
        "banner" => identity_client.remove_banner(req).await,
        _ => return Err(HandlerError::BadRequest("unknown image type".to_string())),
    };
    match res {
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
async fn toggle_follow(
    State(state): State<UserState>,
    Extension(follower_id): Extension<i64>,
    Path(followee_id): Path<i64>,
) -> Result<Response, HandlerError> {
    if followee_id == follower_id {
        return Err(HandlerError::BadRequest("can't follow yourself".to_string()));
    }

    let followees = get_basic_users(state.identity_client, vec![followee_id])
        .await
        .map_err(|_| HandlerError::InternalError)?;
    if !followees.contains_key(&followee_id) {
        return Err(HandlerError::NotFound);
    }

    let req = follows_grpc::ToggleFollowReq {
        followee_id,
        follower_id,
    };
    let mut follows_client = state.follows_client;

    match follows_client.toggle_follow(req).await {
        Ok(v) => Ok(Json(UserFollowData::from(v.into_inner())).into_response()),
        Err(_) => Err(HandlerError::InternalError),
    }
}

async fn to_follows_data(
    follows: Vec<follows_grpc::FollowData>,
    identity_client: IdentityClient,
) -> Result<Vec<FollowData>, tonic::Status> {
    let user_ids = follows.iter().map(|v| v.user_id).collect();
    let mut users = get_basic_users(identity_client, user_ids).await?;

    let follows = follows
        .into_iter()
        .filter_map(|f| {
            let user = users.remove(&f.user_id)?;
            Some(FollowData::new(f, user))
        })
        .collect();

    Ok(follows)
}

#[axum::debug_handler]
async fn get_user_followings(
    State(state): State<UserState>,
    Path(user_id): Path<i64>,
    Query(query): Query<PageQuery>,
    cookies: CookieManager,
) -> Result<Response, HandlerError> {
    let requester_id = get_user_id_from_cookies(&state.access_token_decoder, &cookies);
    let mut follows_client = state.follows_client;

    let req = follows_grpc::GetFollowsReq {
        user_id,
        last_id: query.last_id,
        limit: query.limit,
        requester_id,
    };

    let follows_page = follows_client
        .get_followings(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();

    let last_id = follows_page.last_id;
    let follows = to_follows_data(follows_page.follows, state.identity_client)
        .await
        .map_err(|_| HandlerError::InternalError)?;

    Ok(Json(FollowsPage { follows, last_id }).into_response())
}

#[axum::debug_handler]
async fn get_user_followers(
    State(state): State<UserState>,
    Path(user_id): Path<i64>,
    Query(query): Query<PageQuery>,
    cookies: CookieManager,
) -> Result<Response, HandlerError> {
    let requester_id = get_user_id_from_cookies(&state.access_token_decoder, &cookies);
    let mut follows_client = state.follows_client;

    let req = follows_grpc::GetFollowsReq {
        user_id,
        last_id: query.last_id,
        limit: query.limit,
        requester_id,
    };

    let follows_page = follows_client
        .get_followers(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();

    let last_id = follows_page.last_id;
    let follows = to_follows_data(follows_page.follows, state.identity_client)
        .await
        .map_err(|_| HandlerError::InternalError)?;

    Ok(Json(FollowsPage { follows, last_id }).into_response())
}

async fn get_follows_counts(
    mut follows_client: FollowsClient,
    user_ids: Vec<i64>,
    requester_id: Option<i64>,
) -> HashMap<i64, FollowsCountData> {
    if user_ids.is_empty() {
        return HashMap::new();
    }
    let req = follows_grpc::GetFollowsCountsReq {
        user_ids,
        requester_id,
    };

    let Ok(follows_counts) = follows_client.get_follows_counts(req).await else {
        return HashMap::new();
    };

    follows_counts
        .into_inner()
        .users
        .into_iter()
        .filter_map(|v| Some((v.user_id, FollowsCountData::from(v.follows_count?))))
        .collect()
}

#[axum::debug_handler]
async fn search_users(
    State(state): State<UserState>,
    Query(query): Query<SearchPageQuery>,
    cookies: CookieManager,
) -> Result<Response, HandlerError> {
    let Some(search_token) = query.search_token() else {
        return Ok(Json(SearchUsersPage {
            users: Vec::new(),
            last_id: None,
        })
        .into_response());
    };
    let mut identity_client = state.identity_client;
    let requester_id = get_user_id_from_cookies(&state.access_token_decoder, &cookies);

    let req = identity_grpc::SearchUsersReq {
        search_token: search_token.to_string(),
        limit: query.limit,
        last_id: query.last_id,
    };

    let search_page = identity_client
        .search_users(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner();

    let last_id = search_page.last_id;
    let user_ids = search_page.users.iter().map(|v| v.user_id).collect();
    let mut follows_counts = get_follows_counts(state.follows_client, user_ids, requester_id).await;

    let users = search_page
        .users
        .into_iter()
        .map(|user| FollowData {
            follows_count: follows_counts.remove(&user.user_id),
            user: BasicUserData::from(user),
        })
        .collect();

    Ok(Json(SearchUsersPage { users, last_id }).into_response())
}

#[axum::debug_handler]
async fn get_trending_users(
    State(state): State<UserState>,
    Query(LimitQuery { limit }): Query<LimitQuery>,
    cookies: CookieManager,
) -> Result<Response, HandlerError> {
    let mut follows_client = state.follows_client;
    let requester_id = get_user_id_from_cookies(&state.access_token_decoder, &cookies);

    let req = follows_grpc::GetTrendingUsersReq {
        limit,
        requester_id,
    };

    let trending_users = follows_client
        .get_trending_users(req)
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner()
        .users;

    let user_ids = trending_users.iter().map(|v| v.user_id).collect();
    let mut users = get_basic_users(state.identity_client, user_ids)
        .await
        .map_err(|_| HandlerError::InternalError)?;

    let users: Vec<FollowData> = trending_users
        .into_iter()
        .filter_map(|v| {
            Some(FollowData {
                user: users.remove(&v.user_id)?,
                follows_count: v.follows_count.map(FollowsCountData::from),
            })
        })
        .collect();

    Ok(Json(users).into_response())
}

#[axum::debug_handler]
async fn delete_me(
    State(state): State<UserState>,
    Extension(user_id): Extension<i64>,
) -> Result<Response, HandlerError> {
    let mut identity_client = state.identity_client;
    let req = identity_grpc::UserId { user_id };

    identity_client
        .delete_user(req)
        .await
        .map_err(|_| HandlerError::InternalError)?;

    Ok(StatusCode::OK.into_response())
}

#[axum::debug_handler]
async fn update_password(
    State(state): State<UserState>,
    Extension(user_id): Extension<i64>,
    Json(body): Json<UpdatePasswordReq>,
) -> Result<Response, HandlerError> {
    validate_body(&body)?;

    let mut identity_client = state.identity_client;

    let req = identity_grpc::UpdatePasswordReq {
        user_id,
        old_password: body.old_password,
        new_password: body.new_password,
    };

    if let Err(e) = identity_client.update_password(req).await {
        if e.code() == Code::InvalidArgument {
            return Err(HandlerError::BadRequest(
                "failed to handle password".to_string(),
            ));
        } else {
            return Err(HandlerError::InternalError);
        }
    }

    Ok(StatusCode::OK.into_response())
}

#[axum::debug_handler]
async fn get_recent_user_actions(
    State(state): State<UserState>,
    cookies: CookieManager,
    Path(user_id): Path<i64>,
    Query(LimitQuery { limit }): Query<LimitQuery>,
    Query(mut cursor): Query<RecentUserActionsCursor>,
) -> Result<Response, HandlerError> {
    let requester_id = get_user_id_from_cookies(&state.access_token_decoder, &cookies);
    let identity_client = state.identity_client;

    let user = get_basic_users(identity_client.clone(), vec![user_id])
        .await
        .ok()
        .and_then(|mut users| users.remove(&user_id));

    let recent_req = |last_id| catalog_grpc::RecentActionsReq {
        user_ids: vec![user_id],
        last_id,
        limit,
        requester_id,
    };
    let liked_req = |last_id| catalog_grpc::GetUserLikedReq {
        user_id,
        last_id,
        limit,
        requester_id,
    };
    let comments_req = comments_grpc::GetUserCommentsReq {
        user_id,
        last_id: cursor.last_comments_id,
        limit,
        requester_id,
    };
    let follows_req = follows_grpc::GetFollowsReq {
        user_id,
        last_id: cursor.last_follows_id,
        limit,
        requester_id,
    };

    let (tracks, playlists, comments, track_likes, playlist_likes, follows) = tokio::join!(
        get_recent_tracks(
            state.tracks_client.clone(),
            recent_req(cursor.last_tracks_id),
            user.clone(),
        ),
        get_recent_playlists(
            state.playlists_client,
            recent_req(cursor.last_playlists_id),
            user.clone(),
        ),
        get_recent_user_comments(
            state.comments_client,
            state.tracks_client,
            comments_req,
            user,
        ),
        get_recent_user_track_likes(
            state.likes_client.clone(),
            identity_client.clone(),
            liked_req(cursor.last_track_likes_id),
        ),
        get_recent_user_playlist_likes(
            state.likes_client,
            identity_client.clone(),
            liked_req(cursor.last_playlist_likes_id),
        ),
        get_recent_user_follows(state.follows_client, identity_client, follows_req),
    );

    let merged = merge_recent_actions(
        vec![
            (&mut cursor.last_tracks_id, tracks),
            (&mut cursor.last_playlists_id, playlists),
            (&mut cursor.last_comments_id, comments),
            (&mut cursor.last_track_likes_id, track_likes),
            (&mut cursor.last_playlist_likes_id, playlist_likes),
            (&mut cursor.last_follows_id, follows),
        ],
        limit,
    )?;

    Ok(Json(RecentActionsPage {
        actions: merged.actions,
        cursor: (!merged.is_ended).then_some(cursor),
    })
    .into_response())
}

pub fn create_user_router(
    access_token_decoder: Arc<AccessTokenDecoder>,
    identity_client: IdentityClient,
    follows_client: FollowsClient,
    tracks_client: TracksClient,
    playlists_client: PlaylistsClient,
    comments_client: CommentsClient,
    likes_client: LikesClient,
) -> Router {
    Router::new()
        .route("/search", get(search_users))
        .route("/trending", get(get_trending_users))
        .route("/{user_id}", get(get_user))
        .route("/{user_id}/recent", get(get_recent_user_actions))
        .route("/{user_id}/followings", get(get_user_followings))
        .route("/{user_id}/followers", get(get_user_followers))
        .route("/{user_id}/follows-count", get(get_user_follows_count))
        .merge(
            Router::new()
                .route("/me", get(get_me))
                .route("/me", put(update_me))
                .route("/me", delete(delete_me))
                .route("/me/full", get(get_my_full_user))
                .route("/me/password", put(update_password))
                .route("/request-upload-image", patch(request_upload_image))
                .route("/notify-upload-image", patch(notify_upload_image))
                .route("/remove-image", delete(remove_image))
                .route("/{user_id}/follow", patch(toggle_follow))
                .layer(from_fn_with_state(access_token_decoder.clone(), auth_middleware)),
        )
        .with_state(UserState {
            access_token_decoder,
            identity_client,
            follows_client,
            tracks_client,
            playlists_client,
            comments_client,
            likes_client,
        })
        .layer(CookieLayer::strict())
}
