use crate::util::password::validate_password;
use serde::Deserialize;
use validator::Validate;

#[derive(Deserialize)]
pub struct LoginReq {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct SignUpReq {
    #[validate(length(min = 3, max = 16))]
    pub username: String,
    #[validate(email)]
    pub email: String,
    #[validate(custom(function = "validate_password"))]
    pub password: String,
    #[validate(length(max = 16))]
    pub first_name: Option<String>,
    #[validate(length(max = 16))]
    pub last_name: Option<String>,
}
