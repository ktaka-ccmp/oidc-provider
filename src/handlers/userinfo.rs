use axum::{
    extract::State,
    http::HeaderMap,
    response::Json,
};

use crate::{
    errors::OidcError,
    models::UserInfo,
    AppState,
};

pub async fn userinfo_handler(
    headers: HeaderMap,
    State(app_state): State<AppState>,
) -> Result<Json<UserInfo>, OidcError> {
    let token = extract_bearer_token(&headers)?;
    
    let claims = app_state.jwt_service.verify_token(&token)?;
    
    let sub = claims.get("sub")
        .and_then(|v| v.as_str())
        .ok_or(OidcError::InvalidToken)?;
    
    let scope = claims.get("scope")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    
    let scopes: Vec<&str> = scope.split(' ').collect();
    
    let mut user_info = UserInfo {
        sub: sub.to_string(),
        name: None,
        email: None,
        email_verified: None,
    };
    
    if scopes.contains(&"profile") {
        user_info.name = Some(app_state.config.user.name.clone());
    }
    
    if scopes.contains(&"email") {
        user_info.email = Some(app_state.config.user.email.clone());
        user_info.email_verified = Some(true);
    }
    
    Ok(Json(user_info))
}

fn extract_bearer_token(headers: &HeaderMap) -> Result<String, OidcError> {
    let auth_header = headers
        .get("authorization")
        .ok_or(OidcError::InvalidToken)?
        .to_str()
        .map_err(|_| OidcError::InvalidToken)?;
    
    if !auth_header.starts_with("Bearer ") {
        return Err(OidcError::InvalidToken);
    }
    
    Ok(auth_header[7..].to_string())
}