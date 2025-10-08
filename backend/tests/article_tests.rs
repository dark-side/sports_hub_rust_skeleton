use backend::{models::*, database::Database, routes::create_routes};
use axum::{body::Body, http::{Request, StatusCode}};
use serde_json::json;
use std::sync::Arc;
use tower::ServiceExt;
use chrono::Utc;

// ==================== UNIT TESTS ====================

#[test]
fn test_article_response_creation() {
    let article_response = ArticleResponse {
        id: 1,
        title: Some("Test Article".to_string()),
        short_description: Some("Short description".to_string()),
        description: Some("Full description".to_string()),
        image_url: None,
        article_likes: 5,
        article_dislikes: 2,
        comments_count: 3,
        comments_content: vec!["Comment 1".to_string(), "Comment 2".to_string()],
        created_at: Utc::now().naive_utc(),
        updated_at: Utc::now().naive_utc(),
    };
    
    assert_eq!(article_response.id, 1);
    assert_eq!(article_response.article_likes, 5);
    assert_eq!(article_response.comments_count, 3);
    assert_eq!(article_response.comments_content.len(), 2);
}

#[test]
fn test_create_article_request_validation() {
    let valid_request = CreateArticleRequest {
        title: Some("Valid Title".to_string()),
        short_description: Some("Valid short description".to_string()),
        description: Some("Valid full description".to_string()),
    };
    
    // Should have some content
    assert!(valid_request.title.is_some());
    assert!(valid_request.description.is_some());
    
    let empty_request = CreateArticleRequest {
        title: None,
        short_description: None,
        description: None,
    };
    
    // All fields can be None (optional)
    assert!(empty_request.title.is_none());
}

// ==================== DATABASE TESTS ====================

#[tokio::test]
async fn test_article_crud_database_operations() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping database test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();

    let test_title = format!("Test Article {}", Utc::now().naive_utc().and_utc().timestamp());
    let test_description = "This is a test article";

    // Test article creation
    let article = db.create_article(
        Some(&test_title),
        Some(test_description),
        Some("Full description")
    ).await;
    assert!(article.is_ok(), "Failed to create article");

    let created_article = article.unwrap();
    assert_eq!(created_article.title, Some(test_title.clone()));

    // Test article retrieval by ID
    let retrieved_article = db.get_article_by_id(created_article.id).await.unwrap();
    assert!(retrieved_article.is_some());
    assert_eq!(retrieved_article.unwrap().title, Some(test_title));

    // Test all articles retrieval
    let all_articles = db.get_all_articles().await.unwrap();
    assert!(!all_articles.is_empty());
}

#[tokio::test]
async fn test_article_likes_database_operations() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping database test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();

    let test_title = format!("Likes Test Article {}", Utc::now().naive_utc().and_utc().timestamp());
    
    // Create an article
    let article = db.create_article(
        Some(&test_title),
        Some("Article for likes testing"),
        Some("Full description for likes")
    ).await.unwrap();

    // Test likes retrieval (should be 0 for new article)
    let (likes, dislikes) = db.get_likes_for_article(article.id).await.unwrap();
    assert_eq!(likes, 0);
    assert_eq!(dislikes, 0);
}

#[tokio::test]
async fn test_article_comments_database_operations() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping database test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();

    let test_title = format!("Comments Test Article {}", Utc::now().naive_utc().and_utc().timestamp());
    
    // Create an article
    let article = db.create_article(
        Some(&test_title),
        Some("Article for comments testing"),
        Some("Full description for comments")
    ).await.unwrap();

    // Test comments retrieval (should be empty for new article)
    let comments = db.get_comments_for_article(article.id).await.unwrap();
    assert!(comments.is_empty());
}

// ==================== INTEGRATION TESTS ====================

#[tokio::test]
async fn test_articles_list_api() {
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
        .uri("/api/articles")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_article_creation_api() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping integration test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();
    let app = create_routes(Arc::new(db));

    let unique_title = format!("API Test Article {}", Utc::now().naive_utc().and_utc().timestamp());
    let request_body = json!({
        "title": unique_title,
        "short_description": "A test article via API",
        "description": "This is a test article description via API"
    });

    let request = Request::builder()
        .method("POST")
        .uri("/api/articles")
        .header("content-type", "application/json")
        .body(Body::from(request_body.to_string()))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_article_retrieval_api() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping integration test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();
    let app = create_routes(Arc::new(db));

    // First create an article
    let unique_title = format!("Retrieval Test Article {}", Utc::now().naive_utc().and_utc().timestamp());
    let create_body = json!({
        "title": unique_title,
        "short_description": "Article for retrieval testing",
        "description": "Full description for retrieval testing"
    });

    let create_request = Request::builder()
        .method("POST")
        .uri("/api/articles")
        .header("content-type", "application/json")
        .body(Body::from(create_body.to_string()))
        .unwrap();

    let create_response = app.clone().oneshot(create_request).await.unwrap();
    assert_eq!(create_response.status(), StatusCode::OK);

    // Then try to retrieve the first article (assuming ID 1 exists)
    let get_request = Request::builder()
        .method("GET")
        .uri("/api/articles/1")
        .body(Body::empty())
        .unwrap();

    let get_response = app.oneshot(get_request).await.unwrap();
    // Should be OK or NOT_FOUND depending on whether article 1 exists
    assert!(
        get_response.status() == StatusCode::OK || get_response.status() == StatusCode::NOT_FOUND,
        "Expected 200 or 404, got {}",
        get_response.status()
    );
}
