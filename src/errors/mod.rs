use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum OidcError {
    #[error("Invalid client")]
    InvalidClient,
    
    #[error("Invalid request: {0}")]
    InvalidRequest(String),
    
    #[error("Unsupported response type")]
    UnsupportedResponseType,
    
    #[error("Invalid scope")]
    InvalidScope,
    
    #[error("Invalid grant")]
    InvalidGrant,
    
    #[error("Unauthorized client")]
    UnauthorizedClient,
    
    #[error("Access denied")]
    AccessDenied,
    
    #[error("Invalid token")]
    InvalidToken,
    
    #[error("JWT error: {0}")]
    JwtError(String),
    
    #[error("Internal server error")]
    InternalError,
}

impl IntoResponse for OidcError {
    fn into_response(self) -> Response {
        let (status, error_code, message) = match &self {
            OidcError::InvalidClient => (StatusCode::UNAUTHORIZED, "invalid_client", self.to_string()),
            OidcError::InvalidRequest(_) => (StatusCode::BAD_REQUEST, "invalid_request", self.to_string()),
            OidcError::UnsupportedResponseType => (StatusCode::BAD_REQUEST, "unsupported_response_type", self.to_string()),
            OidcError::InvalidScope => (StatusCode::BAD_REQUEST, "invalid_scope", self.to_string()),
            OidcError::InvalidGrant => (StatusCode::BAD_REQUEST, "invalid_grant", self.to_string()),
            OidcError::UnauthorizedClient => (StatusCode::UNAUTHORIZED, "unauthorized_client", self.to_string()),
            OidcError::AccessDenied => (StatusCode::FORBIDDEN, "access_denied", self.to_string()),
            OidcError::InvalidToken => (StatusCode::UNAUTHORIZED, "invalid_token", self.to_string()),
            OidcError::JwtError(_) => (StatusCode::INTERNAL_SERVER_ERROR, "server_error", "JWT processing error".to_string()),
            OidcError::InternalError => (StatusCode::INTERNAL_SERVER_ERROR, "server_error", "Internal server error".to_string()),
        };

        let body = Json(json!({
            "error": error_code,
            "error_description": message
        }));

        (status, body).into_response()
    }
}