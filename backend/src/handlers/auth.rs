use axum::{extract::State, Json};
use std::sync::Arc;
use validator::Validate;

use crate::{
    auth::Auth,
    database::Database,
    errors::{AppError, Result},
    models::{UserRegistrationRequest, UserRegistrationResponse, UserSignInRequest, UserSignInResponse, UserSignOutRequest, UserSignOutResponse},
};

pub async fn register(
    State(db): State<Arc<Database>>,
    State(auth): State<Arc<Auth>>,
    Json(payload): Json<UserRegistrationRequest>,
) -> Result<Json<UserRegistrationResponse>> {
    tracing::info!("User registration attempt for email: {}", payload.user.email);
    
    // Validate request
    payload.validate().map_err(|e| AppError::Validation(e.to_string()))?;
    payload.user.validate_passwords().map_err(|e| AppError::Validation(e.to_string()))?;

    let user_data = payload.user;

    // Check if user already exists
    if db.get_user_by_email(&user_data.email).await?.is_some() {
        tracing::warn!("Registration failed: User with email {} already exists", user_data.email);
        return Err(AppError::Conflict("User with this email already exists".to_string()));
    }

    // Hash password
    let encrypted_password = auth.hash_password(&user_data.password)?;

    // Create user
    let user = db.create_user_with_auth(&user_data.email, &encrypted_password).await?;
    
    tracing::info!("User registration successful for email: {}", user.email);

    Ok(Json(UserRegistrationResponse {
        id: user.id,
        email: user.email,
    }))
}

pub async fn sign_in(
    State(db): State<Arc<Database>>,
    State(auth): State<Arc<Auth>>,
    Json(payload): Json<UserSignInRequest>,
) -> Result<Json<UserSignInResponse>> {
    // Validate request
    payload.validate().map_err(|e| AppError::Validation(e.to_string()))?;

    let user_data = payload.user;

    // Get user by email
    let user = db
        .get_user_by_email(&user_data.email)
        .await?
        .ok_or_else(|| AppError::Authentication("Invalid email or password".to_string()))?;

    // Verify password
    if !auth.verify_password(&user_data.password, &user.encrypted_password)? {
        return Err(AppError::Authentication("Invalid email or password".to_string()));
    }

    // Generate JWT token
    let token = auth.generate_token(&user.email)?;

    Ok(Json(UserSignInResponse {
        id: user.id,
        email: user.email,
        authentication_token: token,
    }))
}

pub async fn sign_out(
    State(db): State<Arc<Database>>,
    State(_auth): State<Arc<Auth>>,
    Json(payload): Json<UserSignOutRequest>,
) -> Result<Json<UserSignOutResponse>> {
    let user_data = payload.user;

    // For sign out, we would typically need the actual JWT token to blacklist it
    // Since the API spec only provides email, we'll just return success
    // In a real implementation, we'd extract the token from the Authorization header
    
    // Verify user exists
    let _user = db
        .get_user_by_email(&user_data.email)
        .await?
        .ok_or_else(|| AppError::Authentication("User not found".to_string()))?;

    // Note: In a real implementation, we would:
    // 1. Extract JWT token from Authorization header
    // 2. Verify the token
    // 3. Add it to the blacklist using db.blacklist_token()

    Ok(Json(UserSignOutResponse {
        message: "Signed out successfully.".to_string(),
    }))
}
