use backend::database::Database;
use std::sync::Arc;
use tokio;
use uuid;

#[tokio::test]
async fn test_create_user() {
    let db = setup_test_db().await;
    let unique_username = format!("testuser_create_{}", uuid::Uuid::new_v4());
    let unique_email = format!("{}@example.com", unique_username);
    let user_id = db.create_user(&unique_username, &unique_email).await;
    assert!(user_id.is_ok());

    if let Ok(id) = user_id {
        let _ = db.delete_user(id).await;
    }
}

#[tokio::test]
async fn test_get_user() {
    let db = setup_test_db().await;
    let unique_username = format!("testuser_get_{}", uuid::Uuid::new_v4());
    let unique_email = format!("{}@example.com", unique_username);
    let user_id = db.create_user(&unique_username, &unique_email).await.unwrap();
    let user = db.get_user(user_id).await.unwrap();
    assert!(user.is_some());
    let user = user.unwrap();
    assert_eq!(user.1, unique_username);
    assert_eq!(user.2, unique_email);

    let result = db.delete_user(user_id).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_update_user() {
    let db = setup_test_db().await;
    let unique_username = format!("testuser_update_{}", uuid::Uuid::new_v4());
    let unique_email = format!("{}@example.com", unique_username);
    let user_id = db.create_user(&unique_username, &unique_email).await.unwrap();
    
    let updated_username = format!("updated_{}", unique_username);
    let updated_email = format!("updated_{}@example.com", unique_username);
    let update_result = db.update_user(user_id, &updated_username, &updated_email).await;
    assert!(update_result.is_ok());
    
    let user = db.get_user(user_id).await.unwrap().unwrap();
    assert_eq!(user.1, updated_username);
    assert_eq!(user.2, updated_email);
    let delete_result = db.delete_user(user_id).await;
    assert!(delete_result.is_ok());
}

#[tokio::test]
async fn test_delete_user() {
    let db = setup_test_db().await;
    let unique_username = format!("testuser_delete_{}", uuid::Uuid::new_v4());
    let unique_email = format!("{}@example.com", unique_username);
    let user_id = db.create_user(&unique_username, &unique_email).await.unwrap();

    let delete_result = db.delete_user(user_id).await;
    assert!(delete_result.is_ok());
    let user = db.get_user(user_id).await.unwrap();
    assert!(user.is_none());
}

async fn setup_test_db() -> Arc<Database> {
    let database_url = "postgres://postgres:postgres@localhost:5433/testdb";
    let db = Database::new(database_url).await.unwrap();
    Arc::new(db)
}
