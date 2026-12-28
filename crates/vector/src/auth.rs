//! Authentication primitives for JWT tokens and bcrypt hashes. Original component C-003.
//!
//! The original `src/auth.js` module signs tokens with HS256 for 30 days and
//! checks bcrypt hashes produced by bcryptjs. This module preserves those
//! formats and the token claim names.

use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

/// Token lifetime in seconds, equal to 30 days.
pub const TOKEN_TTL_SECONDS: u64 = 30 * 24 * 60 * 60;

/// Decoded JWT claims.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claims {
    /// User identifier.
    pub sub: String,
    /// User email address.
    pub email: String,
    /// Issued-at time in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iat: Option<u64>,
    /// Expiry time in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exp: Option<u64>,
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

/// Signs a token with the original claim names and 30-day expiry.
pub fn sign_token(user_id: &str, email: &str, secret: &str) -> Result<String, String> {
    let issued_at = unix_now();
    let claims = Claims {
        sub: user_id.to_string(),
        email: email.to_string(),
        iat: Some(issued_at),
        exp: Some(issued_at + TOKEN_TTL_SECONDS),
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|error| error.to_string())
}

/// Verifies a token and returns its claims.
pub fn verify_token(token: &str, secret: &str) -> Result<Claims, String> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.leeway = 0;
    validation.validate_exp = true;
    validation.required_spec_claims.clear();
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map(|data| data.claims)
    .map_err(|error| error.to_string())
}

/// Checks a plain password against a bcrypt hash.
pub fn check_password(plain: &str, hash: &str) -> bool {
    bcrypt::verify(plain, hash).unwrap_or(false)
}

/// Hashes a plain password with bcrypt cost 12.
pub fn hash_password(plain: &str) -> Result<String, String> {
    bcrypt::hash(plain, 12).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_and_verifies_token() {
        let token = sign_token("u-1", "alice@example.com", "secret").unwrap();
        let claims = verify_token(&token, "secret").unwrap();
        assert_eq!(claims.sub, "u-1");
        assert_eq!(claims.email, "alice@example.com");
        assert_eq!(claims.exp.unwrap() - claims.iat.unwrap(), TOKEN_TTL_SECONDS);
        assert!(verify_token(&token, "other").is_err());
    }

    #[test]
    fn hashes_and_checks_password() {
        let hash = hash_password("password123").unwrap();
        assert!(check_password("password123", &hash));
        assert!(!check_password("wrong", &hash));
    }
}
