use base64::Engine;
use rand::Rng;
use sha2::{Digest, Sha256};

pub fn generate_authorization_code() -> String {
    let mut rng = rand::thread_rng();
    let code: String = (0..32)
        .map(|_| {
            let chars = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
            chars.chars().nth(rng.gen_range(0..chars.len())).unwrap()
        })
        .collect();
    code
}

pub fn generate_access_token() -> String {
    let mut rng = rand::thread_rng();
    let token: String = (0..64)
        .map(|_| {
            let chars = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._";
            chars.chars().nth(rng.gen_range(0..chars.len())).unwrap()
        })
        .collect();
    token
}

pub fn verify_code_challenge(code_verifier: &str, code_challenge: &str, method: &str) -> bool {
    match method {
        "plain" => code_verifier == code_challenge,
        "S256" => {
            let mut hasher = Sha256::new();
            hasher.update(code_verifier.as_bytes());
            let result = hasher.finalize();
            let encoded = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(result);
            encoded == code_challenge
        }
        _ => false,
    }
}