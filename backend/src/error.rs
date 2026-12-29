use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;
use sqlx::Error;
use tracing::error;

pub enum AppError {
    Database(Error),
    NotFound,
    Conflict(String),
    Validation(String),
}

impl From<Error> for AppError {
    fn from(err: Error) -> Self {
        AppError::Database(err)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, msg): (StatusCode, String) = match self {
            AppError::Database(e) => {
                error!(error = %e, "db error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal server error".into(),
                )
            }
            AppError::NotFound => (StatusCode::NOT_FOUND, "link not found or expired".into()),
            AppError::Conflict(m) => (StatusCode::CONFLICT, m),
            AppError::Validation(m) => (StatusCode::BAD_REQUEST, m),
        };

        (status, Json(json!({ "error": msg }))).into_response()
    }
}
