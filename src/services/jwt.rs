use crate::{config::Config, errors::OidcError, models::{AccessTokenClaims, IdTokenClaims}};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use hmac::{Hmac, Mac};
use serde_json::{json, Value};
use sha2::Sha256;
use time::OffsetDateTime;

type HmacSha256 = Hmac<Sha256>;

#[derive(Clone)]
pub struct JwtService {
    secret: String,
    issuer: String,
}

impl JwtService {
    pub fn new(config: &Config) -> Self {
        Self {
            secret: config.jwt.secret.clone(),
            issuer: config.server.issuer.clone(),
        }
    }

    pub fn create_access_token(&self, claims: &AccessTokenClaims) -> Result<String, OidcError> {
        self.create_jwt(claims)
    }

    pub fn create_id_token(&self, claims: &IdTokenClaims) -> Result<String, OidcError> {
        self.create_jwt(claims)
    }

    pub fn verify_token(&self, token: &str) -> Result<Value, OidcError> {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 {
            return Err(OidcError::InvalidToken);
        }

        let header = parts[0];
        let payload = parts[1];
        let signature = parts[2];

        let expected_signature = self.sign(&format!("{}.{}", header, payload))?;
        if signature != expected_signature {
            return Err(OidcError::InvalidToken);
        }

        let payload_bytes = URL_SAFE_NO_PAD
            .decode(payload)
            .map_err(|_| OidcError::InvalidToken)?;
        
        let claims: Value = serde_json::from_slice(&payload_bytes)
            .map_err(|e| OidcError::JwtError(e.to_string()))?;

        if let Some(exp) = claims.get("exp").and_then(|v| v.as_i64()) {
            let now = OffsetDateTime::now_utc().unix_timestamp();
            if exp <= now {
                return Err(OidcError::InvalidToken);
            }
        }

        Ok(claims)
    }

    fn create_jwt<T: serde::Serialize>(&self, claims: &T) -> Result<String, OidcError> {
        let header = json!({
            "alg": "HS256",
            "typ": "JWT"
        });

        let header_encoded = self.encode_base64(&header)?;
        let payload_encoded = self.encode_base64(claims)?;
        let signature = self.sign(&format!("{}.{}", header_encoded, payload_encoded))?;

        Ok(format!("{}.{}.{}", header_encoded, payload_encoded, signature))
    }

    fn encode_base64<T: serde::Serialize>(&self, data: &T) -> Result<String, OidcError> {
        let json = serde_json::to_vec(data)
            .map_err(|e| OidcError::JwtError(e.to_string()))?;
        Ok(URL_SAFE_NO_PAD.encode(json))
    }

    fn sign(&self, data: &str) -> Result<String, OidcError> {
        let mut mac = HmacSha256::new_from_slice(self.secret.as_bytes())
            .map_err(|e| OidcError::JwtError(e.to_string()))?;
        mac.update(data.as_bytes());
        let result = mac.finalize();
        Ok(URL_SAFE_NO_PAD.encode(result.into_bytes()))
    }
}