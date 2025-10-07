pub mod routes;
pub mod database;
pub mod logging;

use crate::database::Database;

pub async fn create_user(db: &Database, username: &str, email: &str) -> Result<i32, String> {
    db.create_user(username, email).await.map_err(|e| e.to_string())
}

pub async fn get_user(db: &Database, user_id: i32) -> Result<Option<(i32, String, String)>, String> {
    db.get_user(user_id).await.map_err(|e| e.to_string())
}

pub async fn update_user(db: &Database, user_id: i32, username: &str, email: &str) -> Result<(), String> {
    db.update_user(user_id, username, email).await.map_err(|e| e.to_string())
}

pub async fn delete_user(db: &Database, user_id: i32) -> Result<(), String> {
    db.delete_user(user_id).await.map_err(|e| e.to_string())
}
