use std::sync::Arc;
use backend::routes::create_routes;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    // Initialize logging
    backend::logging::init_logging();
    
    // Create a connection pool to the database
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let db = backend::database::Database::new(&database_url).await.expect("Failed to create database pool");

    // Build our application with routes from routes.rs
    let app = create_routes(Arc::new(db));

    // Run our app with hyper
    let bind_address = std::env::var("BIND_ADDRESS").unwrap_or_else(|_| "0.0.0.0:3002".to_string());
    let listener = TcpListener::bind(&bind_address).await.unwrap();
    tracing::info!("Server starting on http://{}", bind_address);
    axum::serve(listener, app).await.unwrap();
}
