use axum::{
    extract::State,
    response::Json,
    Form,
};
use time::OffsetDateTime;

use crate::{
    errors::OidcError,
    models::{IntrospectionRequest, IntrospectionResponse},
    AppState,
};

pub async fn introspection_handler(
    State(app_state): State<AppState>,
    Form(params): Form<IntrospectionRequest>,
) -> Result<Json<IntrospectionResponse>, OidcError> {
    
    // First try to find the token in our session store
    let session_token = {
        let store = app_state.session_store.lock().await;
        store.get_access_token(&params.token).cloned()
    };
    
    if let Some(token) = session_token {
        // Check if token is still valid
        let now = OffsetDateTime::now_utc();
        if token.expires_at > now {
            return Ok(Json(IntrospectionResponse {
                active: true,
                scope: Some(token.scope),
                client_id: Some(token.client_id),
                username: Some(app_state.config.user.name.clone()),
                exp: Some(token.expires_at.unix_timestamp()),
                iat: None,
                sub: Some(token.user_id),
            }));
        }
    }
    
    // If not found in session store, try to verify as JWT
    match app_state.jwt_service.verify_token(&params.token) {
        Ok(claims) => {
            let exp = claims.get("exp").and_then(|v| v.as_i64());
            let iat = claims.get("iat").and_then(|v| v.as_i64());
            let sub = claims.get("sub").and_then(|v| v.as_str()).map(|s| s.to_string());
            let scope = claims.get("scope").and_then(|v| v.as_str()).map(|s| s.to_string());
            let client_id = claims.get("client_id")
                .or_else(|| claims.get("aud"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            
            Ok(Json(IntrospectionResponse {
                active: true,
                scope,
                client_id,
                username: Some(app_state.config.user.name.clone()),
                exp,
                iat,
                sub,
            }))
        }
        Err(_) => {
            // Token is invalid or expired
            Ok(Json(IntrospectionResponse {
                active: false,
                scope: None,
                client_id: None,
                username: None,
                exp: None,
                iat: None,
                sub: None,
            }))
        }
    }
}