use axum::{
    routing::{get, post},
    Router,
};
use tower_http::cors::CorsLayer;

use oidc_provider::{
    config::Config,
    handlers::{authorization_handler, introspection_handler, token_handler, userinfo_handler},
    AppState,
};

#[tokio::main]
async fn main() {
    let config = Config::default();
    let app_state = AppState::new(config);

    let app = Router::new()
        .route("/auth", get(authorization_handler))
        .route("/token", post(token_handler))
        .route("/userinfo", get(userinfo_handler))
        .route("/introspect", post(introspection_handler))
        .layer(CorsLayer::permissive())
        .with_state(app_state.clone());

    let listener = tokio::net::TcpListener::bind(&format!("{}:{}", app_state.config.server.host, app_state.config.server.port))
        .await
        .expect("Failed to bind to address");

    println!("OIDC Provider starting on {}:{}", app_state.config.server.host, app_state.config.server.port);
    println!("Issuer: {}", app_state.config.server.issuer);
    println!("Client ID: {}", app_state.config.client.id);
    
    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
}
