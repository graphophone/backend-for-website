use std::sync::Arc;

use crate::{
    clients::{
        auth::AuthClient, categories::CategoriesClient, channel::BalancedChannel,
        comments::CommentsClient, follows::FollowsClient, identity::IdentityClient,
        likes::LikesClient, notifications::NotificationsClient, playlists::PlaylistsClient,
        tracks::TracksClient,
    },
    handlers::{
        auth::create_auth_router, categories::create_categories_router,
        comments::create_comments_router, feed::create_feed_router,
        notifications::create_notifications_router, playlists::create_playlists_router,
        tracks::create_tracks_router, user::create_user_router,
    },
    util::access_token::AccessTokenDecoder,
};
use anyhow::Result;
use axum::{
    Router,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use tokio::net::TcpListener;
use tower_http::{cors::CorsLayer, trace::TraceLayer};

mod clients;
pub mod config;
mod handlers;
mod middleware;
mod util;

pub async fn run(conf: config::Config) -> Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(if cfg!(debug_assertions) {
            tracing::Level::DEBUG
        } else {
            tracing::Level::INFO
        })
        .init();

    let auth_channel = BalancedChannel::build("auth", &conf.services.auth)?;
    let identity_channel = BalancedChannel::build("identity", &conf.services.identity)?;
    let catalog_channel = BalancedChannel::build("catalog", &conf.services.catalog)?;
    let follows_channel = BalancedChannel::build("follows", &conf.services.follows)?;
    let comments_channel = BalancedChannel::build("comments", &conf.services.comments)?;
    let notifications_channel =
        BalancedChannel::build("notifications", &conf.services.notifications)?;

    let auth_client = AuthClient::new(auth_channel);
    let identity_client = IdentityClient::new(identity_channel);
    let categories_client = CategoriesClient::new(catalog_channel.clone());
    let tracks_client = TracksClient::new(catalog_channel.clone());
    let likes_client = LikesClient::new(catalog_channel.clone());
    let playlists_client = PlaylistsClient::new(catalog_channel);
    let follows_client = FollowsClient::new(follows_channel);
    let comments_client = CommentsClient::new(comments_channel);
    let notifications_client = NotificationsClient::new(notifications_channel);

    let access_token_decoder = Arc::new(AccessTokenDecoder::new(&conf.auth.jwt_secret));
    let auth_conf = Arc::new(conf.auth);

    let router = Router::new()
        .nest(
            "/auth",
            create_auth_router(
                identity_client.clone(),
                auth_client,
                Arc::clone(&auth_conf),
            ),
        )
        .nest(
            "/users",
            create_user_router(
                Arc::clone(&access_token_decoder),
                identity_client.clone(),
                follows_client.clone(),
                tracks_client.clone(),
                playlists_client.clone(),
                comments_client.clone(),
                likes_client.clone(),
            ),
        )
        .nest(
            "/feed",
            create_feed_router(
                Arc::clone(&access_token_decoder),
                identity_client.clone(),
                follows_client,
                tracks_client.clone(),
                playlists_client.clone(),
            ),
        )
        .nest("/categories", create_categories_router(categories_client))
        .nest(
            "/tracks",
            create_tracks_router(
                tracks_client.clone(),
                likes_client.clone(),
                identity_client.clone(),
                Arc::clone(&access_token_decoder),
            ),
        )
        .nest(
            "/comments",
            create_comments_router(
                comments_client,
                Arc::clone(&access_token_decoder),
                identity_client.clone(),
                tracks_client.clone(),
            ),
        )
        .nest(
            "/notifications",
            create_notifications_router(
                Arc::clone(&access_token_decoder),
                notifications_client,
                identity_client.clone(),
                tracks_client.clone(),
                playlists_client.clone(),
            ),
        )
        .nest(
            "/playlists",
            create_playlists_router(
                playlists_client,
                likes_client,
                identity_client.clone(),
                access_token_decoder,
            ),
        )
        .route(
            "/health",
            get(async || -> Response { StatusCode::OK.into_response() }),
        )
        .layer(CorsLayer::very_permissive())
        .layer(TraceLayer::new_for_http());

    let listener = TcpListener::bind("0.0.0.0:8080").await?;

    println!("backend for frontend started");
    axum::serve(listener, router)
        .await
        .map_err(anyhow::Error::from)
}
