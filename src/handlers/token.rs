use axum::{
    extract::State,
    response::Json,
    Form,
};
use time::OffsetDateTime;

use crate::{
    crypto,
    errors::OidcError,
    models::{AccessToken, AccessTokenClaims, IdTokenClaims, TokenRequest, TokenResponse},
    AppState,
};

pub async fn token_handler(
    State(app_state): State<AppState>,
    Form(params): Form<TokenRequest>,
) -> Result<Json<TokenResponse>, OidcError> {
    validate_token_request(&params, &app_state.config)?;

    let authorization_code = {
        let mut store = app_state.session_store.lock().await;
        store.consume_authorization_code(&params.code)
            .ok_or(OidcError::InvalidGrant)?
    };

    if authorization_code.client_id != params.client_id {
        return Err(OidcError::InvalidGrant);
    }

    if authorization_code.redirect_uri != params.redirect_uri {
        return Err(OidcError::InvalidGrant);
    }

    if let (Some(challenge), Some(method), Some(verifier)) = (
        &authorization_code.code_challenge,
        &authorization_code.code_challenge_method,
        &params.code_verifier,
    ) {
        if !crypto::verify_code_challenge(verifier, challenge, method) {
            return Err(OidcError::InvalidGrant);
        }
    }

    let now = OffsetDateTime::now_utc();
    let access_token_ttl = time::Duration::seconds(app_state.config.jwt.access_token_ttl as i64);
    let id_token_ttl = time::Duration::seconds(app_state.config.jwt.id_token_ttl as i64);

    let access_token_expires = now + access_token_ttl;
    let id_token_expires = now + id_token_ttl;

    let access_token_string = crypto::generate_access_token();

    let access_token_claims = AccessTokenClaims {
        iss: app_state.config.server.issuer.clone(),
        sub: authorization_code.user_id.clone(),
        aud: authorization_code.client_id.clone(),
        exp: access_token_expires.unix_timestamp(),
        iat: now.unix_timestamp(),
        scope: authorization_code.scope.clone(),
        client_id: authorization_code.client_id.clone(),
    };

    let id_token_claims = IdTokenClaims {
        iss: app_state.config.server.issuer.clone(),
        sub: authorization_code.user_id.clone(),
        aud: authorization_code.client_id.clone(),
        exp: id_token_expires.unix_timestamp(),
        iat: now.unix_timestamp(),
        auth_time: now.unix_timestamp(),
        nonce: authorization_code.nonce.clone(),
        name: Some(app_state.config.user.name.clone()),
        email: Some(app_state.config.user.email.clone()),
        email_verified: Some(true),
    };

    let access_token_jwt = app_state.jwt_service.create_access_token(&access_token_claims)?;
    let id_token_jwt = app_state.jwt_service.create_id_token(&id_token_claims)?;

    let access_token = AccessToken {
        token: access_token_string.clone(),
        expires_at: access_token_expires,
        scope: authorization_code.scope.clone(),
        client_id: authorization_code.client_id.clone(),
        user_id: authorization_code.user_id.clone(),
    };

    {
        let mut store = app_state.session_store.lock().await;
        store.store_access_token(access_token);
    }

    let response = TokenResponse {
        access_token: access_token_jwt,
        token_type: "Bearer".to_string(),
        expires_in: app_state.config.jwt.access_token_ttl,
        id_token: id_token_jwt,
        refresh_token: None,
        scope: Some(authorization_code.scope),
    };

    Ok(Json(response))
}

fn validate_token_request(params: &TokenRequest, config: &crate::config::Config) -> Result<(), OidcError> {
    if params.grant_type != "authorization_code" {
        return Err(OidcError::InvalidRequest("Unsupported grant type".to_string()));
    }

    if params.client_id != config.client.id || params.client_secret != config.client.secret {
        return Err(OidcError::InvalidClient);
    }

    if params.code.is_empty() {
        return Err(OidcError::InvalidRequest("Empty authorization code".to_string()));
    }

    Ok(())
}