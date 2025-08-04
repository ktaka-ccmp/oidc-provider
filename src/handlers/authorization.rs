use axum::{
    extract::{Query, State},
    response::{IntoResponse, Redirect},
};
use serde::Deserialize;
use time::OffsetDateTime;
use url::Url;

use crate::{
    crypto,
    errors::OidcError,
    models::AuthorizationCode,
    AppState,
};

#[derive(Debug, Deserialize)]
pub struct AuthorizationRequest {
    response_type: String,
    client_id: String,
    redirect_uri: String,
    scope: String,
    state: Option<String>,
    nonce: Option<String>,
    code_challenge: Option<String>,
    code_challenge_method: Option<String>,
}

pub async fn authorization_handler(
    Query(params): Query<AuthorizationRequest>,
    State(app_state): State<AppState>,
) -> Result<impl IntoResponse, OidcError> {
    validate_authorization_request(&params, &app_state.config)?;

    let auth_code = crypto::generate_authorization_code();
    let expires_at = OffsetDateTime::now_utc() + time::Duration::minutes(10);

    let authorization_code = AuthorizationCode {
        code: auth_code.clone(),
        client_id: params.client_id,
        user_id: app_state.config.user.id.clone(),
        redirect_uri: params.redirect_uri.clone(),
        scope: params.scope,
        nonce: params.nonce,
        code_challenge: params.code_challenge,
        code_challenge_method: params.code_challenge_method,
        expires_at,
    };

    {
        let mut store = app_state.session_store.lock().await;
        store.store_authorization_code(authorization_code);
    }

    let mut redirect_url = Url::parse(&params.redirect_uri)
        .map_err(|_| OidcError::InvalidRequest("Invalid redirect URI".to_string()))?;

    redirect_url.query_pairs_mut()
        .append_pair("code", &auth_code);

    if let Some(state) = params.state {
        redirect_url.query_pairs_mut()
            .append_pair("state", &state);
    }

    Ok(Redirect::to(redirect_url.as_str()))
}

fn validate_authorization_request(
    params: &AuthorizationRequest,
    config: &crate::config::Config,
) -> Result<(), OidcError> {
    if params.response_type != "code" {
        return Err(OidcError::UnsupportedResponseType);
    }

    if params.client_id != config.client.id {
        return Err(OidcError::InvalidClient);
    }

    if !config.client.redirect_uris.contains(&params.redirect_uri) {
        return Err(OidcError::InvalidRequest("Invalid redirect URI".to_string()));
    }

    let requested_scopes: Vec<&str> = params.scope.split(' ').collect();
    for scope in &requested_scopes {
        if !config.client.allowed_scopes.contains(&scope.to_string()) {
            return Err(OidcError::InvalidScope);
        }
    }

    if !requested_scopes.contains(&"openid") {
        return Err(OidcError::InvalidRequest("openid scope is required".to_string()));
    }

    if let (Some(challenge), Some(method)) = (&params.code_challenge, &params.code_challenge_method) {
        if method != "S256" && method != "plain" {
            return Err(OidcError::InvalidRequest("Unsupported code challenge method".to_string()));
        }
        if challenge.is_empty() {
            return Err(OidcError::InvalidRequest("Empty code challenge".to_string()));
        }
    }

    Ok(())
}