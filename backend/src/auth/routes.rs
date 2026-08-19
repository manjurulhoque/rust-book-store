use axum::{routing::post, Router};
use crate::shared::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/", post(crate::auth::handler::login))
}