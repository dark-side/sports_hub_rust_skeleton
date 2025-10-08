use backend::{auth::Auth, models::*, database::Database, routes::create_routes};
use axum::{body::Body, http::{Request, StatusCode}};
use serde_json::json;
use std::sync::Arc;
use tower::ServiceExt;
use chrono::Utc;

// ==================== UNIT TESTS ====================

#[tokio::test]
async fn test_password_hashing() {
    let auth = Auth::new("test-secret".to_string());
    let password = "test_password_123";
    
    // Hash password
    let hash = auth.hash_password(password).unwrap();
    
    // Verify correct password
    assert!(auth.verify_password(password, &hash).unwrap());
    
    // Verify incorrect password
    assert!(!auth.verify_password("wrong_password", &hash).unwrap());
}

#[tokio::test]
async fn test_jwt_token_generation_and_verification() {
    let auth = Auth::new("test-secret".to_string());
    let user_email = "test@example.com";
    
    // Generate token
    let token = auth.generate_token(user_email).unwrap();
    
    // Verify token
    let claims = auth.verify_token(&token).unwrap();
    assert_eq!(claims.sub, user_email);
    
    // Extract JTI
    let jti = auth.extract_jti_from_token(&token).unwrap();
    assert!(!jti.is_empty());
}

#[test]
fn test_user_registration_validation() {
    let valid_registration = UserRegistration {
        email: "test@example.com".to_string(),
        password: "password123".to_string(),
        password_confirmation: "password123".to_string(),
    };
    
    // Valid registration should pass
    assert!(valid_registration.validate_passwords().is_ok());
    
    let invalid_registration = UserRegistration {
        email: "test@example.com".to_string(),
        password: "password123".to_string(),
        password_confirmation: "different_password".to_string(),
    };
    
    // Mismatched passwords should fail
    assert!(invalid_registration.validate_passwords().is_err());
}

#[test]
fn test_error_response_creation() {
    let error_response = ErrorResponse::from("Test error message");
    assert_eq!(error_response.error, "Test error message");
    assert!(error_response.details.is_none());
    
    let error_response2 = ErrorResponse::from("Another error".to_string());
    assert_eq!(error_response2.error, "Another error");
}

// ==================== DATABASE TESTS ====================

#[tokio::test]
async fn test_user_auth_database_operations() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping database test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();

    let test_email = format!("test_{}@example.com", Utc::now().naive_utc().and_utc().timestamp());
    let test_password = "hashed_password_123";

    // Test user creation with auth
    let user = db.create_user_with_auth(&test_email, test_password).await;
    assert!(user.is_ok(), "Failed to create user with auth");

    let created_user = user.unwrap();
    assert_eq!(created_user.email, test_email);

    // Test user retrieval by email
    let retrieved_user = db.get_user_by_email(&test_email).await.unwrap();
    assert!(retrieved_user.is_some());
    assert_eq!(retrieved_user.unwrap().email, test_email);
}

#[tokio::test]
async fn test_jwt_blacklist_database_operations() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping database test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();

    let test_jti = format!("test_jti_{}", Utc::now().naive_utc().and_utc().timestamp());
    let exp_time = Utc::now().naive_utc();

    // Test token blacklisting
    let result = db.blacklist_token(&test_jti, exp_time).await;
    assert!(result.is_ok(), "Failed to blacklist token");

    // Test checking if token is blacklisted
    let is_blacklisted = db.is_token_blacklisted(&test_jti).await.unwrap();
    assert!(is_blacklisted, "Token should be blacklisted");

    // Test non-blacklisted token
    let non_blacklisted = db.is_token_blacklisted("non_existent_jti").await.unwrap();
    assert!(!non_blacklisted, "Non-existent token should not be blacklisted");
}

// ==================== INTEGRATION TESTS ====================

#[tokio::test]
async fn test_user_registration_api() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping integration test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();
    let app = create_routes(Arc::new(db));

    let unique_email = format!("test_{}@example.com", Utc::now().naive_utc().and_utc().timestamp());
    let request_body = json!({
        "user": {
            "email": unique_email,
            "password": "password123",
            "password_confirmation": "password123"
        }
    });

    let request = Request::builder()
        .method("POST")
        .uri("/users")
        .header("content-type", "application/json")
        .body(Body::from(request_body.to_string()))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    
    // Should return 200 or 409 (if user already exists)
    assert!(
        response.status() == StatusCode::OK || response.status() == StatusCode::CONFLICT,
        "Expected 200 or 409, got {}",
        response.status()
    );
}

#[tokio::test]
async fn test_user_sign_in_api() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping integration test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();
    let app = create_routes(Arc::new(db));

    // First register a user
    let unique_email = format!("signin_test_{}@example.com", Utc::now().naive_utc().and_utc().timestamp());
    let register_body = json!({
        "user": {
            "email": unique_email,
            "password": "password123",
            "password_confirmation": "password123"
        }
    });

    let register_request = Request::builder()
        .method("POST")
        .uri("/users")
        .header("content-type", "application/json")
        .body(Body::from(register_body.to_string()))
        .unwrap();

    let _ = app.clone().oneshot(register_request).await.unwrap();

    // Now try to sign in
    let signin_body = json!({
        "user": {
            "email": unique_email,
            "password": "password123"
        }
    });

    let signin_request = Request::builder()
        .method("POST")
        .uri("/api/auth/sign_in")
        .header("content-type", "application/json")
        .body(Body::from(signin_body.to_string()))
        .unwrap();

    let response = app.oneshot(signin_request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}
