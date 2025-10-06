use backend::routes::create_routes;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    // Build our application with routes from routes.rs
    let app = create_routes();

    // Run our app with hyper, listening globally on port 3002
    let listener = TcpListener::bind("0.0.0.0:3002").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
