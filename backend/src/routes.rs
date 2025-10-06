use axum::{extract::Query, routing::get, Router};
use std::collections::HashMap;
use crate::greet;

// Define the routes for the application
pub fn create_routes() -> Router {
    Router::new()
        .route("/greet", get(greet_handler))
}

// Handler for the '/greet' endpoint
async fn greet_handler(Query(params): Query<HashMap<String, String>>) -> String {
    let name = params.get("name").map(String::as_str);
    greet(name)
}