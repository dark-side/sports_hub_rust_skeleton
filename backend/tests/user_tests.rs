use backend::{database::Database, routes::create_routes};
use axum::{body::Body, http::{Request, StatusCode}};
use std::sync::Arc;
use tower::ServiceExt;
use chrono::Utc;

// ==================== USER MANAGEMENT TESTS ====================
// Note: Since legacy methods were removed, this file now focuses on 
// modern user management through authentication system

#[tokio::test]
async fn test_user_creation_through_auth() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping database test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();

    let test_email = format!("modern_user_{}@example.com", Utc::now().naive_utc().and_utc().timestamp());
    let test_password = "hashed_password_123";

    // Test modern user creation with auth
    let user = db.create_user_with_auth(&test_email, test_password).await;
    assert!(user.is_ok(), "Failed to create user with auth");

    let created_user = user.unwrap();
    assert_eq!(created_user.email, test_email);
    assert!(!created_user.encrypted_password.is_empty());
}

#[tokio::test]
async fn test_user_retrieval_by_email() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping database test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();

    let test_email = format!("retrieval_test_{}@example.com", Utc::now().naive_utc().and_utc().timestamp());
    let test_password = "test_password_123";

    // Create user
    let _created_user = db.create_user_with_auth(&test_email, test_password).await.unwrap();

    // Retrieve user by email
    let retrieved_user = db.get_user_by_email(&test_email).await.unwrap();
    assert!(retrieved_user.is_some(), "User should be found by email");
    
    let found_user = retrieved_user.unwrap();
    assert_eq!(found_user.email, test_email);
}

#[tokio::test]
async fn test_user_retrieval_by_id() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping database test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();

    let test_email = format!("id_test_{}@example.com", Utc::now().naive_utc().and_utc().timestamp());
    let test_password = "test_password_123";

    // Create user
    let created_user = db.create_user_with_auth(&test_email, test_password).await.unwrap();

    // Retrieve user by ID
    let retrieved_user = db.get_user_by_id(created_user.id).await.unwrap();
    assert!(retrieved_user.is_some(), "User should be found by ID");
    
    let found_user = retrieved_user.unwrap();
    assert_eq!(found_user.id, created_user.id);
    assert_eq!(found_user.email, test_email);
}

// ==================== INTEGRATION TESTS ====================

#[tokio::test]
async fn test_modern_user_registration_api() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping integration test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();
    let app = create_routes(Arc::new(db));

    let unique_email = format!("api_test_{}@example.com", Utc::now().naive_utc().and_utc().timestamp());
    let request_body = serde_json::json!({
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
async fn test_invalid_route_handling() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping integration test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();
    let app = create_routes(Arc::new(db));

    let request = Request::builder()
        .method("GET")
        .uri("/invalid/route")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

// ==================== USER MANAGEMENT HELPERS ====================

// Helper function for creating authenticated users in tests
async fn create_authenticated_user(db: &Database) -> Result<backend::models::User, Box<dyn std::error::Error>> {
    let unique_email = format!("helper_user_{}@example.com", Utc::now().naive_utc().and_utc().timestamp());
    let test_password = "helper_password_123";
    
    let user = db.create_user_with_auth(&unique_email, test_password).await?;
    Ok(user)
}

#[tokio::test]
async fn test_user_management_helper() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping database test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();

    // Test the helper function
    let user = create_authenticated_user(&db).await;
    assert!(user.is_ok(), "Helper function should create user successfully");

    let created_user = user.unwrap();
    assert!(!created_user.email.is_empty());
    assert!(!created_user.encrypted_password.is_empty());
}
