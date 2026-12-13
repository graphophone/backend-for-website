use regex::regex;
use validator::ValidationError;

pub fn validate_password(password: &str) -> Result<(), ValidationError> {
    if !password.is_ascii() {
        return Err(ValidationError::new(
            "Password must only have ascii characters",
        ));
    }
    if password.len() < 8 {
        return Err(ValidationError::new("Password is too short"));
    }
    if password.len() > 16 {
        return Err(ValidationError::new("Password is too long"));
    }
    if password.to_ascii_lowercase().eq(password) {
        return Err(ValidationError::new(
            "Password must have at least one uppercase letter",
        ));
    }
    if password.to_ascii_uppercase().eq(password) {
        return Err(ValidationError::new(
            "Password must have at least one lowercase letter",
        ));
    }
    if !regex!(".*[0-9].*").is_match(password) {
        return Err(ValidationError::new(
            "Password must have at least one digit",
        ));
    }
    if password.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(ValidationError::new(
            "Password must have at least one special character",
        ));
    }
    Ok(())
}
