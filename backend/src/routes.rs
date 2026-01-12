use axum::{
    extract::{Path, State}, 
    routing::{get, post, put, delete}, 
    Json, Router,
};
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::{
    auth::Auth,
    database::Database,
    handlers::{auth as auth_handlers, articles as article_handlers},
};

// App state containing both database and auth
#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Database>,
    pub auth: Arc<Auth>,
}

// Define the routes for the application
pub fn create_routes(db: Arc<Database>) -> Router {
    // Create auth instance (in production, get JWT_SECRET from environment)
    let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET environment variable must be set");
    let auth = Arc::new(Auth::new(jwt_secret));
    
    let app_state = AppState { db, auth };

    Router::new()
        // Health check endpoint
        .route("/health", get(health_check_handler))
        
        // Authentication routes
        .route("/users/registrations", post(register_handler))
        .route("/api/auth/sign_in", post(sign_in_handler))
        .route("/api/auth/sign_out", delete(sign_out_handler))
        
        // Article routes
        .route("/api/articles", get(get_all_articles_handler))
        .route("/api/articles", post(create_article_handler))
        .route("/api/articles/{id}", get(get_article_by_id_handler))
        .route("/api/articles/{id}", put(update_article_handler))
        
        // Add middleware
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CorsLayer::permissive())
        )
        .with_state(app_state)
}

// Health check handler
async fn health_check_handler(
    State(app_state): State<AppState>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    // Try a simple database query using runtime query
    match sqlx::query("SELECT 1 as test")
        .fetch_one(&app_state.db.pool)
        .await 
    {
        Ok(_) => Ok(Json(serde_json::json!({"status": "healthy", "database": "connected"}))),
        Err(e) => {
            tracing::error!("Database error: {e:?}");
            Ok(Json(serde_json::json!({"status": "unhealthy", "database": "disconnected", "error": e.to_string()})))
        }
    }
}

// Authentication handlers
async fn register_handler(
    State(app_state): State<AppState>,
    Json(payload): Json<crate::models::UserRegistrationRequest>,
) -> Result<Json<crate::models::UserRegistrationResponse>, crate::errors::AppError> {
    auth_handlers::register(State(app_state.db), State(app_state.auth), Json(payload)).await
}

async fn sign_in_handler(
    State(app_state): State<AppState>,
    Json(payload): Json<crate::models::UserSignInRequest>,
) -> Result<Json<crate::models::UserSignInResponse>, crate::errors::AppError> {
    auth_handlers::sign_in(State(app_state.db), State(app_state.auth), Json(payload)).await
}

async fn sign_out_handler(
    State(app_state): State<AppState>,
    Json(payload): Json<crate::models::UserSignOutRequest>,
) -> Result<Json<crate::models::UserSignOutResponse>, crate::errors::AppError> {
    auth_handlers::sign_out(State(app_state.db), State(app_state.auth), Json(payload)).await
}

// Article handlers
async fn get_all_articles_handler(
    State(app_state): State<AppState>,
) -> Result<Json<Vec<crate::models::ArticleResponse>>, crate::errors::AppError> {
    article_handlers::get_all_articles(State(app_state.db)).await
}

async fn get_article_by_id_handler(
    State(app_state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<crate::models::ArticleResponse>, crate::errors::AppError> {
    article_handlers::get_article_by_id(State(app_state.db), Path(id)).await
}

async fn create_article_handler(
    State(app_state): State<AppState>,
    Json(payload): Json<crate::models::CreateArticleRequest>,
) -> Result<Json<crate::models::ArticleResponse>, crate::errors::AppError> {
    article_handlers::create_article(State(app_state.db), Json(payload)).await
}

async fn update_article_handler(
    State(app_state): State<AppState>,
    Path(id): Path<i32>,
    Json(payload): Json<crate::models::UpdateArticleRequest>,
) -> Result<Json<crate::models::ArticleResponse>, crate::errors::AppError> {
    article_handlers::update_article(State(app_state.db), Path(id), Json(payload)).await
}
