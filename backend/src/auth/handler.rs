use axum::{Json, extract::State};
use crate::shared::state::AppState;
use crate::auth::dto::{LoginRequest, LoginResponse};

pub async fn login(state: State<AppState>, Json(payload): Json<LoginRequest>) -> Json<LoginResponse> {
    Json(LoginResponse { token: "token".to_string() })
}