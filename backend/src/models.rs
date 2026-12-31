use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use validator::{Validate, ValidationError};

#[derive(Debug, FromRow, Serialize)]
pub struct Link {
    pub id: i64,
    pub original_url: String,
    pub short_code: String,
    pub clicks: i64,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateLinkRequest {
    
    #[validate(custom(function = "validate_url"))]
    pub url: String,
    
    #[validate(length(min = 1, max = 32))]
    pub alias: Option<String>,
    
}

#[derive(Debug, Serialize)]
pub struct CreateLinkResponse {
    pub short_code: String,
}


fn validate_url(url: &str) -> Result<(), ValidationError> {
    let trimmed = url.trim();
    
    if trimmed.is_empty() {
        return Err(ValidationError::new("url_empty"));
    }
    
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return Ok(());
    }
    
    if !trimmed.contains("://") {
        return Ok(());
    }
    
    Err(ValidationError::new("unsupported_scheme"))
}