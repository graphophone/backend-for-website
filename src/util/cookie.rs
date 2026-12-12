use std::time::Duration;
use axum_cookie::{CookieManager, cookie::{Cookie, cookie::SameSite}};

use crate::config::AuthConfig;

const ACCESS_TOKEN_KEY: &str = "access_token";
const REFRESH_TOKEN_KEY: &str = "refresh_token";

pub fn extract_access_token(cookies: &CookieManager) -> anyhow::Result<String> {
    match cookies.get(ACCESS_TOKEN_KEY) {
        Some(v) => Ok(v.value().to_string()),
        None => return Err(anyhow::Error::msg("access token not found")),
    }
}

pub fn extract_refresh_token(cookies: &CookieManager) -> anyhow::Result<String> {
    match cookies.get(REFRESH_TOKEN_KEY) {
        Some(v) => Ok(v.value().to_string()),
        None => return Err(anyhow::Error::msg("refresh token not found")),
    }
}

pub fn add_token_cookies(
    cookies: &CookieManager,
    (access_token, refresh_token): (String, String),
    auth_conf: &AuthConfig,
) {
    cookies.set(token_cookie(ACCESS_TOKEN_KEY, access_token, auth_conf.access_token_expiration_time));
    cookies.set(token_cookie(REFRESH_TOKEN_KEY, refresh_token, auth_conf.refresh_token_expiration_time));
}

pub fn remove_token_cookies(cookies: &CookieManager) {
    cookies.set(token_cookie(ACCESS_TOKEN_KEY, String::new(), Duration::ZERO));
    cookies.set(token_cookie(REFRESH_TOKEN_KEY, String::new(), Duration::ZERO));
}

fn token_cookie(name: &'static str, value: String, max_age: Duration) -> Cookie<'static> {
    Cookie::builder(name, value)
        .path("/")
        .max_age(max_age)
        .http_only(true)
        .secure(false)
        .same_site(SameSite::Lax)
        .build()
}
