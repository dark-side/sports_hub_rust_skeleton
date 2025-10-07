use std::sync::Arc;
use backend::routes::create_routes;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    // Create a connection pool to the database
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let db = backend::database::Database::new(&database_url).await.expect("Failed to create database pool");

    // Build our application with routes from routes.rs
    let app = create_routes(Arc::new(db));

    // Run our app with hyper, listening globally on port 3002
    let listener = TcpListener::bind("0.0.0.0:3002").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
