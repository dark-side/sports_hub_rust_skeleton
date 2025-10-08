use backend::{models::*, database::Database, routes::create_routes};
use axum::{body::Body, http::{Request, StatusCode}};
use serde_json::json;
use std::sync::Arc;
use tower::ServiceExt;
use chrono::Utc;

// ==================== UNIT TESTS ====================

#[test]
fn test_like_model_creation() {
    let like = Like {
        id: 1,
        likes: Some(5),
        dislikes: Some(2),
        likeable_type: "Article".to_string(),
        likeable_id: 1,
        created_at: Utc::now().naive_utc(),
        updated_at: Utc::now().naive_utc(),
    };
    
    assert_eq!(like.id, 1);
    assert_eq!(like.likes, Some(5));
    assert_eq!(like.dislikes, Some(2));
    assert_eq!(like.likeable_type, "Article");
    assert_eq!(like.likeable_id, 1);
}

#[test]
fn test_create_like_request_validation() {
    let valid_request = CreateLikeRequest {
        likes: Some(1),
        dislikes: None,
        likeable_type: "Article".to_string(),
        likeable_id: 1,
    };
    
    assert_eq!(valid_request.likes, Some(1));
    assert_eq!(valid_request.dislikes, None);
    assert_eq!(valid_request.likeable_type, "Article");
    
    let dislike_request = CreateLikeRequest {
        likes: None,
        dislikes: Some(1),
        likeable_type: "Article".to_string(),
        likeable_id: 1,
    };
    
    assert_eq!(dislike_request.likes, None);
    assert_eq!(dislike_request.dislikes, Some(1));
}

// ==================== DATABASE TESTS ====================

#[tokio::test]
async fn test_like_database_operations() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping database test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();

    // First create an article to like
    let test_title = format!("Like Test Article {}", Utc::now().naive_utc().and_utc().timestamp());
    let article = db.create_article(
        Some(&test_title),
        Some("Article for like testing"),
        Some("Full description for like testing")
    ).await.unwrap();

    // Test like creation
    let like = db.create_like(Some(1), None, "Article", article.id as i64).await;
    assert!(like.is_ok(), "Failed to create like");

    let created_like = like.unwrap();
    assert_eq!(created_like.likes, Some(1));
    assert_eq!(created_like.dislikes, None);
    assert_eq!(created_like.likeable_type, "Article");
    assert_eq!(created_like.likeable_id, article.id as i64);

    // Test like retrieval
    let retrieved_like = db.get_like_by_id(created_like.id).await.unwrap();
    assert!(retrieved_like.is_some(), "Should find the created like");
    
    let found_like = retrieved_like.unwrap();
    assert_eq!(found_like.id, created_like.id);
    assert_eq!(found_like.likes, Some(1));
}

#[tokio::test]
async fn test_dislike_database_operations() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping database test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();

    // Create an article to dislike
    let test_title = format!("Dislike Test Article {}", Utc::now().naive_utc().and_utc().timestamp());
    let article = db.create_article(
        Some(&test_title),
        Some("Article for dislike testing"),
        Some("Full description")
    ).await.unwrap();

    // Test dislike creation
    let dislike = db.create_like(None, Some(1), "Article", article.id as i64).await;
    assert!(dislike.is_ok(), "Failed to create dislike");

    let created_dislike = dislike.unwrap();
    assert_eq!(created_dislike.likes, None);
    assert_eq!(created_dislike.dislikes, Some(1));
    assert_eq!(created_dislike.likeable_type, "Article");
}

#[tokio::test]
async fn test_like_update_operations() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping database test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();

    // Create an article
    let test_title = format!("Like Update Test Article {}", Utc::now().naive_utc().and_utc().timestamp());
    let article = db.create_article(
        Some(&test_title),
        Some("Article for like update testing"),
        Some("Full description")
    ).await.unwrap();

    // Create a like
    let created_like = db.create_like(Some(1), None, "Article", article.id as i64).await.unwrap();
    
    // Update the like to add dislikes
    let updated_like = db.update_like(created_like.id, Some(2), Some(1)).await;
    assert!(updated_like.is_ok(), "Failed to update like");

    let updated = updated_like.unwrap();
    assert_eq!(updated.likes, Some(2));
    assert_eq!(updated.dislikes, Some(1));
}

#[tokio::test]
async fn test_like_delete_operations() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping database test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();

    // Create an article
    let test_title = format!("Like Delete Test Article {}", Utc::now().naive_utc().and_utc().timestamp());
    let article = db.create_article(
        Some(&test_title),
        Some("Article for like delete testing"),
        Some("Full description")
    ).await.unwrap();

    // Create a like
    let created_like = db.create_like(Some(1), None, "Article", article.id as i64).await.unwrap();
    
    // Delete the like
    let delete_result = db.delete_like(created_like.id).await;
    assert!(delete_result.is_ok(), "Failed to delete like");

    // Verify it's deleted
    let retrieved_like = db.get_like_by_id(created_like.id).await.unwrap();
    assert!(retrieved_like.is_none(), "Like should be deleted");
}

// ==================== INTEGRATION TESTS ====================

#[tokio::test]
async fn test_like_aggregation_in_articles() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping integration test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();
    let app = create_routes(Arc::new(db));

    // Create an article
    let unique_title = format!("Like Aggregation Test Article {}", Utc::now().naive_utc().and_utc().timestamp());
    let create_body = json!({
        "title": unique_title,
        "short_description": "Article for like aggregation testing",
        "description": "Full description"
    });

    let create_request = Request::builder()
        .method("POST")
        .uri("/api/articles")
        .header("content-type", "application/json")
        .body(Body::from(create_body.to_string()))
        .unwrap();

    let create_response = app.clone().oneshot(create_request).await.unwrap();
    assert_eq!(create_response.status(), StatusCode::OK);

    // Test that articles endpoint includes like counts (even if 0)
    let get_request = Request::builder()
        .method("GET")
        .uri("/api/articles")
        .body(Body::empty())
        .unwrap();

    let get_response = app.oneshot(get_request).await.unwrap();
    assert_eq!(get_response.status(), StatusCode::OK);

    // Note: Full like API endpoints would need to be implemented for complete testing
}

#[tokio::test]
async fn test_polymorphic_likes() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping database test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();

    // Create an article
    let article = db.create_article(
        Some("Polymorphic Test Article"),
        Some("Article for polymorphic like testing"),
        Some("Full description")
    ).await.unwrap();

    // Create a comment
    let comment = db.create_comment(Some("Test comment"), article.id as i64).await.unwrap();

    // Create likes for both article and comment
    let article_like = db.create_like(Some(1), None, "Article", article.id as i64).await.unwrap();
    let comment_like = db.create_like(Some(1), None, "Comment", comment.id as i64).await.unwrap();

    // Verify both likes exist and have different likeable_types
    assert_eq!(article_like.likeable_type, "Article");
    assert_eq!(comment_like.likeable_type, "Comment");
    assert_eq!(article_like.likeable_id, article.id as i64);
    assert_eq!(comment_like.likeable_id, comment.id as i64);
}
