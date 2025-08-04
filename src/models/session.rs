use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use time::OffsetDateTime;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorizationCode {
    pub code: String,
    pub client_id: String,
    pub user_id: String,
    pub redirect_uri: String,
    pub scope: String,
    pub nonce: Option<String>,
    pub code_challenge: Option<String>,
    pub code_challenge_method: Option<String>,
    pub expires_at: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct SessionStore {
    pub authorization_codes: HashMap<String, AuthorizationCode>,
    pub access_tokens: HashMap<String, crate::models::AccessToken>,
}

impl Default for SessionStore {
    fn default() -> Self {
        Self {
            authorization_codes: HashMap::new(),
            access_tokens: HashMap::new(),
        }
    }
}

impl SessionStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn store_authorization_code(&mut self, code: AuthorizationCode) {
        self.authorization_codes.insert(code.code.clone(), code);
    }

    pub fn consume_authorization_code(&mut self, code: &str) -> Option<AuthorizationCode> {
        self.authorization_codes.remove(code)
    }

    pub fn store_access_token(&mut self, token: crate::models::AccessToken) {
        self.access_tokens.insert(token.token.clone(), token);
    }

    pub fn get_access_token(&self, token: &str) -> Option<&crate::models::AccessToken> {
        self.access_tokens.get(token)
    }

    pub fn cleanup_expired(&mut self) {
        let now = OffsetDateTime::now_utc();
        
        self.authorization_codes.retain(|_, code| code.expires_at > now);
        self.access_tokens.retain(|_, token| token.expires_at > now);
    }
}