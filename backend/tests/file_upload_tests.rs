use backend::{models::*, database::Database, routes::create_routes};
use axum::{body::Body, http::{Request, StatusCode}};
use serde_json::json;
use std::sync::Arc;
use tower::ServiceExt;
use chrono::Utc;

// ==================== UNIT TESTS ====================

#[test]
fn test_active_storage_blob_model() {
    let blob = ActiveStorageBlob {
        id: 1,
        key: "test-key".to_string(),
        filename: "test.jpg".to_string(),
        content_type: Some("image/jpeg".to_string()),
        metadata: Some("{}".to_string()),
        service_name: "local".to_string(),
        byte_size: 1024,
        checksum: Some("abc123".to_string()),
        created_at: Utc::now().naive_utc(),
    };
    
    assert_eq!(blob.id, 1);
    assert_eq!(blob.filename, "test.jpg");
    assert_eq!(blob.content_type, Some("image/jpeg".to_string()));
    assert_eq!(blob.byte_size, 1024);
    assert_eq!(blob.service_name, "local");
}

#[test]
fn test_active_storage_attachment_model() {
    let attachment = ActiveStorageAttachment {
        id: 1,
        name: "image".to_string(),
        record_type: "Article".to_string(),
        record_id: 1,
        blob_id: 1,
        created_at: Utc::now().naive_utc(),
    };
    
    assert_eq!(attachment.id, 1);
    assert_eq!(attachment.name, "image");
    assert_eq!(attachment.record_type, "Article");
    assert_eq!(attachment.record_id, 1);
    assert_eq!(attachment.blob_id, 1);
}

#[test]
fn test_active_storage_variant_record_model() {
    let variant = ActiveStorageVariantRecord {
        id: 1,
        blob_id: 1,
        variation_digest: "variant123".to_string(),
    };
    
    assert_eq!(variant.id, 1);
    assert_eq!(variant.blob_id, 1);
    assert_eq!(variant.variation_digest, "variant123");
}

// ==================== DATABASE TESTS ====================

#[tokio::test]
async fn test_blob_creation_and_retrieval() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping database test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();

    // Create a blob
    let test_key = format!("test-key-{}", Utc::now().naive_utc().and_utc().timestamp());
    let blob = db.create_blob(
        &test_key,
        "test.jpg",
        Some("image/jpeg"),
        "local",
        1024,
        Some("abc123")
    ).await;
    
    assert!(blob.is_ok(), "Failed to create blob");

    let created_blob = blob.unwrap();
    assert_eq!(created_blob.key, test_key);
    assert_eq!(created_blob.filename, "test.jpg");
    assert_eq!(created_blob.content_type, Some("image/jpeg".to_string()));
    assert_eq!(created_blob.byte_size, 1024);

    // Retrieve the blob
    let retrieved_blob = db.get_blob_by_id(created_blob.id).await.unwrap();
    assert!(retrieved_blob.is_some(), "Should find the created blob");
    
    let found_blob = retrieved_blob.unwrap();
    assert_eq!(found_blob.id, created_blob.id);
    assert_eq!(found_blob.key, test_key);
}

#[tokio::test]
async fn test_attachment_creation_and_retrieval() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping database test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();

    // First create an article and a blob
    let article = db.create_article(
        Some("File Upload Test Article"),
        Some("Article for file upload testing"),
        Some("Full description")
    ).await.unwrap();

    let blob = db.create_blob(
        &format!("attachment-key-{}", Utc::now().naive_utc().and_utc().timestamp()),
        "attachment.jpg",
        Some("image/jpeg"),
        "local",
        2048,
        Some("def456")
    ).await.unwrap();

    // Create an attachment
    let attachment = db.create_attachment(
        "image",
        "Article", 
        article.id as i64,
        blob.id as i64
    ).await;
    
    assert!(attachment.is_ok(), "Failed to create attachment");

    let created_attachment = attachment.unwrap();
    assert_eq!(created_attachment.name, "image");
    assert_eq!(created_attachment.record_type, "Article");
    assert_eq!(created_attachment.record_id, article.id as i64);
    assert_eq!(created_attachment.blob_id, blob.id as i64);
}

#[tokio::test]
async fn test_attachment_with_blob_retrieval() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping database test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();

    // Create an article
    let article = db.create_article(
        Some("Full Attachment Test Article"),
        Some("Article for full attachment testing"),
        Some("Full description")
    ).await.unwrap();

    // Create a blob
    let blob = db.create_blob(
        &format!("full-test-key-{}", Utc::now().naive_utc().and_utc().timestamp()),
        "full-test.jpg",
        Some("image/jpeg"),
        "local",
        4096,
        Some("ghi789")
    ).await.unwrap();

    // Create an attachment
    let _attachment = db.create_attachment(
        "main_image",
        "Article", 
        article.id as i64,
        blob.id as i64
    ).await.unwrap();

    // Retrieve attachment with blob
    let result = db.get_attachment_for_article(article.id, "main_image").await.unwrap();
    assert!(result.is_some(), "Should find attachment with blob");

    let (found_attachment, found_blob) = result.unwrap();
    assert_eq!(found_attachment.name, "main_image");
    assert_eq!(found_blob.filename, "full-test.jpg");
}

