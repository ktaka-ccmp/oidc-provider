pub mod config;
pub mod models;
pub mod handlers;
pub mod services;
pub mod crypto;
pub mod errors;

use std::sync::Arc;
use tokio::sync::Mutex;

pub use config::Config;
pub use errors::OidcError;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub session_store: Arc<Mutex<models::SessionStore>>,
    pub jwt_service: Arc<services::JwtService>,
}

impl AppState {
    pub fn new(config: Config) -> Self {
        let config = Arc::new(config);
        let jwt_service = Arc::new(services::JwtService::new(&config));
        let session_store = Arc::new(Mutex::new(models::SessionStore::new()));
        
        Self {
            config,
            session_store,
            jwt_service,
        }
    }
}