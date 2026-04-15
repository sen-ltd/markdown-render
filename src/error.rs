use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

/// Error variants that map cleanly to HTTP status codes.
#[derive(Debug)]
pub enum ApiError {
    /// Request body exceeded `MAX_MARKDOWN_LEN`.
    PayloadTooLarge { limit: usize },
    /// Missing required field or empty payload.
    BadRequest(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, body) = match self {
            ApiError::PayloadTooLarge { limit } => (
                StatusCode::PAYLOAD_TOO_LARGE,
                json!({
                    "error": "payload_too_large",
                    "detail": format!("markdown body exceeds {} bytes", limit),
                }),
            ),
            ApiError::BadRequest(detail) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                json!({ "error": "bad_request", "detail": detail }),
            ),
        };
        (status, Json(body)).into_response()
    }
}