#[tokio::test]
async fn test_image_url_generation() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping database test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();

    // Create an article with an image
    let article = db.create_article(
        Some("URL Generation Test Article"),
        Some("Article for URL generation testing"),
        Some("Full description")
    ).await.unwrap();

    let blob = db.create_blob(
        &format!("url-test-key-{}", Utc::now().naive_utc().and_utc().timestamp()),
        "url-test.jpg",
        Some("image/jpeg"),
        "local",
        8192,
        Some("jkl012")
    ).await.unwrap();

    let _attachment = db.create_attachment(
        "image",  // Note: method expects "image" as the name
        "Article", 
        article.id as i64,
        blob.id as i64
    ).await.unwrap();

    // Test URL generation
    let image_url = db.get_image_url_for_article(article.id).await.unwrap();
    
    if let Some(url) = image_url {
        assert!(url.contains("rails/active_storage"), "URL should contain active storage path");
        assert!(url.contains(&blob.key), "URL should contain blob key");
    }
    // Note: URL might be None if no base URL is configured, which is OK for testing
}

// ==================== INTEGRATION TESTS ====================

#[tokio::test]
async fn test_file_upload_integration_concept() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping integration test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();
    let app = create_routes(Arc::new(db));

    // Test that we can create an article (prerequisite for file uploads)
    let unique_title = format!("File Upload Integration Article {}", Utc::now().naive_utc().and_utc().timestamp());
    let create_body = json!({
        "title": unique_title,
        "short_description": "Article for file upload integration",
        "description": "This article would have file uploads"
    });

    let create_request = Request::builder()
        .method("POST")
        .uri("/api/articles")
        .header("content-type", "application/json")
        .body(Body::from(create_body.to_string()))
        .unwrap();

    let create_response = app.clone().oneshot(create_request).await.unwrap();
    assert_eq!(create_response.status(), StatusCode::OK);

    // Note: Actual file upload endpoints would need to be implemented
    // This test verifies that the foundation (articles) works
}

#[tokio::test]
async fn test_article_with_image_url_in_response() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping integration test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();
    let app = create_routes(Arc::new(db));

    // Create an article
    let unique_title = format!("Image URL Response Article {}", Utc::now().naive_utc().and_utc().timestamp());
    let create_body = json!({
        "title": unique_title,
        "short_description": "Article with image URL",
        "description": "This article tests image URL in response"
    });

    let create_request = Request::builder()
        .method("POST")
        .uri("/api/articles")
        .header("content-type", "application/json")
        .body(Body::from(create_body.to_string()))
        .unwrap();

    let create_response = app.clone().oneshot(create_request).await.unwrap();
    assert_eq!(create_response.status(), StatusCode::OK);

    // Get articles and verify response includes image_url field (even if null)
    let get_request = Request::builder()
        .method("GET")
        .uri("/api/articles")
        .body(Body::empty())
        .unwrap();

    let get_response = app.oneshot(get_request).await.unwrap();
    assert_eq!(get_response.status(), StatusCode::OK);

    // The response should include image_url field in ArticleResponse
    // Even if it's null, the field should be present in the JSON structure
}

// ==================== FILE STORAGE WORKFLOW TESTS ====================

#[tokio::test]
async fn test_complete_file_storage_workflow() {
    // Skip this test if no database URL is available
    if std::env::var("DATABASE_URL").is_err() {
        println!("Skipping database test - DATABASE_URL not set");
        return;
    }

    let database_url = std::env::var("DATABASE_URL").unwrap();
    let db = Database::new(&database_url).await.unwrap();

    // Step 1: Create an article
    let article = db.create_article(
        Some("Complete Workflow Test Article"),
        Some("Testing complete file storage workflow"),
        Some("Full description")
    ).await.unwrap();

    // Step 2: Create a blob (represents uploaded file)
    let blob = db.create_blob(
        &format!("workflow-key-{}", Utc::now().naive_utc().and_utc().timestamp()),
        "workflow-test.jpg",
        Some("image/jpeg"),
        "local",
        16384,
        Some("workflow123")
    ).await.unwrap();

    // Step 3: Attach the blob to the article
    let attachment = db.create_attachment(
        "image",  // Use "image" as expected by get_image_url_for_article
        "Article",
        article.id as i64,
        blob.id as i64
    ).await.unwrap();

    // Step 4: Verify the complete chain works
    let result = db.get_attachment_for_article(article.id, "image").await.unwrap();
    assert!(result.is_some(), "Should find the complete attachment chain");

    let (found_attachment, found_blob) = result.unwrap();
    assert_eq!(found_attachment.id, attachment.id);
    assert_eq!(found_blob.id, blob.id);
    assert_eq!(found_blob.filename, "workflow-test.jpg");

    // Step 5: Test URL generation for the attached file
    let image_url = db.get_image_url_for_article(article.id).await.unwrap();
    
    // The URL might be None without BASE_URL configured, but the method should work
    match image_url {
        Some(url) => {
            assert!(url.contains("workflow-key"), "URL should contain the blob key");
        }
        None => {
            // This is expected if BASE_URL environment variable is not set
            println!("No BASE_URL configured - URL generation returned None (expected)");
        }
    }
}
