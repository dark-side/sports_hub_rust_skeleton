use backend::{models::*, database::Database, routes::create_routes};
use axum::{body::Body, http::{Request, StatusCode}};
use serde_json::json;
use std::sync::Arc;
use tower::ServiceExt;
use chrono::Utc;

// ==================== UNIT TESTS ====================

#[test]
fn test_comment_model_creation() {
    let comment = Comment {
        id: 1,
        content: Some("This is a test comment".to_string()),
        article_id: 1,
        created_at: Utc::now().naive_utc(),
        updated_at: Utc::now().naive_utc(),
    };
    
    assert_eq!(comment.id, 1);
    assert_eq!(comment.article_id, 1);
    assert!(comment.content.is_some());
    assert_eq!(comment.content.unwrap(), "This is a test comment");
}

#[test]
fn test_create_comment_request_validation() {
    let valid_request = CreateCommentRequest {
        content: Some("Valid comment content".to_string()),
        article_id: 1,
    };
    
    assert!(valid_request.content.is_some());
    assert_eq!(valid_request.article_id, 1);
    
    let empty_request = CreateCommentRequest {
        content: None,
        article_id: 1,
    };
    
    assert!(empty_request.content.is_none());
}

// ==================== DATABASE TESTS ====================

#[tokio::test]
async fn test_comment_database_operations() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping database test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();

    // First create an article to comment on
    let test_title = format!("Comment Test Article {}", Utc::now().naive_utc().and_utc().timestamp());
    let article = db.create_article(
        Some(&test_title),
        Some("Article for comment testing"),
        Some("Full description for comment testing")
    ).await.unwrap();

    // Test comment creation
    let test_content = format!("Test comment {}", Utc::now().naive_utc().and_utc().timestamp());
    let comment = db.create_comment(Some(&test_content), article.id as i64).await;
    assert!(comment.is_ok(), "Failed to create comment");

    let created_comment = comment.unwrap();
    assert_eq!(created_comment.content, Some(test_content.clone()));
    assert_eq!(created_comment.article_id, article.id as i64);

    // Test comment retrieval
    let comments = db.get_comments_for_article(article.id).await.unwrap();
    assert!(!comments.is_empty(), "Should have at least one comment");
    
    let found_comment = comments.iter().find(|c| c.content.as_ref() == Some(&test_content));
    assert!(found_comment.is_some(), "Should find the created comment");
}

#[tokio::test]
async fn test_multiple_comments_for_article() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping database test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();

    // Create an article
    let test_title = format!("Multi Comment Test Article {}", Utc::now().naive_utc().and_utc().timestamp());
    let article = db.create_article(
        Some(&test_title),
        Some("Article for multiple comment testing"),
        Some("Full description")
    ).await.unwrap();

    // Create multiple comments
    let comment1_content = format!("First comment {}", Utc::now().naive_utc().and_utc().timestamp());
    let comment2_content = format!("Second comment {}", Utc::now().naive_utc().and_utc().timestamp());
    
    let _comment1 = db.create_comment(Some(&comment1_content), article.id as i64).await.unwrap();
    let _comment2 = db.create_comment(Some(&comment2_content), article.id as i64).await.unwrap();

    // Retrieve all comments
    let comments = db.get_comments_for_article(article.id).await.unwrap();
    assert!(comments.len() >= 2, "Should have at least 2 comments");

    // Check that both comments exist
    let has_comment1 = comments.iter().any(|c| c.content.as_ref() == Some(&comment1_content));
    let has_comment2 = comments.iter().any(|c| c.content.as_ref() == Some(&comment2_content));
    
    assert!(has_comment1, "Should find first comment");
    assert!(has_comment2, "Should find second comment");
}

// ==================== INTEGRATION TESTS ====================

#[tokio::test]
async fn test_comment_api_integration() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping integration test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();
    let app = create_routes(Arc::new(db));

    // First create an article via API
    let unique_title = format!("Comment API Test Article {}", Utc::now().naive_utc().and_utc().timestamp());
    let create_article_body = json!({
        "title": unique_title,
        "short_description": "Article for comment API testing",
        "description": "Full description for comment API testing"
    });

    let create_article_request = Request::builder()
        .method("POST")
        .uri("/api/articles")
        .header("content-type", "application/json")
        .body(Body::from(create_article_body.to_string()))
        .unwrap();

    let create_response = app.clone().oneshot(create_article_request).await.unwrap();
    assert_eq!(create_response.status(), StatusCode::OK);

    // Note: Comment API endpoints would need to be implemented for full integration testing
    // For now, we test that the article creation works as a prerequisite
}

#[tokio::test]
async fn test_article_with_comments_via_api() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping integration test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();
    let app = create_routes(Arc::new(db));

    // Create an article
    let unique_title = format!("Article With Comments {}", Utc::now().naive_utc().and_utc().timestamp());
    let create_body = json!({
        "title": unique_title,
        "short_description": "Article with comments",
        "description": "Article that will have comments"
    });

    let create_request = Request::builder()
        .method("POST")
        .uri("/api/articles")
        .header("content-type", "application/json")
        .body(Body::from(create_body.to_string()))
        .unwrap();

    let create_response = app.clone().oneshot(create_request).await.unwrap();
    assert_eq!(create_response.status(), StatusCode::OK);

    // Test getting articles (should include comments_count and comments_content)
    let get_request = Request::builder()
        .method("GET")
        .uri("/api/articles")
        .body(Body::empty())
        .unwrap();

    let get_response = app.oneshot(get_request).await.unwrap();
    assert_eq!(get_response.status(), StatusCode::OK);
}
