use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub client: ClientConfig,
    pub user: UserConfig,
    pub jwt: JwtConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub issuer: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientConfig {
    pub id: String,
    pub secret: String,
    pub redirect_uris: Vec<String>,
    pub allowed_scopes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserConfig {
    pub id: String,
    pub name: String,
    pub email: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JwtConfig {
    pub secret: String,
    pub access_token_ttl: u64,
    pub id_token_ttl: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server: ServerConfig {
                host: "127.0.0.1".to_string(),
                port: 8080,
                issuer: "http://localhost:8080".to_string(),
            },
            client: ClientConfig {
                id: "test-client".to_string(),
                secret: "test-secret".to_string(),
                redirect_uris: vec!["http://localhost:3000/callback".to_string()],
                allowed_scopes: vec![
                    "openid".to_string(),
                    "profile".to_string(),
                    "email".to_string(),
                ],
            },
            user: UserConfig {
                id: "test-user-123".to_string(),
                name: "Test User".to_string(),
                email: "test@example.com".to_string(),
            },
            jwt: JwtConfig {
                secret: "super-secret-jwt-key-change-in-production".to_string(),
                access_token_ttl: 3600, // 1 hour
                id_token_ttl: 3600,     // 1 hour
            },
        }
    }
}