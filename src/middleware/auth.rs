use std::sync::Arc;

use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use axum_cookie::CookieManager;

use crate::{
    handlers::error::HandlerError,
    util::{access_token::AccessTokenDecoder, cookie::extract_access_token},
};

pub fn get_user_id_from_cookies(
    access_token_decoder: &AccessTokenDecoder,
    cookies: &CookieManager,
) -> Option<i64> {
    let access_token = match extract_access_token(cookies) {
        Ok(v) => v,
        Err(_) => return None,
    };

    access_token_decoder
        .decode(&access_token)
        .map(|claims| claims.sub)
}

pub async fn auth_middleware(
    State(access_token_decoder): State<Arc<AccessTokenDecoder>>,
    cookies: CookieManager,
    mut req: Request,
    next: Next,
) -> Result<Response, HandlerError> {
    let user_id = match get_user_id_from_cookies(&access_token_decoder, &cookies) {
        Some(v) => v,
        None => return Err(HandlerError::Unauthorized),
    };

    req.extensions_mut().insert(user_id);
    Ok(next.run(req).await)
}
