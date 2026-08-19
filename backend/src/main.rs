use std::net::SocketAddr;
use dotenv::dotenv;
mod auth;
mod shared;
mod app;

#[tokio::main]
async fn main() {
    dotenv().expect("Failed to load .env file");
    let config = shared::config::Config::from_env();
    let state = shared::state::AppState::new(config.clone()).await;
    let app = app::create_app(state.clone());
    
    // Start server
    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind");

    println!("Server running on http://{}", addr);

    axum::serve(listener, app)
        .await
        .expect("Server error");
}