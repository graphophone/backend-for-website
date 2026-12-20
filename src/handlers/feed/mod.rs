use std::sync::Arc;

use axum::{
    Extension, Json, Router,
    extract::{Query, State},
    middleware::from_fn_with_state,
    response::{IntoResponse, Response},
    routing::get,
};
use axum_cookie::CookieLayer;

use crate::{
    clients::{
        catalog::catalog_grpc,
        follows::{FollowsClient, follows_grpc},
        identity::IdentityClient,
        playlists::PlaylistsClient,
        tracks::TracksClient,
    },
    handlers::{
        error::HandlerError,
        feed::dto::FeedCursor,
        pagination::LimitQuery,
        utils::recent_actions::{
            dto::RecentActionsPage,
            merge_recent_actions, set_actions_users,
            sources::{get_recent_followings_follows, get_recent_playlists, get_recent_tracks},
        },
    },
    middleware::auth::auth_middleware,
    util::access_token::AccessTokenDecoder,
};

pub mod dto;

#[derive(Clone)]
struct FeedState {
    pub identity_client: IdentityClient,
    pub follows_client: FollowsClient,
    pub tracks_client: TracksClient,
    pub playlists_client: PlaylistsClient,
}

#[axum::debug_handler]
async fn get_feed(
    State(state): State<FeedState>,
    Extension(user_id): Extension<i64>,
    Query(LimitQuery { limit }): Query<LimitQuery>,
    Query(mut cursor): Query<FeedCursor>,
) -> Result<Response, HandlerError> {
    let mut follows_client = state.follows_client;
    let identity_client = state.identity_client;

    let followings_ids = follows_client
        .get_followings_ids(follows_grpc::GetFollowingsIdsReq { user_id })
        .await
        .map_err(|_| HandlerError::InternalError)?
        .into_inner()
        .user_ids;

    let recent_req = |last_id| catalog_grpc::RecentActionsReq {
        user_ids: followings_ids.clone(),
        last_id,
        limit,
        requester_id: Some(user_id),
    };
    let follows_req = follows_grpc::GetFollowsReq {
        user_id,
        last_id: cursor.last_follows_id,
        limit,
        requester_id: Some(user_id),
    };

    let (tracks, playlists, follows) = tokio::join!(
        get_recent_tracks(state.tracks_client, recent_req(cursor.last_tracks_id), None),
        get_recent_playlists(
            state.playlists_client,
            recent_req(cursor.last_playlists_id),
            None,
        ),
        get_recent_followings_follows(follows_client, identity_client.clone(), follows_req),
    );

    let mut merged = merge_recent_actions(
        vec![
            (&mut cursor.last_tracks_id, tracks),
            (&mut cursor.last_playlists_id, playlists),
            (&mut cursor.last_follows_id, follows),
        ],
        limit,
    )?;
    set_actions_users(identity_client, &mut merged.actions).await;

    Ok(Json(RecentActionsPage {
        actions: merged.actions,
        cursor: (!merged.is_ended).then_some(cursor),
    })
    .into_response())
}

pub fn create_feed_router(
    access_token_decoder: Arc<AccessTokenDecoder>,
    identity_client: IdentityClient,
    follows_client: FollowsClient,
    tracks_client: TracksClient,
    playlists_client: PlaylistsClient,
) -> Router {
    Router::new()
        .route("/", get(get_feed))
        .layer(from_fn_with_state(access_token_decoder, auth_middleware))
        .with_state(FeedState {
            identity_client,
            follows_client,
            tracks_client,
            playlists_client,
        })
        .layer(CookieLayer::strict())
}
