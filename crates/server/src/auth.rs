use crate::db::{AccountRow, GameDatabase};
use axum::http::HeaderMap;
use rand::RngCore;
use sha2::{Digest, Sha256};

pub fn hash_password(password: &str) -> String {
    let mut salt = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut salt);
    let salt_hex = hex::encode(salt);
    let digest = compute_hash(&salt_hex, password);
    format!("{salt_hex}:{digest}")
}

pub fn verify_password(password: &str, stored: &str) -> bool {
    let Some((salt_hex, expected)) = stored.split_once(':') else {
        return false;
    };
    let actual = compute_hash(salt_hex, password);
    // Constant-time compare
    if actual.len() != expected.len() {
        return false;
    }
    let mut diff = 0u8;
    for (a, b) in actual.bytes().zip(expected.bytes()) {
        diff |= a ^ b;
    }
    diff == 0
}

fn compute_hash(salt_hex: &str, password: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(salt_hex.as_bytes());
    hasher.update(b":");
    hasher.update(password.as_bytes());
    let mut out = hasher.finalize();
    // Lightweight key stretching (4096 rounds) without blocking server startup
    for _ in 0..4096 {
        let mut h = Sha256::new();
        h.update(out);
        h.update(salt_hex.as_bytes());
        out = h.finalize();
    }
    hex::encode(out)
}

pub fn generate_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub fn require_auth(db: &GameDatabase, headers: &HeaderMap) -> Option<AccountRow> {
    let val = headers.get(axum::http::header::AUTHORIZATION)?.to_str().ok()?;
    let token = val.strip_prefix("Bearer ")?.trim();
    if token.is_empty() {
        return None;
    }
    db.get_session_account(token)
}
