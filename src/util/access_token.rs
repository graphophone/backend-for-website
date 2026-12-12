use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct AccessTokenClaims {
    pub sub: i64,
}

pub struct AccessTokenDecoder {
    key: DecodingKey,
    validation: Validation,
}

impl AccessTokenDecoder {
    pub fn new(secret: &str) -> Self {
        AccessTokenDecoder {
            key: DecodingKey::from_secret(secret.as_ref()),
            validation: Validation::new(Algorithm::HS256),
        }
    }

    pub fn decode(&self, access_token: &str) -> Option<AccessTokenClaims> {
        match decode::<AccessTokenClaims>(access_token, &self.key, &self.validation) {
            Ok(v) => Some(v.claims),
            Err(_) => None,
        }
    }
}
