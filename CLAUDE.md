# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Rust project named `oidc-provider` (version 0.1.0) using Rust edition 2024. The project implements a complete OpenID Connect (OIDC) Provider with OAuth 2.0 support using axum as the web framework.

## Development Commands

### Building and Running

- `cargo build` - Compile the project
- `cargo run` - Build and run the OIDC server (starts on localhost:8080)
- `cargo check` - Analyze code and report errors without building
- `cargo test` - Run tests
- `cargo clean` - Remove build artifacts from target/ directory

### Development Workflow

- `cargo build --release` - Build optimized release version
- `cargo doc` - Generate documentation
- `cargo fmt` - Format code (if rustfmt is configured)
- `cargo clippy` - Run linter (if clippy is available)

## Project Structure

The project follows a modular Rust architecture:

```text
src/
├── main.rs                 # Application entry point and axum server setup
├── lib.rs                  # Library root with AppState definition
├── config/
│   └── mod.rs             # Configuration structures (server, client, user, JWT)
├── models/
│   ├── mod.rs
│   ├── token.rs           # Token structures and request/response models
│   ├── claims.rs          # JWT claims structures
│   └── session.rs         # Session storage and authorization codes
├── handlers/
│   ├── mod.rs
│   ├── authorization.rs   # OAuth2 authorization endpoint (/auth)
│   ├── token.rs           # Token endpoint (/token)
│   ├── userinfo.rs        # UserInfo endpoint (/userinfo)
│   └── introspection.rs   # Token introspection endpoint (/introspect)
├── services/
│   ├── mod.rs
│   └── jwt.rs             # JWT creation and validation service
├── crypto/
│   └── mod.rs             # Cryptographic utilities (code generation, PKCE)
└── errors/
    └── mod.rs             # Error types and HTTP response handling
```

Additional files:

- `Cargo.toml` - Project manifest with OIDC-related dependencies
- `docs/blueprint.md` - Detailed implementation blueprint and architecture
- `target/` - Build output directory (ignored by git)

## OIDC Provider Features

### Implemented Endpoints

- `GET /auth` - OAuth2 authorization endpoint (Authorization Code Flow)
- `POST /token` - Token endpoint (exchanges authorization codes for tokens)
- `GET /userinfo` - UserInfo endpoint (returns user claims based on access token)
- `POST /introspect` - Token introspection endpoint (validates token status)

### Security Features

- PKCE (Proof Key for Code Exchange) support
- JWT token signing with HS256
- Proper redirect URI validation
- Scope validation (openid, profile, email)
- Token expiration handling
- Nonce support for replay protection

### Current Configuration

The application uses hardcoded test credentials for initial development:

- **Client ID**: `test-client`
- **Client Secret**: `test-secret`
- **Redirect URI**: `http://localhost:3000/callback`
- **Test User**: `test-user-123` (Test User, test@example.com)
- **Server**: `http://localhost:8080`

## Architecture Notes

This is a fully functional OIDC provider implementation with:

- Axum web framework for HTTP handling
- In-memory session storage for development
- JWT-based token implementation
- OAuth 2.0 Authorization Code Flow with PKCE
- Comprehensive error handling with proper HTTP status codes
- Modular architecture supporting future enhancements

The codebase uses Rust edition 2024 with modern async/await patterns and follows OIDC Core 1.0 and OAuth 2.0 specifications.
