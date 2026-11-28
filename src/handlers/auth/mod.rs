use std::sync::Arc;
use axum::{Json, Router, extract::State, http::StatusCode, response::{IntoResponse, Response}, routing::{delete, patch, post}};
use axum_cookie::{CookieLayer, CookieManager};
use tonic::Code;
use validator::Validate;
use crate::{clients::{auth::{AuthClient, auth_grpc}, identity::{IdentityClient, identity_grpc}}, config::AuthConfig, handlers::error::HandlerError, util::cookie::{add_token_cookies, extract_refresh_token, remove_token_cookies}};

mod dto;

#[derive(Clone)]
struct AuthState {
    pub identity_client: IdentityClient,
    pub auth_client: AuthClient,
    pub auth_conf: Arc<AuthConfig>,
}

#[axum::debug_handler]
async fn login(
    cookies: CookieManager,
    State(state): State<AuthState>,
    Json(body): Json<dto::LoginReq>,
) -> Result<Response, HandlerError> {
    let mut identity_client = state.identity_client;
    let mut auth_client = state.auth_client;
    
    let req = identity_grpc::VerifyPasswordReq {
        username: body.username,
        password: body.password,
    };

    let user_id = match identity_client.verify_password(req).await {
        Ok(v) => v.into_inner().user_id,
        Err(_) => return Err(HandlerError::Unauthorized),
    };

    let req = auth_grpc::UserId { user_id };
    match auth_client.login(req).await {
        Ok(res) => {
            let tokens = res.into_inner();
            add_token_cookies(
                &cookies,
                (tokens.access_token, tokens.refresh_token),
                &state.auth_conf,
            );
            Ok(StatusCode::OK.into_response())
        },
        Err(_) => Err(HandlerError::InternalError),
    }
}

#[axum::debug_handler]
async fn sign_up(
    cookies: CookieManager,
    State(state): State<AuthState>,
    Json(body): Json<dto::SignUpReq>,
) -> Result<Response, HandlerError> {
    let mut identity_client = state.identity_client;
    let mut auth_client = state.auth_client;

    if let Err(e) = body.validate() {
        let desc = e.field_errors()
            .into_iter()
            .next()
            .unwrap().1
            .into_iter()
            .next()
            .unwrap()
            .to_string();
        return Err(HandlerError::BadRequest(desc));
    }

    let req = identity_grpc::CreateUserReq {
        username: body.username,
        email: body.email,
        password: body.password,
        first_name: body.first_name,
        last_name: body.last_name,
    };

    let user_id = match identity_client.create_user(req).await {
        Ok(v) => v.into_inner().user_id,
        Err(e) => {
            if e.code().eq(&Code::AlreadyExists) {
                return Err(HandlerError::Conflict);
            }
            return Err(HandlerError::InternalError);
        },
    };

    let req = auth_grpc::UserId { user_id };
    match auth_client.login(req).await {
        Ok(res) => {
            let tokens = res.into_inner();
            add_token_cookies(
                &cookies,
                (tokens.access_token, tokens.refresh_token),
                &state.auth_conf,
            );
            Ok(StatusCode::OK.into_response())
        },
        Err(_) => Ok(StatusCode::CREATED.into_response()),
    }
}

async fn logout(
    cookies: CookieManager,
    State(state): State<AuthState>,
) -> Result<Response, HandlerError> {
    let mut auth_client = state.auth_client;

    let refresh_token = match extract_refresh_token(&cookies) {
        Ok(v) => v,
        Err(_) => return Err(HandlerError::Unauthorized),
    };

    let req = auth_grpc::RefreshToken {
        refresh_token,
    };
    match auth_client.logout(req).await {
        Ok(_) => {
            remove_token_cookies(&cookies);
            Ok(StatusCode::OK.into_response())
        },
        Err(_) => Err(HandlerError::InternalError),
    }
}

async fn refresh(
    cookies: CookieManager,
    State(state): State<AuthState>,
) -> Result<Response, HandlerError> {
    let mut auth_client = state.auth_client;

    let refresh_token = match extract_refresh_token(&cookies) {
        Ok(v) => v,
        Err(_) => return Err(HandlerError::Unauthorized),
    };

    let req = auth_grpc::RefreshToken {
        refresh_token,
    };
    match auth_client.refresh_tokens(req).await {
        Ok(res) => {
            let tokens = res.into_inner();
            add_token_cookies(
                &cookies,
                (tokens.access_token, tokens.refresh_token),
                &state.auth_conf,
            );
            Ok(StatusCode::OK.into_response())
        },
        Err(_) => Err(HandlerError::Unauthorized),
    }
}

pub fn create_auth_router(
    identity_client: IdentityClient,
    auth_client: AuthClient,
    auth_conf: Arc<AuthConfig>,
) -> Router {
    Router::new()
        .route("/login", post(login))
        .route("/sign-up", post(sign_up))
        .route("/logout", delete(logout))
        .route("/refresh", patch(refresh))
        .with_state(AuthState { identity_client, auth_client, auth_conf })
        .layer(CookieLayer::strict())
}
