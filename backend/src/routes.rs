use axum::{extract::{Path, State}, routing::{get, post, put, delete}, Json, Router};
use std::collections::HashMap;
use std::sync::Arc;
use crate::{create_user, delete_user, get_user, update_user, database::Database};

// Define the routes for the application
pub fn create_routes(db: Arc<Database>) -> Router {
    Router::new()
        .route("/users", post(create_user_handler))
        .route("/users/{id}", get(get_user_handler))
        .route("/users/{id}", put(update_user_handler))
        .route("/users/{id}", delete(delete_user_handler))
        .with_state(db)
}

#[axum::debug_handler]
async fn create_user_handler(State(db): State<Arc<Database>>, Json(payload): Json<HashMap<String, String>>) -> Result<Json<HashMap<String, String>>, String> {
    let username = payload.get("username").ok_or("Missing username")?;
    let email = payload.get("email").ok_or("Missing email")?;
    let user_id = create_user(&db, username, email).await.map_err(|e| e.to_string())?;
    let mut response = HashMap::new();
    response.insert("id".to_string(), user_id.to_string());
    Ok(Json(response))
}

#[axum::debug_handler]
async fn get_user_handler(State(db): State<Arc<Database>>, Path(user_id): Path<i32>) -> Result<Json<HashMap<String, String>>, String> {
    if let Some((id, username, email)) = get_user(&db, user_id).await.map_err(|e| e.to_string())? {
        let mut response = HashMap::new();
        response.insert("id".to_string(), id.to_string());
        response.insert("name".to_string(), username);
        response.insert("email".to_string(), email);
        Ok(Json(response))
    } else {
        Err("User not found".to_string())
    }
}

#[axum::debug_handler]
async fn update_user_handler(State(db): State<Arc<Database>>, Path(user_id): Path<i32>, Json(payload): Json<HashMap<String, String>>) -> Result<(), String> {
    let username = payload.get("username").ok_or("Missing username")?;
    let email = payload.get("email").ok_or("Missing email")?;
    update_user(&db, user_id, username, email).await.map_err(|e| e.to_string())
}

#[axum::debug_handler]
async fn delete_user_handler(State(db): State<Arc<Database>>, Path(user_id): Path<i32>) -> Result<(), String> {
    delete_user(&db, user_id).await.map_err(|e| e.to_string())
}
