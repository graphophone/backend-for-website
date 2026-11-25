use crate::util::password::validate_password;
use serde::Deserialize;
use validator::Validate;

#[derive(Deserialize)]
pub struct LoginReq {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize, Validate)]
pub struct SignUpReq {
    #[validate(length(min = 1, max = 16))]
    pub username: String,
    #[validate(email)]
    pub email: String,
    #[validate(custom(function = "validate_password"))]
    pub password: String,
    #[serde(rename(deserialize = "firstName"))]
    pub first_name: Option<String>,
    #[serde(rename(deserialize = "lastName"))]
    pub last_name: Option<String>,
}
