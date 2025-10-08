use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use rand_core::OsRng;
use uuid::Uuid;

use crate::{errors::{AppError, Result}, models::User};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String, // subject (user email)
    pub exp: usize,  // expiration time
    pub iat: usize,  // issued at
    pub jti: String, // JWT ID for blacklisting
}

pub struct Auth {
    jwt_secret: String,
}

impl Auth {
    #[must_use]
    pub fn new(jwt_secret: String) -> Self {
        Self { jwt_secret }
    }

    pub fn generate_token(&self, user_email: &str) -> Result<String> {
        let now = Utc::now();
        let exp = now + Duration::hours(24); // Token expires in 24 hours
        let jti = Uuid::new_v4().to_string();

        let claims = Claims {
            sub: user_email.to_string(),
            #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)]
            exp: exp.timestamp() as usize,
            #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)]
            iat: now.timestamp() as usize,
            jti,
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_ref()),
        )?;

        Ok(token)
    }

    pub fn verify_token(&self, token: &str) -> Result<Claims> {
        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_ref()),
            &Validation::default(),
        )?;

        Ok(token_data.claims)
    }

    pub fn hash_password(&self, password: &str) -> Result<String> {
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let password_hash = argon2.hash_password(password.as_bytes(), &salt)
            .map_err(|_| AppError::Internal("Password hashing failed".to_string()))?;
        Ok(password_hash.to_string())
    }

    pub fn verify_password(&self, password: &str, hash: &str) -> Result<bool> {
        let parsed_hash = PasswordHash::new(hash)
            .map_err(|_| AppError::Internal("Invalid password hash".to_string()))?;
        
        match Argon2::default().verify_password(password.as_bytes(), &parsed_hash) {
            Ok(()) => Ok(true),
            Err(_) => Ok(false),
        }
    }

    pub fn extract_jti_from_token(&self, token: &str) -> Result<String> {
        let claims = self.verify_token(token)?;
        Ok(claims.jti)
    }
}

// Simple struct for authenticated user that doesn't implement FromRequestParts
// We'll handle authentication manually in the route handlers for now
pub struct AuthenticatedUser {
    pub user: User,
    pub claims: Claims,
}
