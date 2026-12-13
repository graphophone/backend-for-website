use validator::{Validate, ValidationError};

use crate::handlers::error::HandlerError;

const ALLOWED_IMAGE_TYPES: [&str; 2] = ["image/png", "image/jpeg"];

pub fn validate_body<T: Validate>(body: &T) -> Result<(), HandlerError> {
    let Err(errors) = body.validate() else {
        return Ok(());
    };

    let message = errors
        .field_errors()
        .into_iter()
        .next()
        .map(|(field, field_errors)| {
            let reason = field_errors
                .first()
                .map(|e| e.message.clone().unwrap_or_else(|| e.code.clone()))
                .unwrap_or_default();
            format!("{field}: {reason}")
        })
        .unwrap_or_else(|| "invalid request body".to_string());

    Err(HandlerError::BadRequest(message))
}

pub fn validate_image_mime_type(mime_type: &str) -> Result<(), ValidationError> {
    if ALLOWED_IMAGE_TYPES.contains(&mime_type) {
        Ok(())
    } else {
        Err(ValidationError::new("unsupported image type"))
    }
}
