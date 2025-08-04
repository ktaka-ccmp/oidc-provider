# OIDC Provider Implementation Blueprint

## Overview

This document outlines the implementation plan for a minimal OpenID Connect (OIDC) Provider using Rust and axum. The focus is on creating a standards-compliant implementation with minimal external dependencies.

## Current Status

**Phase 1 Complete** ✅ - The core OIDC provider functionality has been implemented and is fully functional. The server provides:

- Complete OAuth 2.0 Authorization Code Flow with PKCE support
- JWT-based access and ID tokens with HS256 signing
- UserInfo endpoint returning claims based on granted scopes
- Token introspection endpoint for token validation
- Comprehensive error handling with proper OAuth/OIDC error responses
- In-memory session management for authorization codes and tokens

The implementation follows OIDC Core 1.0 and OAuth 2.0 specifications and is ready for development and testing.

## Standards and Specifications

### Core Standards to Implement

1. **OpenID Connect Core 1.0** - Authentication layer on OAuth 2.0
2. **OAuth 2.0 (RFC 6749)** - Authorization framework
3. **JSON Web Token (JWT) - RFC 7519** - Token format
4. **JSON Web Key (JWK) - RFC 7517** - Key representation
5. **JSON Web Signature (JWS) - RFC 7515** - Token signing

### Optional Standards (Future Implementation)

- OpenID Connect Discovery 1.0
- OpenID Connect Dynamic Client Registration 1.0
- OpenID Connect Session Management 1.0
- OAuth 2.0 PKCE (RFC 7636)

## Architecture Design

### Core Dependencies (Minimal Standard Crates)

```toml
[dependencies]
axum = "0.7"           # Web framework
tokio = "1.0"          # Async runtime
serde = "1.0"          # Serialization
serde_json = "1.0"     # JSON handling
uuid = "1.0"           # UUID generation
base64 = "0.22"        # Base64 encoding/decoding
sha2 = "0.10"          # Hashing
hmac = "0.12"          # HMAC for JWT signing
rand = "0.8"           # Random generation
url = "2.5"            # URL parsing
time = "0.3"           # Time handling for token expiry
```

### Project Structure

```
src/
├── main.rs                 # Application entry point
├── lib.rs                  # Library root
├── config/
│   └── mod.rs             # Configuration management
├── models/
│   ├── mod.rs
│   ├── client.rs          # OAuth client representation
│   ├── user.rs            # User/subject representation
│   ├── token.rs           # Token structures
│   └── claims.rs          # JWT claims
├── handlers/
│   ├── mod.rs
│   ├── authorization.rs   # Authorization endpoint
│   ├── token.rs           # Token endpoint
│   ├── userinfo.rs        # UserInfo endpoint
│   └── discovery.rs       # Well-known configuration
├── services/
│   ├── mod.rs
│   ├── jwt.rs             # JWT creation/validation
│   ├── client_store.rs    # Client management
│   ├── user_store.rs      # User management
│   └── session.rs         # Session management
├── crypto/
│   ├── mod.rs
│   ├── keys.rs            # Key generation/management
│   └── signing.rs         # JWT signing algorithms
└── errors/
    └── mod.rs             # Error types and handling
```

## Core Functionality - Phase 1

### 1. Configuration Management

- Server configuration (port, host, issuer URL)
- Cryptographic key management
- Fixed client credentials (hardcoded client_id/client_secret for initial phase)

### 2. OAuth 2.0 Authorization Server

#### Authorization Endpoint (`/auth`)
- **Supported Response Types**: `code` (Authorization Code Flow)
- **Supported Scopes**: `openid`, `profile`, `email`
- **Parameters**: `client_id`, `redirect_uri`, `scope`, `state`, `response_type`, `nonce`, `code_challenge`, `code_challenge_method`
- **Security**: Validate client_id, redirect_uri, PKCE parameters, and generate authorization codes

#### Token Endpoint (`/token`)
- **Supported Grant Types**: `authorization_code`
- **Authentication**: Client authentication via client_secret
- **PKCE Validation**: Verify code_verifier against stored code_challenge
- **Response**: Access token, ID token, refresh token (optional)

### 3. OpenID Connect Layer

#### UserInfo Endpoint (`/userinfo`)
- Bearer token authentication
- Return user claims based on granted scopes
- Standard claims: `sub`, `name`, `email`, `email_verified`

