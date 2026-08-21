use axum::{routing::post, Router};
use crate::shared::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/register", post(crate::auth::handler::register))
        .route("/login", post(crate::auth::handler::login))
}