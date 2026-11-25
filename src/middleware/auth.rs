use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use axum_cookie::CookieManager;

use crate::{
    clients::auth::{self, AuthClient},
    handlers::error::HandlerError,
    util::cookie::extract_access_token,
};

pub async fn get_user_id_from_cookies(
    mut auth_client: AuthClient,
    cookies: CookieManager,
) -> Option<i64> {
    let access_token = match extract_access_token(&cookies) {
        Ok(v) => v,
        Err(_) => return None,
    };

    let extract_req = auth::auth_grpc::AccessToken { access_token };
    let claims = match auth_client.extract_user_id(extract_req).await {
        Ok(v) => v.into_inner(),
        Err(_) => return None,
    };

    Some(claims.user_id)
}

pub async fn auth_middleware(
    State(auth_client): State<AuthClient>,
    cookies: CookieManager,
    mut req: Request,
    next: Next,
) -> Result<Response, HandlerError> {
    let user_id = match get_user_id_from_cookies(auth_client, cookies).await {
        Some(v) => v,
        None => return Err(HandlerError::Unauthorized),
    };

    req.extensions_mut().insert(user_id);
    Ok(next.run(req).await)
}