#### Token Introspection Endpoint (`/introspect`)
- Verify access token validity (RFC 7662)
- Return token metadata: active status, scope, client_id, exp
- Client authentication required

#### Discovery Endpoint (`/.well-known/openid-configuration`)
- Expose provider metadata
- Supported endpoints, scopes, response types, etc.

### 4. JWT Implementation

#### ID Token Structure
```json
{
  "iss": "https://your-provider.com",
  "sub": "user-unique-identifier",
  "aud": "client-id",
  "exp": 1234567890,
  "iat": 1234567890,
  "auth_time": 1234567890,
  "nonce": "client-provided-nonce"
}
```

#### Signing Algorithm
- **Initial**: HS256 (HMAC with SHA-256)
- **Future**: RS256 (RSA with SHA-256) for production

### 5. Data Storage (In-Memory Initially)

#### Client Store
```rust
// Fixed client for initial phase
const CLIENT_ID: &str = "test-client";
const CLIENT_SECRET: &str = "test-secret";
const REDIRECT_URIS: &[&str] = &["http://localhost:3000/callback"];
const ALLOWED_SCOPES: &[&str] = &["openid", "profile", "email"];
```

#### User Store
```rust
// Fixed user for initial phase (no authentication required)
const USER_ID: &str = "test-user-123";
const USER_NAME: &str = "Test User";
const USER_EMAIL: &str = "test@example.com";

// Future: Dynamic user struct for authentication module
struct User {
    id: String,
    username: String,
    email: Option<String>,
    name: Option<String>,
    password_hash: String,
}
```

#### Session Store
```rust
struct AuthorizationCode {
    code: String,
    client_id: String,
    user_id: String,
    redirect_uri: String,
    scope: String,
    nonce: Option<String>,
    code_challenge: Option<String>,
    code_challenge_method: Option<String>,
    expires_at: SystemTime,
}
```

## Implementation Phases

### Phase 1: Basic OAuth 2.0 + OIDC Core ✅ COMPLETED

- [x] Project setup with axum
- [x] Configuration management (fixed client/user credentials)
- [x] In-memory session storage
- [x] Authorization endpoint (Authorization Code Flow with PKCE)
- [x] Token endpoint with PKCE validation
- [x] JWT creation and validation (with nonce support)
- [x] UserInfo endpoint
- [x] Token introspection endpoint
- [x] Basic error handling

### Phase 2: Security Hardening
- [ ] RSA key pair generation for JWT signing
- [ ] JWKS endpoint for public key distribution
- [ ] Proper session management
- [ ] Rate limiting
- [ ] Input validation and sanitization

### Phase 3: Production Features
- [ ] Persistent storage interface
- [ ] Discovery endpoint
- [ ] Refresh token support
- [ ] Dynamic client registration
- [ ] User authentication module
- [ ] Logging and monitoring
- [ ] Configuration from environment/files

### Phase 4: Advanced Features
- [ ] Additional grant types (client_credentials, password)
- [ ] Session management endpoints
- [ ] Custom claims and scopes
- [ ] Multi-tenant support

## Security Considerations

### Initial Implementation
- HTTPS enforcement in production
- Secure random generation for codes and tokens
- Proper token expiration
- Client secret validation
- Redirect URI validation
- PKCE support for all clients
- Nonce validation for replay protection

### Future Enhancements
- Token binding
- Dynamic client registration security
- Audit logging

## API Endpoints

```http
GET  /auth                           # Authorization endpoint
POST /token                          # Token endpoint  
GET  /userinfo                       # UserInfo endpoint
POST /introspect                     # Token introspection endpoint
GET  /.well-known/openid-configuration # Discovery (Phase 3)
GET  /.well-known/jwks.json          # JSON Web Key Set (Phase 2)
```

## Testing Strategy

1. **Unit Tests**: Individual components (JWT, validation, etc.)
2. **Integration Tests**: Full OAuth flows
3. **Compliance Tests**: OIDC conformance test suite
4. **Security Tests**: Token validation, injection attacks
5. **Performance Tests**: Concurrent request handling

## Success Criteria

- [x] Successful Authorization Code Flow
- [x] Valid JWT ID tokens
- [x] Compliant with OIDC Core 1.0 specification
- [x] Secure by default configuration
- [x] Clear error messages and logging
- [ ] Comprehensive test coverage (>80%) - *Next priority*
