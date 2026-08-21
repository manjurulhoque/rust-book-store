use axum::{routing::get, Json, Router};
use serde_json::json;
use crate::auth;
use crate::shared::state::AppState;

pub fn create_app(state: AppState) -> Router {
    Router::new()
        .route("/", get(|| async { 
            Json(json!({
                "message": "Hello, World!",
            }))
         }))
        .nest("/api/v1/auth", auth::routes::router())
        .with_state(state)
}